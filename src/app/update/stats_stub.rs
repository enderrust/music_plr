//! Stub used when the `stats` feature is off: listening is never recorded.

use iced::Task;

use super::MusicPlayer;
use crate::{
    app::{pane::PaneId, stats::StatsAction, Message},
    data::listening_history::PlayEndReason,
    types::Track,
};

impl MusicPlayer {
    pub(crate) fn begin_listen(&mut self, _track: &Track) {}

    pub(crate) fn finish_listen(&mut self, _reason: PlayEndReason) {
        self.pending_listen = None;
    }

    pub(crate) fn refresh_stats_snapshot(&mut self, _pane: PaneId) {}

    pub(crate) fn handle_stats_action(
        &mut self,
        _pane: PaneId,
        _action: StatsAction,
    ) -> Task<Message> {
        Task::none()
    }

    pub(crate) fn finish_and_flush_stats(&mut self, reason: PlayEndReason) {
        self.finish_listen(reason);
    }

    pub(crate) fn tick_listen(&mut self, _is_playing: bool) {}

    pub(crate) fn flush_stats(&mut self, _force: bool) {}
}
