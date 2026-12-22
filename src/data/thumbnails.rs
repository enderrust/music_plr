use std::{
    collections::{HashMap, VecDeque},
    path::PathBuf,
    sync::{Condvar, Mutex, OnceLock, PoisonError},
    thread,
};

use crate::{net, providers::ProviderId, util::file_segment};

fn thumbnails_dir() -> PathBuf {
    super::cache_path("thumbnails")
}

fn provider_dir(provider: ProviderId) -> PathBuf {
    thumbnails_dir().join(provider.slug().as_ref())
}

fn decode_segment(name: &str) -> Option<String> {
    let bytes = name.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'%' {
            let hex = name.get(i + 1..i + 3)?;
            out.push(u8::from_str_radix(hex, 16).ok()?);
            i += 3;
        } else {
            out.push(bytes[i]);
            i += 1;
        }
    }
    String::from_utf8(out).ok()
}

fn ext_for_bytes(bytes: &[u8]) -> Option<&'static str> {
    if bytes.starts_with(&[0xFF, 0xD8, 0xFF]) {
        Some("jpg")
    } else if bytes.starts_with(&[0x89, b'P', b'N', b'G']) {
        Some("png")
    } else if bytes.starts_with(b"GIF8") {
        Some("gif")
    } else if bytes.starts_with(b"RIFF") && bytes.get(8..12) == Some(b"WEBP".as_slice()) {
        Some("webp")
    } else if bytes.starts_with(b"BM") {
        Some("bmp")
    } else {
        None
    }
}

fn ext_matches_bytes(path: &std::path::Path) -> bool {
    let ext = path
        .extension()
        .and_then(|e| e.to_str())
        .unwrap_or_default()
        .to_ascii_lowercase();
    let bytes = std::fs::read(path).unwrap_or_default();
    match ext_for_bytes(&bytes) {
        Some("jpg") => ext == "jpg" || ext == "jpeg",
        Some(kind) => ext == kind,
        None => false,
    }
}

const IMAGE_EXTS: &[&str] = &["jpg", "jpeg", "png", "gif", "webp", "bmp"];

fn has_image_ext(path: &std::path::Path) -> bool {
    path.extension()
        .and_then(|e| e.to_str())
        .is_some_and(|e| IMAGE_EXTS.contains(&e.to_ascii_lowercase().as_str()))
}

pub(crate) fn thumbnail_path(provider: ProviderId, id: &str) -> PathBuf {
    let dir = provider_dir(provider);
    let stem = file_segment(id);
    if let Ok(read) = std::fs::read_dir(&dir) {
        for entry in read.flatten() {
            let path = entry.path();
            if path.file_stem().and_then(|s| s.to_str()) == Some(stem.as_str())
                && has_image_ext(&path)
            {
                return path;
            }
        }
    }
    dir.join(format!("{stem}.jpg"))
}

pub(crate) fn thumbnail_url(video_id: &str) -> String {
    format!("https://i.ytimg.com/vi/{video_id}/mqdefault.jpg")
}

pub fn download(provider: ProviderId, id: &str, url: &str) {
    let _ = std::fs::create_dir_all(provider_dir(provider));
    let path = thumbnail_path(provider, id);
    if path.exists() {
        if ext_matches_bytes(&path) {
            return;
        }
        let _ = std::fs::remove_file(&path);
    }
    let url = if url.is_empty() {
        &thumbnail_url(id)
    } else {
        url
    };
    match net::agent().get(url).call() {
        Ok(resp) => {
            let mut bytes = Vec::new();
            if std::io::copy(&mut resp.into_body().as_reader(), &mut bytes).is_err() {
                return;
            }
            let Some(ext) = ext_for_bytes(&bytes) else {
                tracing::warn!("Thumbnail for {id} is not an image, skipping");
                return;
            };
            let path = provider_dir(provider).join(format!("{}.{ext}", file_segment(id)));
            if std::fs::write(&path, &bytes).is_err() {
                let _ = std::fs::remove_file(&path);
            }
        }
        Err(e) => {
            tracing::warn!("Failed to download {id}: {e}");
        }
    }
}

const POOL_WORKERS: usize = 4;

struct Pool {
    queue: Mutex<VecDeque<Box<dyn FnOnce() + Send>>>,
    ready: Condvar,
}

fn pool() -> &'static Pool {
    static POOL: OnceLock<Pool> = OnceLock::new();
    POOL.get_or_init(|| {
        for i in 0..POOL_WORKERS {
            thread::Builder::new()
                .name(format!("thumbnail-{i}"))
                .spawn(worker)
                .expect("spawn thumbnail worker");
        }
        Pool {
            queue: Mutex::new(VecDeque::new()),
            ready: Condvar::new(),
        }
    })
}

fn worker() {
    let pool = pool();
    loop {
        let job = {
            let mut queue = pool.queue.lock().unwrap_or_else(PoisonError::into_inner);
            loop {
                if let Some(job) = queue.pop_front() {
                    break job;
                }
                queue = pool
                    .ready
                    .wait(queue)
                    .unwrap_or_else(PoisonError::into_inner);
            }
        };
        job();
    }
}

pub(crate) fn submit<F>(job: F)
where
    F: FnOnce() + Send + 'static,
{
    let pool = pool();
    let mut queue = pool.queue.lock().unwrap_or_else(PoisonError::into_inner);
    queue.push_back(Box::new(job));
    drop(queue);
    pool.ready.notify_one();
}

#[derive(Default)]
pub struct ThumbnailIndex {
    entries: HashMap<ProviderId, HashMap<String, Option<PathBuf>>>,
    pending: Vec<(ProviderId, String, String)>,
}

impl ThumbnailIndex {
    /// Build the index from the per-provider thumbnail directories. Every
    /// existing `.jpg` becomes an entry. Flat files at the cache root are
    /// removed (regenerable cache).
    pub fn load() -> Self {
        let mut entries: HashMap<ProviderId, HashMap<String, Option<PathBuf>>> = HashMap::new();
        let dir = thumbnails_dir();
        if let Ok(read) = std::fs::read_dir(&dir) {
            for entry in read.flatten() {
                let path = entry.path();
                if path.is_file() {
                    if has_image_ext(&path) {
                        let _ = std::fs::remove_file(&path);
                    }
                    continue;
                }
                let Some(provider) = path
                    .file_name()
                    .and_then(|n| n.to_str())
                    .and_then(ProviderId::from_slug)
                else {
                    continue;
                };
                if let Ok(read) = std::fs::read_dir(&path) {
                    for entry in read.flatten() {
                        let path = entry.path();
                        if !has_image_ext(&path) || !path.is_file() {
                            continue;
                        }
                        if let Some(stem) = path.file_stem().and_then(|s| s.to_str()) {
                            // No magic-byte sniffing here: opening every
                            // cached file costs ~0.2s at startup, and the
                            // image loader sniffs formats itself at decode
                            // time anyway. Corrupt entries simply render
                            // as missing thumbnails.
                            if let Some(id) = decode_segment(stem) {
                                entries.entry(provider).or_default().insert(id, Some(path));
                            }
                        }
                    }
                }
            }
        }
        Self {
            entries,
            pending: Vec::new(),
        }
    }

    pub fn get(&self, provider: ProviderId, id: &str) -> Option<&PathBuf> {
        self.entries.get(&provider)?.get(id)?.as_ref()
    }

    pub fn ensure(&mut self, provider: ProviderId, id: &str, url: &str) {
        let cached = self.entries.get(&provider).and_then(|m| m.get(id));
        let ready = matches!(cached, Some(Some(_)));
        let known = cached.is_some();
        if ready || known || url.is_empty() {
            return;
        }
        self.entries
            .entry(provider)
            .or_default()
            .insert(id.to_string(), None);
        self.pending
            .push((provider, id.to_string(), url.to_string()));
    }

    pub fn mark_downloaded(&mut self, provider: ProviderId, id: &str) {
        let path = thumbnail_path(provider, id);
        if path.exists() {
            self.entries
                .entry(provider)
                .or_default()
                .insert(id.to_string(), Some(path));
        } else if let Some(entries) = self.entries.get_mut(&provider) {
            entries.remove(id);
        }
    }

    pub fn drain_pending(&mut self, limit: usize) -> Option<Vec<(ProviderId, String, String)>> {
        if self.pending.is_empty() || limit == 0 {
            return None;
        }
        let take = self.pending.len().min(limit);
        Some(self.pending.drain(..take).collect())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn segments_round_trip() {
        for id in ["abc123", "Cher\x1fBelieve", "https://x/y?a=b", "100%"] {
            assert_eq!(decode_segment(&file_segment(id)).as_deref(), Some(id));
        }
        assert_eq!(file_segment("abc-_.9"), "abc-_.9");
    }

    #[test]
    fn paths_are_namespaced() {
        let a = thumbnail_path(ProviderId::Bandcamp, "123");
        let b = thumbnail_path(ProviderId::SoundCloud, "123");
        assert_ne!(a, b);
        assert!(a.to_string_lossy().contains("bandcamp"));
    }

    #[test]
    fn ext_sniffing_matches_common_formats() {
        assert_eq!(ext_for_bytes(&[0xFF, 0xD8, 0xFF, 0xE0, 0x00]), Some("jpg"));
        assert_eq!(
            ext_for_bytes(&[0x89, b'P', b'N', b'G', 0x0D, 0x0A]),
            Some("png")
        );
        assert_eq!(ext_for_bytes(b"GIF89a..."), Some("gif"));
        assert_eq!(ext_for_bytes(b"RIFF\x00\x00\x00\x00WEBPVP8 "), Some("webp"));
        assert_eq!(ext_for_bytes(b"<html>nope</html>"), None);
        assert_eq!(ext_for_bytes(&[]), None);
    }

    #[test]
    fn pending_drain_is_capped() {
        let mut index = ThumbnailIndex::default();
        for i in 0..100 {
            index.ensure(
                ProviderId::YouTube,
                &format!("id-{i}"),
                "https://example.invalid/x.jpg",
            );
        }
        assert_eq!(index.drain_pending(64).map(|v| v.len()), Some(64));
        assert_eq!(index.drain_pending(64).map(|v| v.len()), Some(36));
        assert!(index.drain_pending(64).is_none());
    }

    #[test]
    fn a_failed_download_clears_its_placeholder() {
        let mut index = ThumbnailIndex::default();
        let provider = ProviderId::YouTube;
        let id = "missing-thumbnail-for-pruning-test";
        index.ensure(provider, id, "https://example.invalid/x.jpg");
        assert!(index.entries[&provider][id].is_none());
        let _ = index.drain_pending(64);
        index.mark_downloaded(provider, id);
        assert!(!index.entries[&provider].contains_key(id));
        index.ensure(provider, id, "https://example.invalid/x.jpg");
        assert_eq!(index.drain_pending(64).map(|v| v.len()), Some(1));
    }

    #[test]
    fn pool_runs_at_most_four_jobs_at_once() {
        use std::sync::{
            atomic::{AtomicUsize, Ordering},
            mpsc, Arc,
        };

        let active = Arc::new(AtomicUsize::new(0));
        let peak = Arc::new(AtomicUsize::new(0));
        let (done_tx, done_rx) = mpsc::channel();
        let jobs = 32;
        for _ in 0..jobs {
            let active = Arc::clone(&active);
            let peak = Arc::clone(&peak);
            let done_tx = done_tx.clone();
            submit(move || {
                let now = active.fetch_add(1, Ordering::SeqCst) + 1;
                peak.fetch_max(now, Ordering::SeqCst);
                thread::sleep(std::time::Duration::from_millis(10));
                active.fetch_sub(1, Ordering::SeqCst);
                let _ = done_tx.send(());
            });
        }
        drop(done_tx);
        for _ in 0..jobs {
            done_rx
                .recv_timeout(std::time::Duration::from_secs(5))
                .expect("thumbnail worker stalled");
        }
        assert!(peak.load(Ordering::SeqCst) <= POOL_WORKERS);
    }
}
