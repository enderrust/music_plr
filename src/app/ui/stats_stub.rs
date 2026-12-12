//! Stub used when the `stats` feature is off.

use iced::{widget::text, Element};

use super::{Message, MusicPlayer};
use crate::{
    app::{pane::PaneId, StatsData},
    theme::AppTheme,
};

pub(super) fn view_stats<'a>(
    _player: &'a MusicPlayer,
    _pane: PaneId,
    _data: &'a StatsData,
) -> Element<'a, Message, AppTheme> {
    text("").into()
}
