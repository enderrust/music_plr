//! Stub used when the `custom-providers` feature is off.

use std::path::Path;

use crate::{
    providers::{
        AlbumMeta, ArtistDataKind, ArtistPage, PlaylistWrite, ProviderId, SearchScope, SearchTab,
        ServerPlaylist,
    },
    types::Track,
};

fn unavailable<T>() -> anyhow::Result<T> {
    Err(anyhow::anyhow!("provider not compiled in this build"))
}

pub fn home_sections(_provider: ProviderId) -> anyhow::Result<Vec<crate::providers::HomeSection>> {
    unavailable()
}
pub fn search(
    _provider: ProviderId,
    _query: &str,
    _scope: SearchScope,
    _offset: usize,
) -> anyhow::Result<(Vec<Track>, SearchTab)> {
    unavailable()
}
pub fn search_more(
    _provider: ProviderId,
    _query: &str,
    _offset: usize,
) -> anyhow::Result<Vec<Track>> {
    unavailable()
}
pub fn browse(
    _provider: ProviderId,
    _id: &str,
    _kind: &str,
) -> anyhow::Result<(Vec<Track>, Option<AlbumMeta>)> {
    unavailable()
}
pub fn list_playlists(_provider: ProviderId) -> anyhow::Result<Vec<ServerPlaylist>> {
    unavailable()
}
pub fn add_to_playlist(
    _provider: ProviderId,
    _playlist_id: &str,
    _tracks: &[Track],
) -> anyhow::Result<PlaylistWrite> {
    unavailable()
}
pub fn remove_from_playlist(
    _provider: ProviderId,
    _playlist_id: &str,
    _positions: &[usize],
) -> anyhow::Result<usize> {
    unavailable()
}
pub fn reorder_playlist(
    _provider: ProviderId,
    _playlist_id: &str,
    _tracks: &[Track],
) -> anyhow::Result<()> {
    unavailable()
}
pub fn create_playlist(
    _provider: ProviderId,
    _name: &str,
    _tracks: &[Track],
) -> anyhow::Result<ServerPlaylist> {
    unavailable()
}
pub fn rename_playlist(
    _provider: ProviderId,
    _playlist_id: &str,
    _name: &str,
) -> anyhow::Result<()> {
    unavailable()
}
pub fn delete_playlist(_provider: ProviderId, _playlist_id: &str) -> anyhow::Result<()> {
    unavailable()
}
pub fn resolve_artist_id(_provider: ProviderId, _name: &str) -> anyhow::Result<Option<String>> {
    unavailable()
}
pub fn resolve_id(_provider: ProviderId, _track: &Track) -> anyhow::Result<Option<Track>> {
    unavailable()
}
pub fn radio_song(_provider: ProviderId, _id: &str) -> anyhow::Result<Vec<Track>> {
    unavailable()
}
pub fn radio_artist(_provider: ProviderId, _id: &str) -> anyhow::Result<Vec<Track>> {
    unavailable()
}
pub fn download(
    _provider: ProviderId,
    _track: &Track,
    _download_dir: &Path,
) -> anyhow::Result<String> {
    unavailable()
}
pub fn fetch_artist_page(
    _provider: ProviderId,
    _id: &str,
    _kinds: &[ArtistDataKind],
) -> anyhow::Result<ArtistPage> {
    unavailable()
}
pub fn test_connection(
    _server_url: &str,
    _username: &str,
    _password: &str,
) -> anyhow::Result<String> {
    unavailable()
}
