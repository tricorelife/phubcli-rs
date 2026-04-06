mod fzf;
mod ui;

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;

use phubcli::{download_video, open_in_browser, play_video, read_local_hash, Client, Quality};

use fzf::{fzf_select, selection_key};
use ui::*;

// ── Dependency check ─────────────────────────────────────────────────────────

fn check_deps() {
    for dep in &["fzf", "mpv", "yt-dlp"] {
        if std::process::Command::new("which")
            .arg(dep)
            .output()
            .map(|o| !o.status.success())
            .unwrap_or(true)
        {
            eprintln!("{RED}✗ Required dependency not found: {dep}{NC}");
            eprintln!("{PINK}  Please install it and try again.{NC}");
            std::process::exit(1);
        }
    }
}

// ── Video flow ───────────────────────────────────────────────────────────────

/// Show the pre-play menu and handle Watch / Download / Open in browser.
/// Returns true to go back to home, false to go back to the video list.
fn handle_video(viewkey: &str) -> bool {
    loop {
        clear();
        match pre_play_menu().as_str() {
            "1" => {
                // Watch
                loop {
                    clear();
                    show_loading_play();
                    match play_video(viewkey) {
                        Ok(_) => {}
                        Err(_) => {
                            println!("{RED}❌ Video unavailable{NC}");
                            std::thread::sleep(std::time::Duration::from_secs(1));
                            break;
                        }
                    }
                    clear();
                    match post_play_menu().as_str() {
                        "1" => continue,    // replay
                        "2" => break,       // back to results
                        "3" => return true, // back to home
                        "q" | "Q" => {
                            clear();
                            std::process::exit(0);
                        }
                        _ => continue,
                    }
                }
                return false;
            }
            "2" => {
                // Download
                loop {
                    clear();
                    let quality = match quality_menu().as_str() {
                        "1" => Quality::Best,
                        "2" => Quality::P720,
                        "3" => Quality::P480,
                        "4" => Quality::P360,
                        "b" | "B" => break,
                        _ => continue,
                    };

                    let home = std::env::var("HOME").unwrap_or_default();
                    let dl_dir = format!("{home}/Videos/phub-cli");
                    clear();
                    show_loading_download(quality.label(), &dl_dir);

                    match download_video(viewkey, quality) {
                        Ok(_) => {
                            println!("{GOLD}✅ Download complete!{NC}");
                            println!("{DEEP_PINK}📁 Saved to: {dl_dir}{NC}");
                            std::thread::sleep(std::time::Duration::from_secs(1));

                            match post_download_menu().as_str() {
                                "1" => continue,     // another quality
                                "2" => return false, // back to results
                                "3" => return true,  // back to home
                                "q" | "Q" => {
                                    clear();
                                    std::process::exit(0);
                                }
                                _ => return false,
                            }
                        }
                        Err(e) => {
                            println!("{RED}❌ Download failed: {e}{NC}");
                            std::thread::sleep(std::time::Duration::from_secs(2));
                            break;
                        }
                    }
                }
                return false;
            }
            "3" => {
                // Open in browser
                if let Err(e) = open_in_browser(viewkey) {
                    println!("{RED}❌ {e}{NC}");
                    std::thread::sleep(std::time::Duration::from_secs(2));
                }
                continue;
            }
            "b" | "B" => return false,
            _ => continue,
        }
    }
}

// ── Category browse flow ─────────────────────────────────────────────────────

async fn browse_categories(client: &Client) {
    let categories = match client.categories().await {
        Ok(c) => c,
        Err(e) => {
            eprintln!("{RED}Failed to fetch categories: {e}{NC}");
            read_choice("Press Enter to return to menu");
            return;
        }
    };

    let input = categories
        .iter()
        .map(|c| format!("{}|{}", c.id, c.name))
        .collect::<Vec<_>>()
        .join("\n");

    let selected = match fzf_select(&input, "Category") {
        Some(s) => s,
        None => return,
    };

    let cid: u32 = match selection_key(&selected).parse() {
        Ok(id) => id,
        Err(_) => return,
    };

    let mut page = 1u32;
    loop {
        let videos = match client.videos_by_category(cid, page).await {
            Ok(v) => v,
            Err(e) => {
                eprintln!("{RED}Failed to fetch videos: {e}{NC}");
                read_choice("Press Enter to return");
                return;
            }
        };

        let mut fzf_items = videos
            .iter()
            .map(|v| format!("{}|{}", v.viewkey, v.title))
            .collect::<Vec<_>>();
        if page > 1 {
            fzf_items.push("PREV|<<< Previous page".into());
        }
        fzf_items.push("NEXT|>>> Next page".into());
        let input = fzf_items.join("\n");

        let selected = match fzf_select(&input, &format!("Video (page {page})")) {
            Some(s) => s,
            None => break,
        };

        let key = selection_key(&selected);
        match key {
            "NEXT" => {
                page += 1;
                continue;
            }
            "PREV" => {
                page = page.saturating_sub(1).max(1);
                continue;
            }
            viewkey => {
                if handle_video(viewkey) {
                    break; // back to home
                }
            }
        }
    }
}

// ── Search flow ──────────────────────────────────────────────────────────────

async fn search_flow(client: &Client) {
    let query = read_line("Search query: ");
    if query.is_empty() {
        return;
    }

    let mut page = 1u32;
    loop {
        let videos = match client.search(&query, page).await {
            Ok(v) => v,
            Err(e) => {
                eprintln!("{RED}Search failed: {e}{NC}");
                read_choice("Press Enter to return");
                return;
            }
        };

        let mut fzf_items = videos
            .iter()
            .map(|v| format!("{}|{}", v.viewkey, v.title))
            .collect::<Vec<_>>();
        if page > 1 {
            fzf_items.push("PREV|<<< Previous page".into());
        }
        fzf_items.push("NEXT|>>> Next page".into());
        let input = fzf_items.join("\n");

        let selected = match fzf_select(&input, &format!("Search (page {page})")) {
            Some(s) => s,
            None => break,
        };

        let key = selection_key(&selected);
        match key {
            "NEXT" => {
                page += 1;
                continue;
            }
            "PREV" => {
                page = page.saturating_sub(1).max(1);
                continue;
            }
            viewkey => {
                if handle_video(viewkey) {
                    break;
                }
            }
        }
    }
}

// ── Update flow ──────────────────────────────────────────────────────────────

fn do_update() {
    println!("{HOT_PINK}📥 Downloading latest version...{NC}");

    let status = std::process::Command::new("sh")
        .arg("-c")
        .arg(
            "tmpdir=$(mktemp -d) && \
             git clone --depth 1 https://github.com/curtosis-org/phub-cli.git \"$tmpdir\" && \
             sudo \"$tmpdir/install.sh\" && \
             rm -rf \"$tmpdir\"",
        )
        .status();

    match status {
        Ok(s) if s.success() => {
            println!("{GOLD}✅ Updated successfully!{NC}");
            println!("{PINK}Restart phub-cli to use the new version.{NC}");
            read_choice("Press Enter to exit");
            std::process::exit(0);
        }
        _ => {
            println!("{RED}❌ Update failed.{NC}");
            println!("{ROSE}Check your internet connection.{NC}");
            std::thread::sleep(std::time::Duration::from_secs(2));
        }
    }
}

fn clear() {
    print!("\x1b[2J\x1b[H");
}

// ── Entry point ──────────────────────────────────────────────────────────────

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    check_deps();

    let client = Client::new();
    let update_available = Arc::new(AtomicBool::new(false));

    // Background update check
    {
        let client2 = Client::new();
        let flag = Arc::clone(&update_available);
        let local_hash = read_local_hash().unwrap_or_default();
        tokio::spawn(async move {
            if let Ok(true) = client2.check_update(&local_hash).await {
                flag.store(true, Ordering::Relaxed);
            }
        });
    }

    loop {
        clear();
        let has_update = update_available.load(Ordering::Relaxed);
        show_home(has_update);

        let choice = read_choice("Select option");
        match choice.as_str() {
            "1" => browse_categories(&client).await,
            "2" => search_flow(&client).await,
            "u" | "U" => {
                clear();
                do_update();
            }
            "q" | "Q" => {
                clear();
                std::process::exit(0);
            }
            _ => continue,
        }
    }
}
