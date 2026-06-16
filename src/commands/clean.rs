use crate::find_project_root;

pub fn execute() -> anyhow::Result<()> {
    let root = find_project_root()
        .ok_or_else(|| anyhow::anyhow!("No cart.toml found in current or parent directories"))?;

    let build_dir = root.join("build");

    if !build_dir.exists() {
        crate::action_info("Nothing", "to clean.");
        return Ok(());
    }

    crate::action_info("Removing", "build directory...");
    std::fs::remove_dir_all(&build_dir)?;
    crate::action("Cleaned", "build artifacts");
    Ok(())
}
