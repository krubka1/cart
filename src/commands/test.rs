use crate::{build::BuildSystem, config::Config, find_project_root};

pub fn execute() -> anyhow::Result<()> {
    let root = find_project_root()
        .ok_or_else(|| anyhow::anyhow!("No cart.toml found in current or parent directories"))?;

    let config = Config::from_file(&root.join("cart.toml"))?;
    let build_dir = root.join("build").join("debug");

    if !root.join("tests").exists() {
        anyhow::bail!("No tests/ directory found. Create one with test source files.");
    }

    std::fs::create_dir_all(&build_dir)?;

    let cache_dirs = BuildSystem::fetch_deps(&config)?;

    crate::action_info("Generating", "CMakeLists.txt...");
    let cmake_content = BuildSystem::generate_cmake_lists(&config, &root, &cache_dirs)?;
    std::fs::write(root.join("CMakeLists.txt"), cmake_content)?;

    crate::action_info("Configuring", "CMake + Ninja...");
    BuildSystem::configure(&root, &build_dir, false)?;

    crate::action_info("Compiling", &format!("{} v{} ({})",
        config.project.name, config.project.version, root.display()));
    BuildSystem::build(&build_dir)?;

    crate::action_info("Testing", &format!("{} v{}",
        config.project.name, config.project.version));
    let output = std::process::Command::new("ctest")
        .args(["--test-dir", &build_dir.to_string_lossy(), "--output-on-failure"])
        .output()?;

    println!("{}", String::from_utf8_lossy(&output.stdout));

    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr);
        anyhow::bail!("Tests failed:\n{}", stderr);
    }

    crate::action("Finished", "all tests passed");
    Ok(())
}
