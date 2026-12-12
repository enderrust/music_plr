#!/usr/bin/env bash
# Generate platform icons from the SVG source.
#
# Requires: ImageMagick (convert/magick)
# Output:   windows/app.ico, icons/logo.svg (copy)
set -euo pipefail

SVG="icons/app-icon.svg"
WIN_DIR="windows"

HAS_IMAGEMAGICK=false
if command -v convert >/dev/null 2>&1 || command -v magick >/dev/null 2>&1; then
	HAS_IMAGEMAGICK=true
fi

if $HAS_IMAGEMAGICK; then
	# Prefer 'magick' (ImageMagick 7); fall back to 'convert' (ImageMagick 6).
	# On Windows 'convert' is an NTFS utility, so try magick first.
	convert() { command magick "$@" 2>/dev/null || command convert "$@"; }
fi

mkdir -p "$WIN_DIR" "icons"

# ── Windows .ico ──────────────────────────────────────────────
if $HAS_IMAGEMAGICK; then
	echo "Generating Windows .ico ..."
	TMP=$(mktemp -d)
	trap 'rm -rf "$TMP"' EXIT

	for size in 16 32 48 64 128 256; do
		convert -background none "$SVG" -resize "${size}x${size}" -gravity center -extent "${size}x${size}" "$TMP/$size.png"
	done

	convert "$TMP/16.png" "$TMP/32.png" "$TMP/48.png" \
		"$TMP/64.png" "$TMP/128.png" "$TMP/256.png" \
		"$WIN_DIR/app.ico"
	echo "  -> $WIN_DIR/app.ico"
else
	echo "Skipping Windows .ico (ImageMagick not found)"
fi

# ── Linux SVG (copy to icons dir) ────────────────────────────
# The SVG is already in icons/logo.svg — nothing to do here.
echo "  -> icons/logo.svg (already present)"

echo "Done. Generated: .ico, .svg"
