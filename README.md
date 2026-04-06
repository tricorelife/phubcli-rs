<p align="center">
<a href="http://makeapullrequest.com"><img src="https://img.shields.io/badge/PRs-welcome-brightgreen.svg"></a>
<img src="https://img.shields.io/badge/os-linux-brightgreen">
<img src="https://img.shields.io/badge/os-mac-yellowgreen">
<img src="https://img.shields.io/badge/interface-terminal-blue">
<img src="https://img.shields.io/badge/player-mpv-red">
<img src="https://img.shields.io/badge/language-Rust-orange">
</p>

<h1 align="center">phub-cli</h1>

<h3 align="center">
A terminal-based video browser written in Rust.<br>
Browse, search, and stream directly from <a href="https://www.pornhub.com/">pornhub.com</a> — no browser required.
</h3>

<p align="center"><b>Made with lust. Rewritten in Rust.</b></p>

---

## Features

- Browse 200+ categories via fzf
- Search videos by keyword with relevance filtering
- Paginated results for categories and search
- Instant streaming via mpv + yt-dlp
- Download in multiple qualities: 1080p / 720p / 480p / 360p
- Open videos in your default browser
- Background update checker on startup
- Auto-detects Chrome / Firefox / Safari / Brave for cookie extraction
- Zero Python / Bash dependencies — single static binary

---

## Architecture

This is a **Cargo workspace** with two crates:

```
crates/
├── phubcli/        # lib crate — core API, can be used by any Rust project
│   ├── client.rs   # Client struct with async methods
│   ├── api.rs      # categories() — JSON API
│   ├── scraper.rs  # search() / videos_by_category() — HTML scraping
│   ├── player.rs   # play_video / download_video / open_in_browser
│   ├── updater.rs  # GitHub update check
│   └── error.rs    # PhubError + Result<T>
└── phub-cli/       # bin crate — TUI entry point
    ├── main.rs     # main loop
    ├── ui.rs       # ASCII logo, ANSI menus
    └── fzf.rs      # fzf subprocess wrapper
```

---

## Installation

### Dependencies

| Tool | Purpose |
|------|---------|
| `mpv` | Video playback |
| `fzf` | Interactive selection |
| `yt-dlp` | Stream extraction & download |
| `cargo` | Build (not needed after install) |

**macOS:**
```bash
brew install mpv fzf yt-dlp
```

**Arch Linux:**
```bash
sudo pacman -S mpv fzf yt-dlp
```

**Debian / Ubuntu:**
```bash
sudo apt install mpv fzf
pip install yt-dlp
```

### Build & Install

```bash
git clone https://github.com/curtosis-org/phub-cli.git
cd phub-cli
sudo ./install.sh
```

`install.sh` runs `cargo build --release` and copies the binary to `/usr/local/bin/phub-cli`.

### Uninstall

```bash
sudo ./uninstall.sh
```

---

## Usage

```bash
phub-cli
```

Navigate with arrow keys + Enter. Esc cancels fzf at any point.

| Key | Action |
|-----|--------|
| `1` | Browse categories |
| `2` | Search videos |
| `u` | Update phub-cli |
| `q` | Quit |

---

## Environment Variables

| Variable | Default | Description |
|----------|---------|-------------|
| `PHUBCLI_BROWSER` | auto-detect | Browser for cookie extraction (`chrome`, `firefox`, `safari`, `brave`) |
| `PHUBCLI_FZF_THEME` | `1` | Set to `0` to disable custom fzf colors |
| `PHUBCLI_BLINK` | `0` | Set to `1` to enable blinking title on home screen |

```bash
# Examples
PHUBCLI_BROWSER=firefox phub-cli
PHUBCLI_FZF_THEME=0 phub-cli
```

---

## Integrating the Library

Add to your `Cargo.toml`:

```toml
[dependencies]
phubcli = { git = "https://github.com/curtosis-org/phub-cli" }
tokio = { version = "1", features = ["full"] }
```

Use in your project:

```rust
use phubcli::{Client, Quality, play_video, download_video};

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let client = Client::new();

    // Fetch all categories
    let categories = client.categories().await?;
    println!("{} categories found", categories.len());

    // Search videos
    let results = client.search("amateur", 1).await?;
    if let Some(video) = results.first() {
        println!("First result: {} ({})", video.title, video.viewkey);

        // Play with mpv
        play_video(&video.viewkey)?;

        // Or download at 720p
        download_video(&video.viewkey, Quality::P720)?;
    }

    Ok(())
}
```

**Public API:**

```rust
// Types
pub struct Client;
pub struct Category { pub id: u32, pub name: String }
pub struct Video    { pub viewkey: String, pub title: String }
pub enum   Quality  { Best, P720, P480, P360 }
pub enum   PhubError { Http(..), Parse(..), Command(..), MissingDep(..) }

// Client methods (async)
client.categories() -> Result<Vec<Category>>
client.search(query: &str, page: u32) -> Result<Vec<Video>>
client.videos_by_category(id: u32, page: u32) -> Result<Vec<Video>>
client.check_update(local_hash: &str) -> Result<bool>

// Standalone functions
play_video(viewkey: &str) -> Result<()>
download_video(viewkey: &str, quality: Quality) -> Result<()>
open_in_browser(viewkey: &str) -> Result<()>
```

---

## Downloads

Videos are saved to:

```
~/Videos/phub-cli/<title>.mp4
```

Open in Finder (macOS):
```bash
open ~/Videos/phub-cli/
```

---

## Troubleshooting

**Video fails to play / download:**
- Make sure yt-dlp is up to date: `yt-dlp -U`
- The video may be geo-blocked or removed
- Try a different browser for cookies: `PHUBCLI_BROWSER=safari phub-cli`

**fzf / mpv / yt-dlp not found:**
- The binary checks for these at startup and prints which one is missing

---

## Supported Platforms

| Platform | Status |
|----------|--------|
| macOS (Apple Silicon / Intel) | ✅ Tested |
| Linux (Arch, Debian, Fedora) | ✅ Tested |
| WSL | ⚠️ May work |
| Windows | ✗ Not supported |

---

## Disclaimer

This project does not host, store, or distribute any media.
It only provides a terminal interface to publicly accessible content.
Use responsibly and in accordance with your local laws.

---

**Inspired by ani-cli. Built for terminals. Powered by curiosity and Rust.**
