use crate::config::{find_known_package, Config, FetchEntry, KNOWN_PACKAGES};
use crate::find_project_root;
use std::process::Command;

pub fn execute(
    dependency: &str,
    git_url: Option<&str>,
    git_tag: Option<&str>,
    is_system: bool,
    latest: bool,
) -> anyhow::Result<()> {
    let root = find_project_root()
        .ok_or_else(|| anyhow::anyhow!("No cart.toml found in current or parent directories"))?;

    let config_path = root.join("cart.toml");
    let mut config = Config::from_file(&config_path)?;

    if let Some(url) = git_url {
        let tag = resolve_tag(dependency, url, git_tag, latest)?;
        config.fetch.insert(dependency.to_string(), FetchEntry {
            url: url.to_string(),
            tag: tag.clone(),
        });
        crate::action_info("Adding", &format!("{} {} (git: {})", dependency, tag, url));
    } else if is_system {
        config.dependencies.insert(dependency.to_string(), "system".to_string());
        crate::action_info("Adding", &format!("{} (system)", dependency));
    } else if let Some(pkg) = find_known_package(dependency) {
        if pkg.system_only {
            anyhow::bail!(
                "'{dep}' cannot be auto-fetched (it is a system/driver-level library).\n  Use: cart add {dep} --system",
                dep = dependency
            );
        }
        let tag = if latest {
            get_latest_tag(&pkg.url)?
        } else {
            git_tag.unwrap_or(pkg.tag).to_string()
        };
        crate::action_info("Adding", &format!("{} {}", dependency, &tag));
        config.fetch.insert(dependency.to_string(), FetchEntry {
            url: pkg.url.to_string(),
            tag,
        });
    } else {
        let suggestions: Vec<&str> = KNOWN_PACKAGES.iter()
            .filter(|p| !p.system_only && (p.name.contains(dependency) || dependency.contains(p.name)))
            .map(|p| p.name)
            .collect();
        let mut msg = format!("Unknown package '{}'", dependency);
        if !suggestions.is_empty() {
            msg.push_str(&format!(". Did you mean: {}?", suggestions.join(", ")));
        }
        msg.push_str("\n  Use --system for system packages (e.g. opengl)");
        msg.push_str("\n  Use --git <url> for custom git repositories");
        anyhow::bail!("{}", msg);
    }

    config.write_to_file(&config_path)?;

    // Update lock file
    let cart = root.join(".cart");
    std::fs::create_dir_all(&cart)?;
    let lock = config.generate_lock();
    lock.write_to_file(&cart.join("cart.lock"))?;

    crate::action("Added", dependency);
    Ok(())
}

fn resolve_tag(_name: &str, url: &str, tag: Option<&str>, latest: bool) -> anyhow::Result<String> {
    if let Some(t) = tag {
        return Ok(t.to_string());
    }
    if latest {
        return get_latest_tag(url);
    }
    Ok("main".to_string())
}

fn get_latest_tag(url: &str) -> anyhow::Result<String> {
    let output = Command::new("git")
        .args(["ls-remote", "--tags", url])
        .output()
        .map_err(|e| anyhow::anyhow!("Failed to list tags from {}: {}", url, e))?;

    if !output.status.success() {
        let err = String::from_utf8_lossy(&output.stderr);
        anyhow::bail!("Failed to fetch tags from {}: {}", url, err.trim());
    }

    let stdout = String::from_utf8_lossy(&output.stdout);
    let mut tags: Vec<String> = stdout
        .lines()
        .filter_map(|line| {
            let mut parts = line.split_whitespace();
            let _ref = parts.nth(1)?;
            let name = _ref.strip_prefix("refs/tags/")?;
            // Skip annotated tag objects (refs/tags/v1.0.0^{})
            if name.ends_with("^{}") {
                return None;
            }
            Some(name.to_string())
        })
        .collect();

    // Sort by version (descending) — prefer semver-like tags
    tags.sort_by(|a, b| compare_versions(b, a));

    tags.first()
        .cloned()
        .ok_or_else(|| anyhow::anyhow!("No tags found in {}", url))
}

fn compare_versions(a: &str, b: &str) -> std::cmp::Ordering {
    let a_clean = a.trim_start_matches('v');
    let b_clean = b.trim_start_matches('v');

    let a_parts: Vec<&str> = a_clean.split('.').collect();
    let b_parts: Vec<&str> = b_clean.split('.').collect();

    for (ap, bp) in a_parts.iter().zip(b_parts.iter()) {
        let an: u32 = ap.parse().unwrap_or(0);
        let bn: u32 = bp.parse().unwrap_or(0);
        if an != bn {
            return an.cmp(&bn);
        }
    }
    a_parts.len().cmp(&b_parts.len())
}
