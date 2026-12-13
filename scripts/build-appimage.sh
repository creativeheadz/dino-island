#!/usr/bin/env bash
set -euo pipefail

ROOT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
DIST_DIR="$ROOT_DIR/dist"
APPDIR="$DIST_DIR/DinoIsland.AppDir"
OUT_APPIMAGE="$DIST_DIR/Dino-Island-x86_64.AppImage"
TOOL="$DIST_DIR/appimagetool-x86_64.AppImage"

cd "$ROOT_DIR"

echo "==> Building release binary..."
cargo build --release

echo "==> Assembling AppDir..."
rm -rf "$APPDIR"
mkdir -p "$APPDIR/usr/bin"
mkdir -p "$APPDIR/usr/lib"
mkdir -p "$APPDIR/usr/share/dino-island"
mkdir -p "$APPDIR/usr/share/icons/hicolor/256x256/apps"
mkdir -p "$APPDIR/usr/share/icons/hicolor/scalable/apps"

cp "$ROOT_DIR/target/release/dino_island" "$APPDIR/usr/bin/dino-island"
strip "$APPDIR/usr/bin/dino-island" || true
cp -r "$ROOT_DIR/assets" "$APPDIR/usr/share/dino-island/assets"

cp "$ROOT_DIR/packaging/dino-island.desktop" "$APPDIR/dino-island.desktop"
cp "$ROOT_DIR/packaging/dino-island.png" "$APPDIR/dino-island.png"
cp "$ROOT_DIR/packaging/dino-island.png" "$APPDIR/usr/share/icons/hicolor/256x256/apps/dino-island.png"
cp "$ROOT_DIR/packaging/dino-island.svg" "$APPDIR/usr/share/icons/hicolor/scalable/apps/dino-island.svg"

for lib in libxkbcommon.so.0 libxkbcommon-x11.so.0; do
  path="$(ldconfig -p | awk -v l="$lib" '$1 == l && $2 ~ /x86-64/ {print $NF; exit}')"
  if [[ -n "${path:-}" && -f "$path" ]]; then
    cp -L "$path" "$APPDIR/usr/lib/$lib"
  fi
done

cat > "$APPDIR/AppRun" << 'EOF'
#!/usr/bin/env bash
HERE="$(dirname "$(readlink -f "$0")")"
export LD_LIBRARY_PATH="${HERE}/usr/lib${LD_LIBRARY_PATH:+:$LD_LIBRARY_PATH}"
export DINO_ISLAND_ASSETS_DIR="${DINO_ISLAND_ASSETS_DIR:-${HERE}/usr/share/dino-island/assets}"
exec "${HERE}/usr/bin/dino-island" "$@"
EOF
chmod +x "$APPDIR/AppRun"

if [[ ! -x "$TOOL" ]]; then
  echo "==> Downloading appimagetool..."
  curl -fsSL -o "$TOOL" "https://github.com/AppImage/appimagetool/releases/download/continuous/appimagetool-x86_64.AppImage"
  chmod +x "$TOOL"
fi

echo "==> Packaging $OUT_APPIMAGE..."
rm -f "$OUT_APPIMAGE"
ARCH=x86_64 APPIMAGE_EXTRACT_AND_RUN=1 "$TOOL" "$APPDIR" "$OUT_APPIMAGE"
chmod +x "$OUT_APPIMAGE"

echo "==> Done: $OUT_APPIMAGE ($(du -h "$OUT_APPIMAGE" | cut -f1))"
