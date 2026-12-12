//! Stub used when the `custom-providers` feature is off.

use crate::{
    data::custom_providers::CustomProvider,
    providers::{AlbumMeta, PlaylistWrite, ProviderId, ServerPlaylist},
    types::Track,
};

fn unavailable<T>() -> anyhow::Result<T> {
    Err(anyhow::anyhow!("provider not compiled in this build"))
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
pub fn create_playlist(
    _provider: ProviderId,
    _name: &str,
    _tracks: &[Track],
) -> anyhow::Result<ServerPlaylist> {
    unavailable()
}
pub fn insert_into_playlist(
    _provider: ProviderId,
    _playlist_id: &str,
    _index: usize,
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
pub fn invalidate_playlist(_provider: ProviderId, _id: &str) {}
pub fn snapshot_tracks(_provider: ProviderId, _id: &str) -> Vec<Track> {
    Vec::new()
}
pub fn forget_playlists(_provider: ProviderId) {}
pub fn test_connection(_provider: &CustomProvider) -> anyhow::Result<String> {
    unavailable()
}
