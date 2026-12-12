//! Stub used when the `lyrics-extra` feature is off.

use super::{Lyrics, LyricsRequest};

pub(super) fn fetch(_req: &LyricsRequest) -> anyhow::Result<Option<Lyrics>> {
    Ok(None)
}
