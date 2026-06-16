use crate::find_project_root;

pub fn execute(_release: bool) -> anyhow::Result<()> {
    let root = find_project_root()
        .ok_or_else(|| anyhow::anyhow!("No cart.toml found in current or parent directories"))?;

    let cc_path = root.join("compile_commands.json");

    if cc_path.exists() {
        println!("{}", cc_path.display());
    } else {
        anyhow::bail!(
            "No compile_commands.json found. Run `cart build` first."
        );
    }

    Ok(())
}
