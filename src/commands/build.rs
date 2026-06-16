use crate::{build::BuildSystem, config::Config, find_project_root};
use std::path::{Path, PathBuf};

fn cart_dir(root: &Path) -> PathBuf {
    root.join(".cart")
}

pub fn execute(release: bool) -> anyhow::Result<()> {
    let root = find_project_root()
        .ok_or_else(|| anyhow::anyhow!("No cart.toml found in current or parent directories"))?;

    let config = Config::from_file(&root.join("cart.toml"))?;

    let cart = cart_dir(&root);
    let build_dir = if release {
        cart.join("build").join("release")
    } else {
        cart.join("build").join("debug")
    };
    let gen_dir = cart.join("generated");

    std::fs::create_dir_all(&build_dir)?;

    // Verify lock file
    let lock_path = cart.join("cart.lock");
    if let Ok(lock) = crate::config::LockFile::from_file(&lock_path) {
        for w in lock.verify(&config) {
            crate::action_warn("Lock", &w);
        }
    }

    let (cache_dirs, commits) = BuildSystem::fetch_deps(&config, &root)?;

    crate::action_info("Generating", "CMakeLists.txt...");
    let cmake_content = BuildSystem::generate_cmake_lists(&config, &cache_dirs)?;
    std::fs::create_dir_all(&gen_dir)?;
    std::fs::write(gen_dir.join("CMakeLists.txt"), cmake_content)?;

    crate::action_info("Configuring", "CMake + Ninja...");
    BuildSystem::configure(&gen_dir, &build_dir, release)?;

    // Symlink compile_commands.json to project root for LSP
    crate::symlink_compile_commands(&build_dir, &root);

    crate::action_info("Compiling", &format!("{} v{} ({})",
        config.project.name, config.project.version, root.display()));
    BuildSystem::build(&build_dir)?;

    // Update lock file with commit SHAs
    let mut lock = config.generate_lock();
    for (name, commit) in &commits {
        if let Some(entry) = lock.dependencies.get_mut(name) {
            entry.commit = Some(commit.clone());
        }
    }
    lock.write_to_file(&lock_path)?;

    crate::action("Finished", &format!("`{}` profile [optimized]",
        if release { "release" } else { "dev" }));
    Ok(())
}
