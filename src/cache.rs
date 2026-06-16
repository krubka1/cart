use colored::Colorize;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::Duration;

const VENDOR_DIR: &str = "vendor";

fn vendor_root(project_root: &Path) -> PathBuf {
    project_root.join(".cart").join(VENDOR_DIR)
}

fn vendor_path(project_root: &Path, name: &str) -> PathBuf {
    vendor_root(project_root).join(name)
}

fn is_cached(project_root: &Path, name: &str) -> bool {
    vendor_path(project_root, name).join(".git").exists()
}

fn cached_commit(project_root: &Path, name: &str) -> Option<String> {
    let repo = vendor_path(project_root, name);
    let output = Command::new("git")
        .args(["-C", &repo.to_string_lossy(), "rev-parse", "HEAD"])
        .output()
        .ok()?;
    if output.status.success() {
        Some(String::from_utf8_lossy(&output.stdout).trim().to_string())
    } else {
        None
    }
}

pub fn ensure_fetched(project_root: &Path, name: &str, url: &str, tag: &str) -> anyhow::Result<(PathBuf, String)> {
    let dest = vendor_path(project_root, name);

    if is_cached(project_root, name) && let Some(commit) = cached_commit(project_root, name) {
        return Ok((dest, commit));
    }

    if dest.exists() {
        std::fs::remove_dir_all(&dest)?;
    }
    std::fs::create_dir_all(vendor_root(project_root))?;

    let dest_clone = dest.clone();
    let url_owned = url.to_owned();
    let tag_owned = tag.to_owned();
    let handle = std::thread::spawn(move || {
        let result = Command::new("git")
            .args(["clone", "--depth", "1", "--quiet", &url_owned, &dest_clone.to_string_lossy()])
            .output();
        if let Ok(output) = &result && output.status.success() {
            let _ = Command::new("git")
                .args(["-C", &dest_clone.to_string_lossy(), "fetch", "--depth", "1", "origin", "tag", &tag_owned])
                .output();
            let _ = Command::new("git")
                .args(["-C", &dest_clone.to_string_lossy(), "checkout", "--quiet", &format!("tags/{}", tag_owned)])
                .output();
        }
        result
    });

    let spinner: Vec<char> = "⠋⠙⠹⠸⠼⠴⠦⠧⠇⠏".chars().collect();
    let n = spinner.len();
    let mut i = 0;
    while !handle.is_finished() {
        let c = spinner[i % n];
        eprint!("{} Fetching {} v{}  \r", c, name.cyan(), tag);
        std::io::stderr().flush().ok();
        std::thread::sleep(Duration::from_millis(80));
        i += 1;
    }

    let status = handle.join().unwrap()?;

    if !status.status.success() {
        let err = String::from_utf8_lossy(&status.stderr);
        eprintln!("{} Failed to fetch {}: {}",
            "✗".red().bold(), name.cyan(), err.trim());
        anyhow::bail!("Failed to fetch {}: {}", name, err.trim());
    }

    eprintln!("  {} Fetched {} v{}        ",
        "✓".green().bold(), name.cyan(), tag);

    let commit = cached_commit(project_root, name)
        .ok_or_else(|| anyhow::anyhow!("Failed to resolve commit SHA for {}", name))?;

    Ok((dest, commit))
}
