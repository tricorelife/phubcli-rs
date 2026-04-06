use std::io::Write;
use std::process::{Command, Stdio};

/// Run fzf with the given items (one per line, format `key|display`) and
/// return the selected line, or `None` if the user pressed Esc / cancelled.
pub fn fzf_select(items: &str, prompt: &str) -> Option<String> {
    let theme_enabled = std::env::var("PHUBCLI_FZF_THEME").as_deref() != Ok("0");

    let mut args: Vec<String> = vec![
        "--prompt".into(),
        format!("{prompt} ❯ "),
        "--height=100%".into(),
        "--border".into(),
        "--layout=reverse".into(),
        "--cycle".into(),
        "--delimiter=|".into(),
        "--with-nth=2".into(),
    ];

    if theme_enabled {
        args.extend([
            "--pointer=❯".into(),
            "--marker=❤".into(),
            "--color=fg:#c0c0c0,bg:-1,hl:#ff005f,fg+:#ffffff,bg+:-1,hl+:#ff5fd7,info:#ffaf00,prompt:#ff5fd7,pointer:#ff005f,marker:#ff5fd7,spinner:#ffaf00,header:#ff5fd7,border:#ff005f".into(),
        ]);
    }

    let mut child = Command::new("fzf")
        .args(&args)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .ok()?;

    if let Some(stdin) = child.stdin.take() {
        let mut stdin = stdin;
        stdin.write_all(items.as_bytes()).ok();
    }

    let output = child.wait_with_output().ok()?;
    if !output.status.success() {
        return None;
    }

    let selected = String::from_utf8_lossy(&output.stdout).trim().to_string();
    if selected.is_empty() {
        None
    } else {
        Some(selected)
    }
}

/// Extract the key (first field before `|`) from an fzf selection line.
pub fn selection_key(line: &str) -> &str {
    line.splitn(2, '|').next().unwrap_or("").trim()
}

/// Build an fzf input string from an iterator of `(key, display)` pairs.
#[allow(dead_code)]
pub fn build_fzf_input<'a>(items: impl Iterator<Item = (&'a str, &'a str)>) -> String {
    items
        .map(|(k, d)| format!("{k}|{d}"))
        .collect::<Vec<_>>()
        .join("\n")
}
