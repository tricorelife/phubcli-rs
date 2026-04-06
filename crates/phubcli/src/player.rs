use std::path::PathBuf;
use std::process::Command;
use std::time::Instant;

use crate::error::{PhubError, Result};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Quality {
    Best,
    P720,
    P480,
    P360,
}

impl Quality {
    pub fn ytdl_format(&self) -> &'static str {
        match self {
            Quality::Best => "bestvideo+bestaudio/best",
            Quality::P720 => "bestvideo[height<=720]+bestaudio/best[height<=720]",
            Quality::P480 => "bestvideo[height<=480]+bestaudio/best[height<=480]",
            Quality::P360 => "bestvideo[height<=360]+bestaudio/best[height<=360]",
        }
    }

    pub fn label(&self) -> &'static str {
        match self {
            Quality::Best => "Best (1080p+)",
            Quality::P720 => "720p",
            Quality::P480 => "480p",
            Quality::P360 => "360p",
        }
    }
}

fn video_url(viewkey: &str) -> String {
    format!("https://www.pornhub.com/view_video.php?viewkey={viewkey}")
}

/// Detect which browser is available for cookie extraction.
/// Returns None if no supported browser is found.
fn detect_browser() -> Option<&'static str> {
    // Check env override first
    if let Ok(b) = std::env::var("PHUBCLI_BROWSER") {
        let b: &'static str = Box::leak(b.into_boxed_str());
        return Some(b);
    }

    // On macOS, browsers live in /Applications – check by app bundle name.
    // yt-dlp / mpv accept the short browser name regardless of PATH.
    #[cfg(target_os = "macos")]
    {
        let macos_apps: &[(&str, &str)] = &[
            ("chrome", "/Applications/Google Chrome.app"),
            ("chromium", "/Applications/Chromium.app"),
            ("firefox", "/Applications/Firefox.app"),
            ("brave", "/Applications/Brave Browser.app"),
            ("safari", "/Applications/Safari.app"),
        ];
        for (name, path) in macos_apps {
            if std::path::Path::new(path).exists() {
                return Some(name);
            }
        }
    }

    // Linux / fallback: check PATH
    let candidates: &[&str] = &["chrome", "chromium", "chromium-browser", "firefox"];
    candidates.iter().copied().find(|b| {
        Command::new("which")
            .arg(b)
            .output()
            .map(|o| o.status.success())
            .unwrap_or(false)
    })
}

/// Build the mpv ytdl-raw-options cookie argument if a browser is available.
fn cookies_arg() -> Option<String> {
    detect_browser().map(|b| format!("--ytdl-raw-options=cookies-from-browser={b}"))
}

/// Build the yt-dlp cookies argument if a browser is available.
fn ytdlp_cookies_arg() -> Option<String> {
    detect_browser().map(|b| format!("--cookies-from-browser={b}"))
}

/// Play a video using mpv.
/// Returns Err if playback lasted less than 5 seconds (video unavailable).
pub fn play_video(viewkey: &str) -> Result<()> {
    let url = video_url(viewkey);
    let start = Instant::now();

    let mut args: Vec<String> = vec![
        "--profile=fast".into(),
        "--hwdec=auto".into(),
        "--cache=yes".into(),
        "--cache-secs=10".into(),
        "--ytdl-format=bestvideo[height<=1080]+bestaudio/best".into(),
    ];
    if let Some(cookie_arg) = cookies_arg() {
        args.push(cookie_arg);
    }
    args.push(url.clone());

    let status = Command::new("mpv")
        .args(&args)
        .status()
        .map_err(|e| PhubError::Command(format!("mpv: {e}")))?;

    let elapsed = start.elapsed().as_secs();
    if elapsed < 5 || !status.success() {
        return Err(PhubError::Command(
            "Video unavailable or failed to play (check mpv output above)".into(),
        ));
    }

    Ok(())
}

/// Download a video using yt-dlp at the specified quality.
pub fn download_video(viewkey: &str, quality: Quality) -> Result<()> {
    let url = video_url(viewkey);
    let download_dir = download_directory()?;
    std::fs::create_dir_all(&download_dir)
        .map_err(|e| PhubError::Command(format!("mkdir: {e}")))?;

    let output_template = download_dir.join("%(title)s.%(ext)s");
    let output_str = output_template.to_string_lossy().to_string();

    let mut args: Vec<String> = Vec::new();
    if let Some(cookie_arg) = ytdlp_cookies_arg() {
        args.push(cookie_arg);
    }
    args.extend([
        "-f".into(),
        quality.ytdl_format().into(),
        "-o".into(),
        output_str,
        "--no-playlist".into(),
        "--progress".into(),
        url,
    ]);

    let status = Command::new("yt-dlp")
        .args(&args)
        .status()
        .map_err(|e| PhubError::Command(format!("yt-dlp: {e}")))?;

    if !status.success() {
        return Err(PhubError::Command(
            "Download failed (check yt-dlp output above)".into(),
        ));
    }

    Ok(())
}

/// Open the video page in the system default browser.
pub fn open_in_browser(viewkey: &str) -> Result<()> {
    let url = video_url(viewkey);

    #[cfg(target_os = "macos")]
    let opener = "open";
    #[cfg(not(target_os = "macos"))]
    let opener = "xdg-open";

    Command::new(opener)
        .arg(&url)
        .spawn()
        .map_err(|e| PhubError::Command(format!("{opener}: {e}")))?;

    Ok(())
}

fn download_directory() -> Result<PathBuf> {
    let home = std::env::var("HOME").map_err(|_| PhubError::Command("$HOME not set".into()))?;
    Ok(PathBuf::from(home).join("Videos").join("phub-cli"))
}
