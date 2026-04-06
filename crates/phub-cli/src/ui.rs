// ── ANSI colour constants ────────────────────────────────────────────────────
pub const RED: &str = "\x1b[0;31m";
pub const BOLD_RED: &str = "\x1b[1;31m";
pub const PINK: &str = "\x1b[38;5;206m";
pub const HOT_PINK: &str = "\x1b[38;5;200m";
pub const DEEP_PINK: &str = "\x1b[38;5;125m";
pub const ROSE: &str = "\x1b[38;5;197m";
pub const GOLD: &str = "\x1b[38;5;220m";
pub const BOLD: &str = "\x1b[1m";
pub const UNDERLINE: &str = "\x1b[4m";
pub const BLINK: &str = "\x1b[5m";
pub const NC: &str = "\x1b[0m";

// ── Terminal width helper ────────────────────────────────────────────────────

fn term_cols() -> usize {
    // Try to read $COLUMNS or fall back to 80
    std::env::var("COLUMNS")
        .ok()
        .and_then(|s| s.parse().ok())
        .unwrap_or(80)
}

fn indent(content_width: usize) -> String {
    let cols = term_cols();
    let pad = cols.saturating_sub(content_width) / 2;
    " ".repeat(pad)
}

fn hr(n: usize) -> String {
    "─".repeat(n)
}

// ── Box drawing ──────────────────────────────────────────────────────────────

fn box_top(w: usize) -> String {
    format!("{}{}┌{}┐{}\n", indent(w + 2), BOLD_RED, hr(w), NC)
}

fn box_bottom(w: usize) -> String {
    format!("{}{}└{}┘{}\n", indent(w + 2), BOLD_RED, hr(w), NC)
}

fn box_title(w: usize, title: &str) -> String {
    let padl = (w.saturating_sub(title.len())) / 2;
    let padr = w.saturating_sub(padl + title.len());
    format!(
        "{}{}│{}{}{}{}{}{}{}{}{}{}{}\n",
        indent(w + 2),
        BOLD_RED,
        NC,
        " ".repeat(padl),
        HOT_PINK,
        BOLD,
        title,
        NC,
        " ".repeat(padr),
        BOLD_RED,
        "│",
        NC,
        ""
    )
}

fn menu_line(w: usize, key: &str, label: &str) -> String {
    let plain_len = 1 + key.len() + 1 + label.len(); // space + key + space + label
    let pad = w.saturating_sub(plain_len);
    format!(
        "{}{}│{} {}{}{} {}{}{}{}{}{}{}\n",
        indent(w + 2),
        BOLD_RED,
        NC,
        HOT_PINK,
        key,
        NC,
        PINK,
        label,
        NC,
        " ".repeat(pad),
        BOLD_RED,
        "│",
        NC
    )
}

// ── Home screen ──────────────────────────────────────────────────────────────

pub fn show_home(update_available: bool) {
    let blink = std::env::var("PHUBCLI_BLINK").as_deref() == Ok("1");
    let title_fx = if blink { BLINK } else { "" };

    let logo_indent = indent(62);
    let text_indent = indent(34);

    print!("{logo_indent}{BOLD_RED}   ██████╗ ██╗  ██╗██╗   ██╗██████╗        ██████╗ ██╗     ██╗{NC}\n");
    print!("{logo_indent}{HOT_PINK}   ██╔══██╗██║  ██║██║   ██║██╔══██╗      ██╔════╝ ██║     ██║{NC}\n");
    print!("{logo_indent}{DEEP_PINK}   ██████╔╝███████║██║   ██║██████╔╝      ██║      ██║     ██║{NC}\n");
    print!(
        "{logo_indent}{PINK}   ██╔═══╝ ██╔══██║██║   ██║██╔══██╗      ██║      ██║     ██║{NC}\n"
    );
    print!(
        "{logo_indent}{ROSE}   ██║     ██║  ██║╚██████╔╝██████╔╝      ╚██████╔╝███████╗██║{NC}\n"
    );
    print!("{logo_indent}   ╚═╝     ╚═╝  ╚═╝ ╚═════╝ ╚═════╝        ╚═════╝ ╚══════╝╚═╝{NC}\n");
    println!();
    println!("{text_indent}{HOT_PINK}          {BOLD}{title_fx}phub-cli{NC}");
    println!("{text_indent}{DEEP_PINK}    {UNDERLINE}terminal video browser{NC}");
    println!("{text_indent}{PINK}  lust-driven streaming experience{NC}");
    println!();
    println!("{text_indent}{GOLD}                v0.4.0{NC}");
    println!();

    if update_available {
        println!("{text_indent}{BOLD}{GOLD}      🔔 Update available!{NC}");
        println!();
    }

    let w = 46;
    print!("{}", box_top(w));
    print!("{}", menu_line(w, "[1]", "Browse categories"));
    print!("{}", menu_line(w, "[2]", "Search videos"));
    print!("{}", menu_line(w, "[u]", "Update phub-cli"));
    print!("{}", menu_line(w, "[q]", "Quit"));
    print!("{}", box_bottom(w));
    println!();
    println!("{text_indent}{DEEP_PINK}Tip:{NC} {PINK}Use arrow keys + Enter. Esc cancels fzf.{NC}");
}

// ── Sub-menus ────────────────────────────────────────────────────────────────

pub fn pre_play_menu() -> String {
    let w = 38;
    print!("\n");
    print!("{}", box_top(w));
    print!("{}", box_title(w, "Choose an action"));
    print!("{}", menu_line(w, "[1]", "Watch"));
    print!("{}", menu_line(w, "[2]", "Download"));
    print!("{}", menu_line(w, "[3]", "Open in browser"));
    print!("{}", menu_line(w, "[b]", "Back"));
    print!("{}", box_bottom(w));
    print!("\n");
    read_choice("Select option")
}

pub fn quality_menu() -> String {
    let w = 38;
    print!("\n");
    print!("{}", box_top(w));
    print!("{}", box_title(w, "Select quality"));
    print!("{}", menu_line(w, "[1]", "Best (1080p+)"));
    print!("{}", menu_line(w, "[2]", "720p"));
    print!("{}", menu_line(w, "[3]", "480p"));
    print!("{}", menu_line(w, "[4]", "360p"));
    print!("{}", menu_line(w, "[b]", "Back"));
    print!("{}", box_bottom(w));
    print!("\n");
    read_choice("Select quality")
}

pub fn post_play_menu() -> String {
    let w = 38;
    print!("\n");
    print!("{}", box_top(w));
    print!("{}", box_title(w, "What next?"));
    print!("{}", menu_line(w, "[1]", "Replay"));
    print!("{}", menu_line(w, "[2]", "Back to results"));
    print!("{}", menu_line(w, "[3]", "Back to home"));
    print!("{}", menu_line(w, "[q]", "Quit"));
    print!("{}", box_bottom(w));
    print!("\n");
    read_choice("Select option")
}

pub fn post_download_menu() -> String {
    let w = 38;
    print!("\n");
    print!("{}", box_top(w));
    print!("{}", box_title(w, "Download complete"));
    print!("{}", menu_line(w, "[1]", "Another quality"));
    print!("{}", menu_line(w, "[2]", "Back to results"));
    print!("{}", menu_line(w, "[3]", "Back to home"));
    print!("{}", menu_line(w, "[q]", "Quit"));
    print!("{}", box_bottom(w));
    print!("\n");
    read_choice("Select option")
}

// ── Loading messages ─────────────────────────────────────────────────────────

pub fn show_loading_play() {
    use std::time::Duration;
    let messages = [
        "🔥 Preparing your video...",
        "💋 Unwrapping forbidden packets...",
        "💭 Please wait, lust takes time...",
        "😈 Negotiating with the content gods...",
        "📡 Tapping into the pleasure servers...",
        "🧠 Calibrating dopamine receptors...",
        "🍑 Warming up the pixels...",
        "🔓 Bypassing moral firewalls...",
        "💦 Hydrating the stream pipeline...",
        "📦 Extracting premium sensations...",
        "🕯 Lighting candles in the data center...",
        "🎥 Aligning sinful frames...",
    ];

    let pick = |seed: usize| messages[seed % messages.len()];
    println!("\n  {HOT_PINK}{}{NC}", pick(rand_seed()));
    std::thread::sleep(Duration::from_millis(300));
    println!("  {PINK}{}{NC}", pick(rand_seed() + 3));
    std::thread::sleep(Duration::from_millis(300));
    println!("  {ROSE}{}{NC}", pick(rand_seed() + 7));
    println!();
    println!("  {GOLD}▶ Launching player...{NC}");
    std::thread::sleep(Duration::from_millis(600));
}

pub fn show_loading_download(quality_label: &str, download_dir: &str) {
    use std::time::Duration;
    let messages = [
        "📥 Initiating download sequence...",
        "💾 Preparing storage containers...",
        "🔒 Securing the goods...",
        "📦 Packaging premium content...",
        "🚀 Launching download protocol...",
        "💿 Writing to disk with passion...",
    ];
    let pick = |seed: usize| messages[seed % messages.len()];
    println!("\n  {HOT_PINK}{}{NC}", pick(rand_seed()));
    std::thread::sleep(Duration::from_millis(300));
    println!("  {PINK}{}{NC}", pick(rand_seed() + 2));
    println!();
    println!("  {GOLD}📺 Quality: {quality_label}{NC}");
    println!("  {DEEP_PINK}📁 Destination: {download_dir}{NC}");
    println!();
}

// ── Helpers ──────────────────────────────────────────────────────────────────

fn rand_seed() -> usize {
    use std::time::{SystemTime, UNIX_EPOCH};
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.subsec_nanos() as usize)
        .unwrap_or(0)
}

pub fn read_choice(prompt: &str) -> String {
    use std::io::{self, BufRead, Write};
    print!("{HOT_PINK}{prompt} ❯ {NC}");
    io::stdout().flush().ok();
    let stdin = io::stdin();
    stdin
        .lock()
        .lines()
        .next()
        .and_then(|l| l.ok())
        .unwrap_or_default()
        .trim()
        .to_string()
}

pub fn read_line(prompt: &str) -> String {
    use std::io::{self, BufRead, Write};
    print!("{HOT_PINK}{prompt}{NC}");
    io::stdout().flush().ok();
    let stdin = io::stdin();
    stdin
        .lock()
        .lines()
        .next()
        .and_then(|l| l.ok())
        .unwrap_or_default()
        .trim()
        .to_string()
}
