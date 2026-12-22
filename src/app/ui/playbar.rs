use iced::{
    alignment,
    widget::{slider, text, Column, Container},
    Element, Length,
};

use super::{
    progress_bar::ProgressBar,
    shared_components::{
        icon_button, play_pause_button, playbar_toggle_button, subtitle_artists, thumbnail,
    },
    styles::{
        bg_tertiary, fg_secondary, icon_style_fg, icon_style_fg_muted, icon_style_fg_secondary,
    },
    theme, Message, MusicPlayer,
};
use crate::{icons, theme::AppTheme, util::format_duration};

fn time_text(time: u32) -> Element<'static, Message, AppTheme> {
    text(format_duration(time))
        .size(theme::text_size_xs())
        .style(fg_secondary())
        .width(theme::time_text_width())
        .center()
        .into()
}

#[allow(clippy::too_many_lines)]
pub(super) fn view_playbar<'a>(player: &'a MusicPlayer) -> Element<'a, Message, AppTheme> {
    let dir = player.strings.direction;
    let track = player.session.queue.current();
    let title = track.map_or(player.strings.not_playing, |t| t.title.as_str());

    let track_thumb: Element<'a, Message, AppTheme> = if let Some(t) = track {
        let thumb = player.thumbnail_index.get(t.source, t.primary_id());

        thumbnail(theme::playbar_thumbnail_size(), thumb)
    } else {
        icons::icon(icons::MUSIC_ICON, theme::playbar_thumbnail_size())
            .style(icon_style_fg_muted())
            .into()
    };

    let children = std::iter::once(text(title).wrapping(text::Wrapping::None).into())
        .chain(track.and_then(|t| subtitle_artists(player.session.focused, t, dir)));

    let track_info = Column::with_children(children).spacing(theme::spacing_xxs());

    let elapsed_text = time_text((player.playback_progress() * player.duration) as u32);
    let total_text = time_text(player.duration as u32);

    let controls = Container::new(
        dir.row(
            [
                icon_button(
                    dir.mirror(icons::SKIP_BACK_ICON, icons::SKIP_FORWARD_ICON),
                    theme::icon_size_md(),
                    icon_style_fg(),
                )
                .padding(theme::spacing_2xs())
                .on_press(Message::PreviousTrack)
                .into(),
                play_pause_button(player.is_playing)
                    .padding(theme::spacing_sm())
                    .on_press(Message::TogglePlayPause)
                    .into(),
                icon_button(
                    dir.mirror(icons::SKIP_FORWARD_ICON, icons::SKIP_BACK_ICON),
                    theme::icon_size_md(),
                    icon_style_fg(),
                )
                .padding(theme::spacing_2xs())
                .on_press(Message::NextTrack)
                .into(),
            ]
            .into_iter(),
        )
        .spacing(theme::spacing_sm())
        .align_y(alignment::Vertical::Center),
    )
    .center_x(Length::Fill);

    let progress: Element<'_, Message, AppTheme> = ProgressBar::new(
        player.progress,
        player.progress_at,
        player.duration,
        player.is_playing,
    )
    .into();

    let controls_and_progress =
        Column::with_children([controls.into(), progress]).spacing(theme::spacing_xs());

    let volume_slider = slider(0.0..=1.0, player.session.volume, Message::SetVolume)
        .width(theme::volume_slider_width())
        .step(0.01f32);

    let queue_btn = playbar_toggle_button(icons::QUEUE_ICON, player.session.show_queue)
        .on_press(Message::ToggleQueue);

    let repeat_btn = playbar_toggle_button(icons::REPEAT_ICON, player.session.repeat)
        .on_press(Message::ToggleRepeat);

    let liked = player.is_current_track_liked();
    let like_btn = track.map(|_| {
        playbar_toggle_button(icons::HEART_ICON, liked).on_press(Message::ToggleCurrentTrackLike)
    });

    let lyrics_open = player.focused_pane().lyrics.is_some();
    let lyrics_btn = playbar_toggle_button(icons::LYRICS_ICON, lyrics_open)
        .on_press(Message::ShowLyrics(player.session.focused));

    Container::new(
        dir.row(
            [
                Container::new(track_thumb)
                    .width(theme::playbar_thumbnail_size())
                    .height(theme::playbar_thumbnail_size())
                    .into(),
                Container::new(track_info)
                    .width(theme::playbar_track_info_width())
                    .align_x(dir.align())
                    .clip(true)
                    .into(),
                like_btn.into(),
                Container::new(elapsed_text).into(),
                Container::new(controls_and_progress)
                    .width(Length::Fill)
                    .into(),
                Container::new(total_text).into(),
                icons::icon(icons::VOLUME_ICON, theme::icon_size_sm())
                    .style(icon_style_fg_secondary())
                    .into(),
                volume_slider.into(),
                repeat_btn.into(),
                queue_btn.into(),
                lyrics_btn.into(),
            ]
            .into_iter(),
        )
        .spacing(theme::spacing_md())
        .align_y(alignment::Vertical::Center)
        .padding([theme::spacing_lg(), theme::spacing_xl()]),
    )
    .style(bg_tertiary())
    .into()
}
