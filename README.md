# GooseMusic TinySkia

This repository is an independent TinySkia fork of GooseMusic, currently based on GooseMusic v1.8.1 and using Iced's TinySkia renderer. The goal of this fork is to get TinySkia working without changing the rest of the app.

The v1.8.1 TinySkia migration is on [migration/upstream-v1.8.1-tiny-skia](https://github.com/enderrust/music_plr/tree/migration/upstream-v1.8.1-tiny-skia).

## Changes

- Based on GooseMusic `v1.8.1`.
- Uses Iced `0.14`.
- Resolves `iced_tiny_skia 0.14.1` and `tiny-skia 0.11.4`.
- Enables the Iced `tiny-skia` feature.
- Removes the single explicit Iced `wgpu` feature.
- Keeps `image`, `svg`, `tokio`, `canvas`, `advanced`, `crisp`, `web-colors`, and `wayland`; the `x11` feature is dropped (Wayland-only fork).
- Updates `Cargo.lock`.
- Incorporates upstream changes through GooseMusic `v1.8.1`, including the InnerTube migration that replaces the Python/`ytmusicapi` search path and multi-author tracks.
- Retains the fork's GitHub Releases updater and cross-platform release packaging.
- Optional providers (Bandcamp/SoundCloud/Audius/Last.fm/MusicBrainz), custom Subsonic/Jellyfin/S3 servers, the Statistics page, and Genius/NetEase lyrics sit behind Cargo features, all **default on** — fork releases build with default features (full upstream provider set, 30.9 MB binary). `--no-default-features` remains available for a minimal YouTube+local build (24.6 MB) if you want it yourself.
- `theme.json` rice overrides: full palette, layout scales/sizes, font, transparent window, background image (see [Rice](#rice-themejson) below).
- Faster startup: no `yt-dlp --version` subprocess at boot and no per-file sniffing of the thumbnail cache.
- macOS release builds restored: `build-macos` job (aarch64 + x86_64 `.app` tarballs) alongside Linux and Windows.

The v1.8.1 migration updates the renderer configuration, fork updater, release packaging, and documentation. WGPU-only package records were dropped from the lockfile; a few inactive WGPU-named records remain. No WGPU crate is in the active dependency graph.

The release pipeline publishes Linux (`tar.gz`), macOS (`.app` in `tar.gz`, aarch64 + x86_64), and Windows (`zip`) assets with SHA-256 sidecars as a GitHub Release built from the `CHANGELOG.md` section for the tagged upstream version.

## Memory usage

Measured 2026-12-12 on Linux x86_64 (Wayland/Hyprland), existing user
profile, settled idle (RSS = `VmRSS`, PSS = `Pss` from
`/proc/<pid>/smaps_rollup`, sampled every 2 s for 16–20 s):

| Build | RSS | PSS |
|---|---:|---:|
| Upstream v1.8.1 (wgpu) | 94.1 MB | 87.1 MB |
| TinySkia fork v1.8.1 (default features) | 35.2 MB | 28.2 MB |
| TinySkia fork v1.8.1 (`--no-default-features`) | 33.4 MB | 26.5 MB |

Against upstream wgpu at idle, the TinySkia fork used approximately
**65% less RSS and 70% less PSS** in this protocol. The feature-gated
build is a further ~5% under the full-feature fork at idle; its main
win is binary size (24.6 MB vs 30.9 MB).

Caveat: with a fresh empty profile, first-run loading (home sections,
artwork, dependency/update checks) inflates every build to roughly
170–190 MB RSS/PSS and largely erases the renderer difference (fork
debloat: 184.5/177.5 MB vs upstream: 171.4/164.3 MB settled in that
protocol, reproduced on repeat runs). Profile state and measurement
timing dominate; treat the idle numbers above as daily-driver idle,
not peak-under-load figures.

## Build and testing

The v1.8.1 migration branch passes `scripts/verify.sh` (nightly fmt, clippy, the full test suite — 508 tests with default features, 444 with `--no-default-features` — and the docs check). Optimized release builds (`cargo build --release --locked`, with and without default features) complete successfully on Linux x86_64 with LTO, `codegen-units = 1`, `panic = "abort"`, and stripping enabled.

The TinySkia renderer configuration remains the same as the v1.7.0 version that passed local runtime checks for audio playback, album artwork, mosaic rendering, and SVG rendering. Validation remains local, not a cross-platform test matrix; no FPS or speed improvement is claimed.

Older local measurements (v1.7.0 era, protocol not recorded) put the
fork at 72–74 MB RSS either way; the 2026-12-12 re-measurement above
supersedes them. These are local measurements, not universal
performance guarantees.

## Cross-platform compatibility

For v1.8.1, cross-platform compatibility is expected but not confirmed. Windows and macOS builds are produced by CI (macOS compilation verified on GitHub macOS runners for both arches); I have not run them on real Windows/macOS hardware or other Linux distributions for this release, so no measured compatibility rate is claimed.

The renderer change is configuration: Iced's TinySkia feature enabled, the explicit `wgpu` feature removed, and the X11 feature dropped (this fork targets Wayland sessions). On top of upstream v1.8.1 the fork also carries the debloat feature gates, the `theme.json` rice layer, the fork updater, and small playback/startup optimizations (player-client persistence and early exit, smaller thumbnail renditions, no boot-time subprocess probes). The core playback path — yt-dlp streaming into the cache file while symphonia decodes — is upstream's.

Basically, I changed how the interface is drawn and how much of the app ships, not how music plays. The build and runtime checks passed on Linux x86_64. Compatibility on Windows, macOS, and other Linux distributions is expected, but not confirmed on real hardware.

## Known issue

Very long track titles can sometimes overlap the next row in the upright track list. It is a small visual issue and was left as-is.

## Build

You need the Rust toolchain.

```bash
git clone --branch migration/upstream-v1.8.1-tiny-skia https://github.com/enderrust/music_plr.git
cd music_plr
cargo build --release --locked
```

Fork releases build with the default Cargo features: the full upstream
provider set (YouTube, SoundCloud, MusicBrainz, Bandcamp, Audius, Last.fm,
local, custom Subsonic/Jellyfin/S3 servers), all lyrics providers, and
Statistics. Adding `--no-default-features` to the command above builds a
minimal variant instead: only YouTube + local playback,
LRCLIB/LrcMux/LyricsOvh lyrics, no Statistics page, no custom servers, and
no Bandcamp/SoundCloud/Audius/Last.fm/MusicBrainz providers (24.6 MB vs
30.9 MB).

## Rice (theme.json)

Drop a `theme.json` next to `config.json` (in the GooseMusic config
directory) to override the look without recompiling. Colors accept
`#rrggbb` / `#rrggbbaa` / `#rgb`; alpha colors make panels translucent.
Applied at startup and whenever the theme kind is rebuilt (Settings
theme picker or the `=theme` palette field). Playback is unaffected.

```json
{
  "accent": "#ff00aa",
  "bg": "#101018cc",
  "bg_secondary": "#181826b3",
  "fg": "#e8e8f0",
  "spacing_scale": 1.15,
  "radius_scale": 1.4,
  "text_scale": 1.05,
  "sidebar_width": 340,
  "font_family": "JetBrains Mono",
  "font_file": "~/fonts/JetBrainsMono.ttf",
  "transparent_window": true,
  "bg_image": "~/Pictures/wallpaper.png",
  "bg_image_opacity": 0.55,
  "bg_image_fit": "cover"
}
```

Color keys: `bg`, `bg_secondary`, `bg_tertiary`, `bg_hover`, `bg_current`,
`accent`, `accent_hover`, `button`, `button_hover`, `fg`, `fg_accent`,
`fg_secondary`, `fg_muted`, `overlay`, `danger`, `danger_hover`,
`fg_on_accent`, `fg_on_danger`. Size keys: `sidebar_width`, `row_height`,
`thumbnail_size`, `playbar_thumbnail_size`, `queue_min_width`,
`track_leading_width`, `card_width`, `card_image_size`, `rail_height`,
`bar_height`, `chart_height`, `tooltip_height`, `queue_width_ratio`, plus
scales `spacing_scale`, `radius_scale`, `text_scale`, `icon_scale`,
`dialog_scale`.

The binary is in `target/release/`.

The `v1.8.1-tiny-skia.1` release is cut from this branch's `v1.8.1-tiny-skia.1` tag and published on [GitHub Releases](https://github.com/enderrust/music_plr/releases/tag/v1.8.1-tiny-skia.1) by the release workflow (Linux tarball + Windows zip, each with a `.sha256` sidecar). The in-app updater follows the fork's releases from there.

## Links

- [TinySkia v1.8.1 migration branch](https://github.com/enderrust/music_plr/tree/migration/upstream-v1.8.1-tiny-skia)
- [v1.8.1 migration commit history](https://github.com/enderrust/music_plr/commits/migration/upstream-v1.8.1-tiny-skia)
- [Release v1.8.1-tiny-skia.1](https://github.com/enderrust/music_plr/releases/tag/v1.8.1-tiny-skia.1)
- [Original GooseMusic project](https://github.com/GooseOb/music_plr)
