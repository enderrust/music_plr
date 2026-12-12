//! Stub used when the `provider-musicbrainz` feature is off.

use crate::{
    providers::{ArtistDataKind, ArtistPage, SearchScope, SearchTab},
    types::Track,
};

fn unavailable<T>() -> anyhow::Result<T> {
    Err(anyhow::anyhow!("provider not compiled in this build"))
}

pub fn search(_query: &str, _scope: SearchScope, _offset: usize) -> (Vec<Track>, SearchTab) {
    (Vec::new(), SearchTab::default())
}
pub fn browse(_id: &str, _kind: &str) -> anyhow::Result<Vec<Track>> {
    unavailable()
}
pub fn fetch_artist_page(_id: &str, _kinds: &[ArtistDataKind]) -> anyhow::Result<ArtistPage> {
    unavailable()
}
pub fn resolve_artist_id(_name: &str) -> anyhow::Result<Option<String>> {
    unavailable()
}
pub fn search_more(_query: &str, _offset: usize) -> Vec<Track> {
    Vec::new()
}
pub fn resolve_id(_track: &Track) -> anyhow::Result<Option<Track>> {
    unavailable()
}
