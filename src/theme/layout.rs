//! Layout tokens: spacing scale, sizes, and derived geometry.
//!
//! Visual tokens are functions over the current [`super::rice::Metrics`]
//! (defaults are the upstream values; `theme.json` overrides them — see
//! `rice.rs`). Behavioral constants that are not visual (page size, drag
//! thresholds, spinner timing, dropdown item cap) stay plain `const`.

use super::rice;

pub const SEARCH_PAGE_SIZE: usize = 10;
pub const DRAG_THRESHOLD: f32 = 4.0;
pub const DRAG_AUTO_SCROLL_ZONE: f32 = 50.0;
pub const DRAG_AUTO_SCROLL_SPEED: f32 = 16.0;
pub const SPINNER_FRAME_MS: u64 = 33;
pub const SEARCH_DROPDOWN_MAX_ITEMS: usize = 10;

pub fn sidebar_width() -> f32 {
    rice::metrics().sidebar_width
}
pub fn row_height() -> f32 {
    rice::metrics().row_height
}
/// Palette rows and group headers are pinned to these heights so the selected
/// row's scroll offset can be computed instead of measured.
pub fn palette_row_height() -> f32 {
    rice::metrics().palette_row_height
}
pub fn palette_header_height() -> f32 {
    rice::metrics().palette_header_height
}
pub fn thumbnail_size() -> f32 {
    rice::metrics().thumbnail_size
}
pub fn queue_min_width() -> f32 {
    rice::metrics().queue_min_width
}
pub fn drop_line_height() -> f32 {
    rice::metrics().drop_line_height
}
pub fn playbar_thumbnail_size() -> f32 {
    rice::metrics().playbar_thumbnail_size
}
pub fn page_thumbnail_size() -> f32 {
    playbar_thumbnail_size() * 2.0
}
pub fn track_leading_width() -> f32 {
    rice::metrics().track_leading_width
}

pub fn spacing_xxs() -> f32 {
    rice::metrics().spacing_xxs
}
pub fn spacing_xs() -> f32 {
    rice::metrics().spacing_xs
}
pub fn spacing_2xs() -> f32 {
    rice::metrics().spacing_2xs
}
pub fn spacing_sm() -> f32 {
    rice::metrics().spacing_sm
}
pub fn spacing_md() -> f32 {
    rice::metrics().spacing_md
}
pub fn spacing_lg() -> f32 {
    rice::metrics().spacing_lg
}
pub fn spacing_xl() -> f32 {
    rice::metrics().spacing_xl
}
pub fn spacing_2xl() -> f32 {
    rice::metrics().spacing_2xl
}

pub fn radius_sm() -> f32 {
    rice::metrics().radius_sm
}
pub fn radius_md() -> f32 {
    rice::metrics().radius_md
}
pub fn radius_lg() -> f32 {
    rice::metrics().radius_lg
}

pub fn icon_size_sm() -> f32 {
    rice::metrics().icon_size_sm
}
pub fn icon_size_md() -> f32 {
    rice::metrics().icon_size_md
}
pub fn icon_size_lg() -> f32 {
    rice::metrics().icon_size_lg
}
pub fn spinner_size() -> f32 {
    rice::metrics().spinner_size
}

fn text_px(v: f32) -> u32 {
    (v.round() as u32).max(1)
}
pub fn text_size_xs() -> u32 {
    text_px(rice::metrics().text_size_xs)
}
pub fn text_size_sm() -> u32 {
    text_px(rice::metrics().text_size_sm)
}
pub fn text_size_md() -> u32 {
    text_px(rice::metrics().text_size_md)
}
pub fn text_size_lg() -> u32 {
    text_px(rice::metrics().text_size_lg)
}
pub fn text_size_xl() -> u32 {
    text_px(rice::metrics().text_size_xl)
}

pub fn queue_btn_width() -> f32 {
    rice::metrics().queue_btn_width
}
pub fn volume_slider_width() -> f32 {
    rice::metrics().volume_slider_width
}
pub fn playbar_track_info_width() -> f32 {
    rice::metrics().playbar_track_info_width
}
pub fn time_text_width() -> f32 {
    rice::metrics().time_text_width
}
pub fn dialog_width() -> f32 {
    rice::metrics().dialog_width
}
pub fn dialog_width_lg() -> f32 {
    rice::metrics().dialog_width_lg
}
pub fn dialog_width_xl() -> f32 {
    rice::metrics().dialog_width_xl
}
pub fn queue_width_ratio() -> f32 {
    rice::metrics().queue_width_ratio
}
pub fn card_width() -> f32 {
    rice::metrics().card_width
}
pub fn card_image_size() -> f32 {
    rice::metrics().card_image_size
}
pub fn rail_height() -> f32 {
    rice::metrics().rail_height
}
pub fn bar_height() -> f32 {
    rice::metrics().bar_height
}
pub fn chart_height() -> f32 {
    rice::metrics().chart_height
}
pub fn tooltip_height() -> f32 {
    rice::metrics().tooltip_height
}
