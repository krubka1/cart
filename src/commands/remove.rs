use crate::config::Config;
use crate::find_project_root;

pub fn execute(dependency: &str) -> anyhow::Result<()> {
    let root = find_project_root()
        .ok_or_else(|| anyhow::anyhow!("No cart.toml found in current or parent directories"))?;

    let config_path = root.join("cart.toml");
    let mut config = Config::from_file(&config_path)?;

    let in_deps = config.dependencies.remove(dependency).is_some();
    let in_fetch = config.fetch.remove(dependency).is_some();

    if !in_deps && !in_fetch {
        anyhow::bail!("Dependency '{}' not found in cart.toml", dependency);
    }

    config.write_to_file(&config_path)?;

    // Update lock file
    let cart = root.join(".cart");
    if cart.exists() {
        let mut lock = crate::config::LockFile::from_file(&cart.join("cart.lock")).ok();
        if let Some(ref mut lock) = lock {
            lock.dependencies.remove(dependency);
            let _ = lock.write_to_file(&cart.join("cart.lock"));
        }
    }

    crate::action("Removed", dependency);
    Ok(())
}
