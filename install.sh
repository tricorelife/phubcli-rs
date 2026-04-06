#!/usr/bin/env bash
set -euo pipefail

if [ "$EUID" -ne 0 ]; then
  echo "Please run as root: sudo ./install.sh"
  exit 1
fi

PREFIX="/usr/local"
BIN="$PREFIX/bin"
SHARE="$PREFIX/share/phub-cli"

echo "▶ Installing phub-cli (Rust edition)"

# ── Dependency checks ────────────────────────────────────────────────────────
for dep in mpv fzf yt-dlp cargo; do
  if ! command -v "$dep" >/dev/null 2>&1; then
    echo "❌ Missing dependency: $dep"
    exit 1
  fi
done

# ── Build ────────────────────────────────────────────────────────────────────
echo "▶ Building release binary"
SCRIPT_DIR="$(cd "$(dirname "$0")" && pwd)"
if [ -n "${SUDO_USER:-}" ]; then
  sudo -u "$SUDO_USER" cargo build --release --manifest-path "$SCRIPT_DIR/Cargo.toml"
else
  cargo build --release --manifest-path "$SCRIPT_DIR/Cargo.toml"
fi

# ── Install ──────────────────────────────────────────────────────────────────
echo "▶ Installing binary"
mkdir -p "$BIN" "$SHARE"
cp "$SCRIPT_DIR/target/release/phub-cli" "$BIN/phub-cli"
chmod +x "$BIN/phub-cli"

# ── Version hash ─────────────────────────────────────────────────────────────
echo "▶ Saving version info"
if command -v git >/dev/null 2>&1 && [ -d "$SCRIPT_DIR/.git" ]; then
  git -C "$SCRIPT_DIR" rev-parse HEAD > "$SHARE/.version"
else
  echo "unknown" > "$SHARE/.version"
fi

echo
echo "✅ phub-cli installed successfully"
echo "▶ Run it with: phub-cli"
