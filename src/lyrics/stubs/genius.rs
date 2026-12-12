//! Stub used when the `lyrics-extra` feature is off.

use super::{Lyrics, LyricsRequest, TranslatedLyrics};

pub(super) fn fetch(_req: &LyricsRequest) -> anyhow::Result<Option<Lyrics>> {
    Ok(None)
}

pub(super) fn fetch_translation(
    _language: &str,
    _url: &str,
) -> anyhow::Result<Option<TranslatedLyrics>> {
    Ok(None)
}
