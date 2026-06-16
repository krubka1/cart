use crate::find_project_root;

pub fn execute() -> anyhow::Result<()> {
    let root = find_project_root()
        .ok_or_else(|| anyhow::anyhow!("No cart.toml found in current or parent directories"))?;

    let cart_dir = root.join(".cart");

    // Remove compile_commands.json symlink
    let _ = std::fs::remove_file(root.join("compile_commands.json"));

    if !cart_dir.exists() {
        crate::action_info("Nothing", "to clean.");
        return Ok(());
    }

    crate::action_info("Removing", ".cart directory...");
    std::fs::remove_dir_all(&cart_dir)?;
    crate::action("Cleaned", "build artifacts");
    Ok(())
}
