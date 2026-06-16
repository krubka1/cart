use colored::Colorize;
use std::io::Write;
use std::path::PathBuf;
use std::process::Command;
use std::time::Duration;

const CACHE_DIR: &str = ".cart/cache";

fn cache_root() -> PathBuf {
    let home = dirs::home_dir().expect("Could not find home directory");
    home.join(CACHE_DIR)
}

fn cached_path(name: &str) -> PathBuf {
    cache_root().join(name)
}

fn cached_tag_path(name: &str) -> PathBuf {
    cached_path(name).join(".cart_tag")
}

fn is_cached(name: &str, tag: &str) -> bool {
    let dest = cached_path(name);
    if !dest.join(".git").exists() {
        return false;
    }
    let tag_path = cached_tag_path(name);
    if !tag_path.exists() {
        return false;
    }
    match std::fs::read_to_string(&tag_path) {
        Ok(stored) => stored.trim() == tag,
        Err(_) => false,
    }
}

pub fn ensure_fetched(name: &str, url: &str, tag: &str) -> anyhow::Result<PathBuf> {
    let dest = cached_path(name);

    if is_cached(name, tag) {
        return Ok(dest);
    }

    if dest.exists() {
        std::fs::remove_dir_all(&dest)?;
    }
    std::fs::create_dir_all(cache_root())?;

    // Spawn git clone in background thread to animate spinner
    let dest_clone = dest.clone();
    let url_owned = url.to_owned();
    let tag_owned = tag.to_owned();
    let handle = std::thread::spawn(move || {
        // Clone default branch shallow, then fetch the specific tag.
        // Using --branch with annotated tags in shallow clones is unreliable,
        // so we do a two-step: clone + explicit tag fetch.
        let result = Command::new("git")
            .args(["clone", "--depth", "1", "--quiet", &url_owned, &dest_clone.to_string_lossy()])
            .output();
        if let Ok(output) = &result {
            if output.status.success() {
                let _ = Command::new("git")
                    .args(["-C", &dest_clone.to_string_lossy(), "fetch", "--depth", "1", "origin", "tag", &tag_owned])
                    .output();
                let _ = Command::new("git")
                    .args(["-C", &dest_clone.to_string_lossy(), "checkout", "--quiet", &format!("tags/{}", tag_owned)])
                    .output();
            }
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

    std::fs::write(cached_tag_path(name), tag)?;

    Ok(dest)
}
