use crate::{build::BuildSystem, config::Config, find_project_root};

pub fn execute(release: bool) -> anyhow::Result<()> {
    let root = find_project_root()
        .ok_or_else(|| anyhow::anyhow!("No cart.toml found in current or parent directories"))?;

    let config = Config::from_file(&root.join("cart.toml"))?;

    let build_dir = if release {
        root.join("build").join("release")
    } else {
        root.join("build").join("debug")
    };

    std::fs::create_dir_all(&build_dir)?;

    let cache_dirs = BuildSystem::fetch_deps(&config)?;

    crate::action_info("Generating", "CMakeLists.txt...");
    let cmake_content = BuildSystem::generate_cmake_lists(&config, &root, &cache_dirs)?;
    std::fs::write(root.join("CMakeLists.txt"), cmake_content)?;

    crate::action_info("Configuring", "CMake + Ninja...");
    BuildSystem::configure(&root, &build_dir, release)?;

    crate::action_info("Compiling", &format!("{} v{} ({})",
        config.project.name, config.project.version, root.display()));
    BuildSystem::build(&build_dir)?;

    // Update lock file
    let lock = config.generate_lock();
    lock.write_to_file(&root.join("cart.lock"))?;

    crate::action("Finished", &format!("`{}` profile [optimized]",
        if release { "release" } else { "dev" }));
    Ok(())
}
