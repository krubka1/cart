use crate::config::{find_known_package, Config, FetchEntry, KNOWN_PACKAGES};
use crate::find_project_root;

pub fn execute(
    dependency: &str,
    git_url: Option<&str>,
    git_tag: Option<&str>,
    is_system: bool,
) -> anyhow::Result<()> {
    let root = find_project_root()
        .ok_or_else(|| anyhow::anyhow!("No cart.toml found in current or parent directories"))?;

    let config_path = root.join("cart.toml");
    let mut config = Config::from_file(&config_path)?;

    if let Some(url) = git_url {
        let tag = git_tag.unwrap_or("main").to_string();
        config.fetch.insert(dependency.to_string(), FetchEntry {
            url: url.to_string(),
            tag,
        });
        crate::action_info("Adding", &format!("{} {} (git: {})", dependency, git_tag.unwrap_or("main"), url));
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
        let tag = git_tag.unwrap_or(pkg.tag).to_string();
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
