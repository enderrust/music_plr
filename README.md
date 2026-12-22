# GooseMusic TinySkia

An independent fork of [GooseMusic](https://github.com/GooseOb/music_plr)
(currently based on upstream **v1.8.1**), built around one idea: render the
Iced UI with the CPU **TinySkia** backend instead of wgpu, and ship less —
smaller binary, less RAM, less CPU — without changing how music plays.

On top of TinySkia this fork adds a debloat feature set (full upstream
parity by default, a minimal YouTube+local build on request), a fully
overridable `theme.json` look ("rice" layer), and startup/playback
optimizations. The core playback path is upstream's: yt-dlp streams into a
cache file while symphonia decodes the growing file.

The v1.8.1 migration lives on the
[migration/upstream-v1.8.1-tiny-skia](https://github.com/enderrust/music_plr/tree/migration/upstream-v1.8.1-tiny-skia)
branch. Releases are tagged `v1.8.1-tiny-skia.N` from that branch.

## What you get

Everything upstream GooseMusic does, with the fork's renderer and trims:

- Search and stream from **YouTube** (InnerTube, no Python), **SoundCloud**,
  **Bandcamp**, **Audius**, **Last.fm**, **MusicBrainz**, and **local files**
- Custom **Subsonic / Jellyfin / S3** servers (add, edit, test, manage
  playlists on the server)
- Playlists (local, server, S3-stored snapshots), library, trashbin,
  recently played, downloads, queue and radio
- Synced/plain lyrics from LRCLIB, LrcMux, LyricsOvh, Genius, NetEase, plus
  AI translation
- Home page (continue listening, provider shelves), artist/album/playlist
  pages, command palette
- Statistics (listening time, top tracks/artists/genres) — **off by
  default**, enable in Settings
- OS media controls (MPRIS on Linux, SMTC on Windows, Now Playing on
  macOS) and a self-updater that follows this fork's releases

## Fork changes vs upstream v1.8.1

- Iced `tiny-skia` feature enabled, explicit `wgpu` feature removed (no
  wgpu crates in the active dependency graph). Iced `0.14` line,
  `iced_tiny_skia 0.14.1`, `tiny-skia 0.11.4`.
- Wayland only on Linux: the Iced `x11` feature is dropped.
- Symphonia narrowed from `features = ["all"]` to the decoders actually
  used (aac, aiff, alac, flac, isomp4, mp3, ogg/vorbis, pcm, wav + metadata).
- Optional providers (Bandcamp/SoundCloud/Audius/Last.fm/MusicBrainz),
  custom servers, Statistics, and Genius/NetEase lyrics sit behind Cargo
  features, all **default on**. Fork releases build the full set
  (31.0 MB binary); `--no-default-features` builds a minimal YouTube+local
  variant (24.6 MB, local measurement) — see [Build](#build).
- `theme.json` rice overrides: full palette, layout scales/sizes, font,
  transparent window, background image — see [Rice](#rice-themejson).
- Faster startup: no `yt-dlp --version` subprocess at boot, and the
  thumbnail cache index no longer opens/sniffs every cached file.
- Playback/search trims: the yt-dlp player client winner persists across
  restarts and its race exits early on an audio-only winner; YouTube
  thumbnails pick the smallest ≥240px rendition instead of the largest.
- The self-updater follows this fork's GitHub Releases
  (`v1.8.1-tiny-skia.N` tags) instead of crates.io/upstream.
- Release pipeline publishes Linux (tarball), macOS (`.app` tarballs,
  aarch64 + x86_64), and Windows (zip) assets with SHA-256 sidecars. The
  macOS job builds both architectures in a single runner job.

## Installation

**Script (Linux/macOS):**

```sh
curl -fsSL "https://raw.githubusercontent.com/enderrust/music_plr/migration/upstream-v1.8.1-tiny-skia/scripts/install.sh" | bash
```

Use the install script from the release tag for a pinned version; the
script detects your platform/architecture and installs the matching
latest release asset (the binary into `~/.local/bin` on Linux,
`Goosemusic.app` into `/Applications` on macOS; Windows is not supported
by the script).

**Manual:** download the asset for your platform from
[GitHub Releases](https://github.com/enderrust/music_plr/releases), verify
the `.sha256` sidecar, unpack, and run `goosemusic`:

| Platform | Asset |
|---|---|
| Linux x86_64 | `goosemusic-x86_64-unknown-linux-gnu.tar.gz` |
| macOS Apple silicon | `goosemusic-aarch64-apple-darwin.tar.gz` (contains `Goosemusic.app`) |
| macOS Intel | `goosemusic-x86_64-apple-darwin.tar.gz` (contains `Goosemusic.app`) |
| Windows x86_64 | `goosemusic-x86_64-pc-windows-msvc.zip` (contains `goosemusic.exe`) |

macOS builds are unsigned/not notarized: on first launch, right-click the
app and choose **Open** (or remove the quarantine attribute with
`xattr -dr com.apple.quarantine Goosemusic.app`).

**Runtime prerequisites:** the binary is self-contained. On first launch
it checks for `yt-dlp` and can download a managed copy for you — accept
the prompt. On Linux it also uses your D-Bus session bus for media keys.
Nothing else needs manual installation to search, stream, or download.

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
win is binary size (24.6 MB vs 31.0 MB).

Caveat: with a fresh empty profile, first-run loading (home sections,
artwork, dependency/update checks) inflates every build to roughly
170–190 MB RSS/PSS and largely erases the renderer difference (fork
debloat: 184.5/177.5 MB vs upstream: 171.4/164.3 MB settled in that
protocol, reproduced on repeat runs). Profile state and measurement
timing dominate; treat the idle numbers above as daily-driver idle,
not peak-under-load figures.

Older local measurements (v1.7.0 era, protocol not recorded) put the
fork at 72–74 MB RSS either way; the 2026-12-12 re-measurement above
supersedes them. These are local measurements, not universal
performance guarantees.

## Build

You need the Rust toolchain (stable) and, at runtime, `yt-dlp` (the app
can download a managed copy on first launch).

```bash
git clone --branch migration/upstream-v1.8.1-tiny-skia https://github.com/enderrust/music_plr.git
cd music_plr
cargo build --release --locked
```

That builds the full feature set (all providers, Statistics, custom
servers) — the same configuration as fork releases.

For the minimal variant (YouTube + local only, no Statistics page, no
custom servers, no Bandcamp/SoundCloud/Audius/Last.fm/MusicBrainz, no
Genius/NetEase lyrics; locally measured 24.6 MB vs 31.0 MB for the full
build):

```bash
cargo build --release --locked --no-default-features
```

Other quality gates on the migration branch:

```sh
scripts/verify.sh   # nightly fmt + clippy + full test suite + docs check
```

The binary lands in `target/release/`. Linux builds are Wayland-only
(the Iced `x11` feature is dropped); macOS and Windows use their native
windowing/media-control backends.

## Rice (theme.json)

Drop a `theme.json` next to `config.json` (in the GooseMusic config
directory) to override the look without recompiling. Colors accept
`#rrggbb` / `#rrggbbaa` / `#rgb`; alpha colors make panels translucent.
Missing fields keep the built-in defaults, so a partial file is fine.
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
`dialog_scale` (absent or non-positive = 1.0).

## Data locations

- Configuration: `~/.config/goosemusic` (`config.json`, optional `theme.json`)
- Application data: `~/.local/share/goosemusic` (library, playlists, managed yt-dlp)
- Cache: `~/.cache/goosemusic` (stream/thumbnail/lyrics caches)

## Known limitations

- **Linux is Wayland-only** in this fork (no X11 build).
- macOS/Windows builds are produced by CI but have not been run on real
  hardware for this release; the macOS app is unsigned (see Installation).
- Very long track titles can sometimes overlap the next row in the
  upright track list (inherited upstream quirk, left as-is).
- Search "Load More" on YouTube falls back to a slower `yt-dlp` search
  subprocess beyond page 1 (the InnerTube continuation token is not
  retained yet).

## Links

- [Migration branch](https://github.com/enderrust/music_plr/tree/migration/upstream-v1.8.1-tiny-skia)
- [Releases](https://github.com/enderrust/music_plr/releases)
- [Original GooseMusic project](https://github.com/GooseOb/music_plr)
