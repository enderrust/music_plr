//! User "rice" overrides from `theme.json` in the config directory.
//!
//! Everything visual that comes from a design token is overridable here:
//! the full [`Palette`] (hex strings, `#rrggbb` / `#rrggbbaa` / `#rgb`),
//! spacing/radius/text/icon scales, individual layout sizes, the font
//! (family name + optional `.ttf`/`.otf` file), a transparent window, and a
//! background image rendered behind the whole UI. Playback logic never
//! reads this module. Missing file or fields keep the built-in defaults;
//! reloading happens at startup and whenever the theme kind is rebuilt
//! (Settings theme picker / `=theme` palette field).

use std::{
    ffi::OsStr,
    path::{Path, PathBuf},
    sync::{OnceLock, RwLock},
};

use iced::Color;
use serde::Deserialize;

use super::Palette;

fn one() -> f32 {
    1.0
}

#[derive(Debug, Clone, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct RiceTheme {
    pub bg: Option<String>,
    pub bg_secondary: Option<String>,
    pub bg_tertiary: Option<String>,
    pub bg_hover: Option<String>,
    pub bg_current: Option<String>,
    pub accent: Option<String>,
    pub accent_hover: Option<String>,
    pub button: Option<String>,
    pub button_hover: Option<String>,
    pub fg: Option<String>,
    pub fg_accent: Option<String>,
    pub fg_secondary: Option<String>,
    pub fg_muted: Option<String>,
    pub overlay: Option<String>,
    pub danger: Option<String>,
    pub danger_hover: Option<String>,
    pub fg_on_accent: Option<String>,
    pub fg_on_danger: Option<String>,

    pub font_family: Option<String>,
    pub font_file: Option<String>,
    pub transparent_window: bool,
    pub bg_image: Option<String>,
    pub bg_image_opacity: Option<f32>,
    /// `cover` (default), `contain`, `crop` (same as cover), or `stretch`.
    #[serde(default, deserialize_with = "de_bg_image_fit")]
    pub bg_image_fit: Option<String>,

    #[serde(default = "one", deserialize_with = "de_scale")]
    pub spacing_scale: f32,
    #[serde(default = "one", deserialize_with = "de_scale")]
    pub radius_scale: f32,
    #[serde(default = "one", deserialize_with = "de_scale")]
    pub text_scale: f32,
    #[serde(default = "one", deserialize_with = "de_scale")]
    pub icon_scale: f32,
    #[serde(default = "one", deserialize_with = "de_scale")]
    pub dialog_scale: f32,

    pub sidebar_width: Option<f32>,
    pub row_height: Option<f32>,
    pub thumbnail_size: Option<f32>,
    pub playbar_thumbnail_size: Option<f32>,
    pub queue_min_width: Option<f32>,
    pub track_leading_width: Option<f32>,
    pub card_width: Option<f32>,
    pub card_image_size: Option<f32>,
    pub rail_height: Option<f32>,
    pub bar_height: Option<f32>,
    pub chart_height: Option<f32>,
    pub tooltip_height: Option<f32>,
    pub queue_width_ratio: Option<f32>,
}

impl Default for RiceTheme {
    fn default() -> Self {
        Self {
            bg: None,
            bg_secondary: None,
            bg_tertiary: None,
            bg_hover: None,
            bg_current: None,
            accent: None,
            accent_hover: None,
            button: None,
            button_hover: None,
            fg: None,
            fg_accent: None,
            fg_secondary: None,
            fg_muted: None,
            overlay: None,
            danger: None,
            danger_hover: None,
            fg_on_accent: None,
            fg_on_danger: None,
            font_family: None,
            font_file: None,
            transparent_window: false,
            bg_image: None,
            bg_image_opacity: None,
            bg_image_fit: None,
            spacing_scale: 1.0,
            radius_scale: 1.0,
            text_scale: 1.0,
            icon_scale: 1.0,
            dialog_scale: 1.0,
            sidebar_width: None,
            row_height: None,
            thumbnail_size: None,
            playbar_thumbnail_size: None,
            queue_min_width: None,
            track_leading_width: None,
            card_width: None,
            card_image_size: None,
            rail_height: None,
            bar_height: None,
            chart_height: None,
            tooltip_height: None,
            queue_width_ratio: None,
        }
    }
}

fn de_scale<'de, D>(deserializer: D) -> Result<f32, D::Error>
where
    D: serde::Deserializer<'de>,
{
    let value = f32::deserialize(deserializer)?;
    Ok(if value > 0.0 && value.is_finite() {
        value
    } else {
        1.0
    })
}

fn de_bg_image_fit<'de, D>(deserializer: D) -> Result<Option<String>, D::Error>
where
    D: serde::Deserializer<'de>,
{
    let value = Option::<String>::deserialize(deserializer)?;
    match value.as_deref() {
        None | Some("cover" | "contain" | "crop" | "stretch") => Ok(value),
        Some(other) => {
            tracing::warn!("ignoring invalid rice bg_image_fit: {other:?}");
            Ok(None)
        }
    }
}

impl RiceTheme {
    pub fn load() -> Self {
        let path = crate::data::config_path("theme.json");
        match std::fs::read_to_string(&path) {
            Ok(text) => match serde_json::from_str(&text) {
                Ok(rice) => rice,
                Err(error) => {
                    tracing::warn!("ignoring invalid {}: {error}", path.display());
                    Self::default()
                }
            },
            Err(_) => Self::default(),
        }
    }

    pub fn apply_palette(&self, palette: &mut Palette) {
        let set = |slot: &mut Color, value: &Option<String>, name: &str| {
            if let Some(raw) = value {
                if let Some(color) = parse_hex_color(raw) {
                    *slot = color;
                } else {
                    tracing::warn!("ignoring invalid rice color {name}: {raw:?}");
                }
            }
        };
        set(&mut palette.bg, &self.bg, "bg");
        set(
            &mut palette.bg_secondary,
            &self.bg_secondary,
            "bg_secondary",
        );
        set(&mut palette.bg_tertiary, &self.bg_tertiary, "bg_tertiary");
        set(&mut palette.bg_hover, &self.bg_hover, "bg_hover");
        set(&mut palette.bg_current, &self.bg_current, "bg_current");
        set(&mut palette.accent, &self.accent, "accent");
        set(
            &mut palette.accent_hover,
            &self.accent_hover,
            "accent_hover",
        );
        set(&mut palette.button, &self.button, "button");
        set(
            &mut palette.button_hover,
            &self.button_hover,
            "button_hover",
        );
        set(&mut palette.fg, &self.fg, "fg");
        set(&mut palette.fg_accent, &self.fg_accent, "fg_accent");
        set(
            &mut palette.fg_secondary,
            &self.fg_secondary,
            "fg_secondary",
        );
        set(&mut palette.fg_muted, &self.fg_muted, "fg_muted");
        set(&mut palette.overlay, &self.overlay, "overlay");
        set(&mut palette.danger, &self.danger, "danger");
        set(
            &mut palette.danger_hover,
            &self.danger_hover,
            "danger_hover",
        );
        set(
            &mut palette.fg_on_accent,
            &self.fg_on_accent,
            "fg_on_accent",
        );
        set(
            &mut palette.fg_on_danger,
            &self.fg_on_danger,
            "fg_on_danger",
        );
    }

    pub fn bg_image_opacity(&self) -> f32 {
        self.bg_image_opacity.unwrap_or(1.0).clamp(0.0, 1.0)
    }
}

pub fn parse_hex_color(raw: &str) -> Option<Color> {
    let hex = raw.trim().trim_start_matches('#');
    let channel = |from: usize, to: usize| -> Option<u32> {
        u32::from_str_radix(hex.get(from..to)?, 16).ok()
    };
    match hex.len() {
        3 => {
            let r = u32::from_str_radix(hex.get(0..1)?, 16).ok()? * 17;
            let g = u32::from_str_radix(hex.get(1..2)?, 16).ok()? * 17;
            let b = u32::from_str_radix(hex.get(2..3)?, 16).ok()? * 17;
            Some(Color::from_rgb8(r as u8, g as u8, b as u8))
        }
        6 => Some(Color::from_rgba8(
            channel(0, 2)? as u8,
            channel(2, 4)? as u8,
            channel(4, 6)? as u8,
            1.0,
        )),
        8 => Some(Color::from_rgba8(
            channel(0, 2)? as u8,
            channel(2, 4)? as u8,
            channel(4, 6)? as u8,
            channel(6, 8)? as f32 / 255.0,
        )),
        _ => None,
    }
}

pub fn expand_path(raw: &str) -> PathBuf {
    resolve_path(
        raw,
        std::env::var_os("HOME").as_deref(),
        &crate::data::config_path(""),
    )
}

fn resolve_path(raw: &str, home: Option<&OsStr>, config_dir: &Path) -> PathBuf {
    if raw == "~" || raw.starts_with("~/") {
        if let Some(home) = home {
            return PathBuf::from(home).join(raw.strip_prefix("~/").unwrap_or(""));
        }
        return PathBuf::from(raw);
    }
    let path = PathBuf::from(raw);
    if path.is_absolute() {
        path
    } else {
        config_dir.join(path)
    }
}

/// Resolved layout metrics. Defaults are the upstream constants; scales
/// multiply their token families, individual fields win over scales.
#[derive(Debug, Clone, Copy)]
pub struct Metrics {
    pub sidebar_width: f32,
    pub row_height: f32,
    pub palette_row_height: f32,
    pub palette_header_height: f32,
    pub thumbnail_size: f32,
    pub queue_min_width: f32,
    pub drop_line_height: f32,
    pub playbar_thumbnail_size: f32,
    pub track_leading_width: f32,
    pub spacing_xxs: f32,
    pub spacing_xs: f32,
    pub spacing_2xs: f32,
    pub spacing_sm: f32,
    pub spacing_md: f32,
    pub spacing_lg: f32,
    pub spacing_xl: f32,
    pub spacing_2xl: f32,
    pub radius_sm: f32,
    pub radius_md: f32,
    pub radius_lg: f32,
    pub icon_size_sm: f32,
    pub icon_size_md: f32,
    pub icon_size_lg: f32,
    pub spinner_size: f32,
    pub text_size_xs: f32,
    pub text_size_sm: f32,
    pub text_size_md: f32,
    pub text_size_lg: f32,
    pub text_size_xl: f32,
    pub queue_btn_width: f32,
    pub volume_slider_width: f32,
    pub playbar_track_info_width: f32,
    pub time_text_width: f32,
    pub dialog_width: f32,
    pub dialog_width_lg: f32,
    pub dialog_width_xl: f32,
    pub queue_width_ratio: f32,
    pub card_width: f32,
    pub card_image_size: f32,
    pub rail_height: f32,
    pub bar_height: f32,
    pub chart_height: f32,
    pub tooltip_height: f32,
}

impl Metrics {
    pub const fn upstream() -> Self {
        Self {
            sidebar_width: 300.0,
            row_height: 48.0,
            palette_row_height: 36.0,
            palette_header_height: 26.0,
            thumbnail_size: 36.0,
            queue_min_width: 240.0,
            drop_line_height: 2.0,
            playbar_thumbnail_size: 56.0,
            track_leading_width: 30.0,
            spacing_xxs: 2.0,
            spacing_xs: 4.0,
            spacing_2xs: 6.0,
            spacing_sm: 8.0,
            spacing_md: 12.0,
            spacing_lg: 16.0,
            spacing_xl: 20.0,
            spacing_2xl: 32.0,
            radius_sm: 8.0,
            radius_md: 12.0,
            radius_lg: 16.0,
            icon_size_sm: 14.0,
            icon_size_md: 16.0,
            icon_size_lg: 18.0,
            spinner_size: 28.0,
            text_size_xs: 12.0,
            text_size_sm: 13.0,
            text_size_md: 15.0,
            text_size_lg: 18.0,
            text_size_xl: 22.0,
            queue_btn_width: 36.0,
            volume_slider_width: 80.0,
            playbar_track_info_width: 164.0,
            time_text_width: 48.0,
            dialog_width: 300.0,
            dialog_width_lg: 600.0,
            dialog_width_xl: 750.0,
            queue_width_ratio: 0.2,
            card_width: 140.0,
            card_image_size: 120.0,
            rail_height: 4.0,
            bar_height: 20.0,
            chart_height: 170.0,
            tooltip_height: 20.0,
        }
    }
}

impl Default for Metrics {
    fn default() -> Self {
        Self::upstream()
    }
}

fn scale(v: f32) -> f32 {
    if v > 0.0 {
        v
    } else {
        1.0
    }
}

fn size(name: &str, value: Option<f32>, fallback: f32) -> f32 {
    match value {
        Some(v) if v.is_finite() && v > 0.0 => v,
        Some(v) => {
            tracing::warn!("ignoring invalid rice {name}: {v}");
            fallback
        }
        None => fallback,
    }
}

impl Metrics {
    pub fn from_rice(rice: &RiceTheme) -> Self {
        let mut m = Self::default();
        let spacing = |v: f32| v * scale(rice.spacing_scale);
        m.spacing_xxs = spacing(m.spacing_xxs);
        m.spacing_xs = spacing(m.spacing_xs);
        m.spacing_2xs = spacing(m.spacing_2xs);
        m.spacing_sm = spacing(m.spacing_sm);
        m.spacing_md = spacing(m.spacing_md);
        m.spacing_lg = spacing(m.spacing_lg);
        m.spacing_xl = spacing(m.spacing_xl);
        m.spacing_2xl = spacing(m.spacing_2xl);
        m.radius_sm *= scale(rice.radius_scale);
        m.radius_md *= scale(rice.radius_scale);
        m.radius_lg *= scale(rice.radius_scale);
        m.icon_size_sm *= scale(rice.icon_scale);
        m.icon_size_md *= scale(rice.icon_scale);
        m.icon_size_lg *= scale(rice.icon_scale);
        m.spinner_size *= scale(rice.icon_scale);
        m.text_size_xs *= scale(rice.text_scale);
        m.text_size_sm *= scale(rice.text_scale);
        m.text_size_md *= scale(rice.text_scale);
        m.text_size_lg *= scale(rice.text_scale);
        m.text_size_xl *= scale(rice.text_scale);
        m.dialog_width *= scale(rice.dialog_scale);
        m.dialog_width_lg *= scale(rice.dialog_scale);
        m.dialog_width_xl *= scale(rice.dialog_scale);
        m.sidebar_width = size("sidebar_width", rice.sidebar_width, m.sidebar_width);
        m.row_height = size("row_height", rice.row_height, m.row_height);
        m.thumbnail_size = size("thumbnail_size", rice.thumbnail_size, m.thumbnail_size);
        m.playbar_thumbnail_size = size(
            "playbar_thumbnail_size",
            rice.playbar_thumbnail_size,
            m.playbar_thumbnail_size,
        );
        m.queue_min_width = size("queue_min_width", rice.queue_min_width, m.queue_min_width);
        m.track_leading_width = size(
            "track_leading_width",
            rice.track_leading_width,
            m.track_leading_width,
        );
        m.card_width = size("card_width", rice.card_width, m.card_width);
        m.card_image_size = size("card_image_size", rice.card_image_size, m.card_image_size);
        m.rail_height = size("rail_height", rice.rail_height, m.rail_height);
        m.bar_height = size("bar_height", rice.bar_height, m.bar_height);
        m.chart_height = size("chart_height", rice.chart_height, m.chart_height);
        m.tooltip_height = size("tooltip_height", rice.tooltip_height, m.tooltip_height);
        if let Some(v) = rice.queue_width_ratio {
            if v.is_finite() {
                m.queue_width_ratio = v.clamp(0.0, 1.0);
            } else {
                tracing::warn!("ignoring invalid rice queue_width_ratio: {v}");
            }
        }
        m
    }
}

static METRICS: RwLock<Metrics> = RwLock::new(Metrics::upstream());

static INIT: OnceLock<()> = OnceLock::new();

fn ensure_init() {
    INIT.get_or_init(|| {
        let rice = RiceTheme::load();
        if let Ok(mut m) = METRICS.write() {
            *m = Metrics::from_rice(&rice);
        }
    });
}

pub fn metrics() -> Metrics {
    ensure_init();
    METRICS.read().map_or_else(|_| Metrics::default(), |m| *m)
}

/// Re-read `theme.json`, refresh metrics, and return the parsed overrides
/// (for palette/font/background use by the caller).
pub fn refresh() -> RiceTheme {
    let rice = RiceTheme::load();
    if let Ok(mut m) = METRICS.write() {
        *m = Metrics::from_rice(&rice);
    }
    let _ = INIT.set(());
    rice
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hex_colors_parse() {
        let c = parse_hex_color("#ff79c6").unwrap();
        assert_eq!(
            (c.r, c.g, c.b, c.a),
            (1.0, 121.0 / 255.0, 198.0 / 255.0, 1.0)
        );
        let c = parse_hex_color("#11223344").unwrap();
        assert_eq!(c.a, 68.0 / 255.0);
        let c = parse_hex_color("abc").unwrap();
        assert_eq!(c.r, 0xaa as f32 / 255.0);
        assert!(parse_hex_color("#zzzzzz").is_none());
        assert!(parse_hex_color("#12345").is_none());
        assert!(parse_hex_color("").is_none());
    }

    #[test]
    fn palette_overrides_apply_selectively() {
        let rice: RiceTheme =
            serde_json::from_str(r##"{"accent":"#ff0000","bg":"#01020380"}"##).unwrap();
        let mut palette = Palette::dark();
        let before = palette.fg;
        rice.apply_palette(&mut palette);
        assert_eq!(palette.accent, Color::from_rgb8(255, 0, 0));
        assert_eq!(palette.bg.a, 128.0 / 255.0);
        assert_eq!(palette.fg, before);
    }

    #[test]
    fn metrics_scales_and_individual_fields_win() {
        let rice: RiceTheme = serde_json::from_str(
            r#"{"spacing_scale":2.0,"text_scale":1.5,"sidebar_width":260.0,"radius_scale":0.5}"#,
        )
        .unwrap();
        let m = Metrics::from_rice(&rice);
        assert_eq!(m.spacing_md, 24.0);
        assert_eq!(m.text_size_md, 22.5);
        assert_eq!(m.sidebar_width, 260.0);
        assert_eq!(m.radius_md, 6.0);
        assert_eq!(m.row_height, 48.0);
    }

    #[test]
    fn absent_scales_default_to_upstream_size() {
        // Regression: derived Default gave scales of 0.0, shrinking the
        // whole UI to 1% whenever theme.json was missing or partial.
        for rice in [
            RiceTheme::default(),
            serde_json::from_str("{}").unwrap(),
            serde_json::from_str(r##"{"accent":"#ff0000"}"##).unwrap(),
        ] {
            let m = Metrics::from_rice(&rice);
            assert_eq!(m.spacing_md, 12.0);
            assert_eq!(m.text_size_md, 15.0);
            assert_eq!(m.radius_md, 12.0);
            assert_eq!(m.icon_size_md, 16.0);
            assert_eq!(m.dialog_width, 300.0);
            assert_eq!(m.spinner_size, 28.0);
            assert_eq!(m.sidebar_width, 300.0);
        }
        assert_eq!(scale(0.0), 1.0);
        assert_eq!(scale(-3.0), 1.0);
        assert_eq!(scale(2.0), 2.0);
    }

    #[test]
    fn bogus_scale_falls_back_to_one() {
        let rice: RiceTheme = serde_json::from_str(r#"{"spacing_scale":-2.0}"#).unwrap();
        assert_eq!(Metrics::from_rice(&rice).spacing_md, 12.0);
    }

    #[test]
    fn malformed_scale_is_a_parse_error() {
        assert!(serde_json::from_str::<RiceTheme>(r#"{"spacing_scale":"big"}"#).is_err());
        assert!(serde_json::from_str::<RiceTheme>(r#"{"text_scale":null}"#).is_err());
    }

    #[test]
    fn invalid_individual_sizes_keep_defaults() {
        let rice: RiceTheme =
            serde_json::from_str(r#"{"row_height":0.0,"sidebar_width":-5.0,"chart_height":0.0}"#)
                .unwrap();
        let m = Metrics::from_rice(&rice);
        assert_eq!(m.row_height, 48.0);
        assert_eq!(m.sidebar_width, 300.0);
        assert_eq!(m.chart_height, 170.0);

        for bad in [f32::INFINITY, f32::NEG_INFINITY, f32::NAN] {
            let rice = RiceTheme {
                row_height: Some(bad),
                card_width: Some(bad),
                ..Default::default()
            };
            let m = Metrics::from_rice(&rice);
            assert_eq!(m.row_height, 48.0);
            assert_eq!(m.card_width, 140.0);
        }
    }

    #[test]
    fn unknown_field_is_a_parse_error() {
        assert!(serde_json::from_str::<RiceTheme>(r#"{"row_hieght":48.0}"#).is_err());
    }

    #[test]
    fn unknown_bg_image_fit_is_dropped() {
        let rice: RiceTheme = serde_json::from_str(r#"{"bg_image_fit":"strecth"}"#).unwrap();
        assert_eq!(rice.bg_image_fit, None);
        let rice: RiceTheme = serde_json::from_str(r#"{"bg_image_fit":"contain"}"#).unwrap();
        assert_eq!(rice.bg_image_fit.as_deref(), Some("contain"));
    }

    #[test]
    fn relative_paths_join_config_dir() {
        let config = Path::new("/tmp/goosemusic-test-config");
        assert_eq!(
            resolve_path("background.png", None, config),
            config.join("background.png")
        );
        assert_eq!(
            resolve_path("nested/dir/background.png", None, config),
            config.join("nested/dir/background.png")
        );
        assert_eq!(
            resolve_path("/usr/share/background.png", None, config),
            PathBuf::from("/usr/share/background.png")
        );
        assert_eq!(
            resolve_path(
                "~/Pictures/background.png",
                Some(OsStr::new("/home/user")),
                config
            ),
            PathBuf::from("/home/user/Pictures/background.png")
        );
        assert_eq!(
            resolve_path("~", Some(OsStr::new("/home/user")), config),
            PathBuf::from("/home/user")
        );
    }
}
