use crate::{build::BuildSystem, config::Config, find_project_root};
use std::path::{Path, PathBuf};

fn cart_dir(root: &Path) -> PathBuf {
    root.join(".cart")
}

pub fn execute() -> anyhow::Result<()> {
    let root = find_project_root()
        .ok_or_else(|| anyhow::anyhow!("No cart.toml found in current or parent directories"))?;

    let config = Config::from_file(&root.join("cart.toml"))?;
    let cart = cart_dir(&root);
    let build_dir = cart.join("build").join("debug");
    let gen_dir = cart.join("generated");

    if !root.join("tests").exists() {
        anyhow::bail!("No tests/ directory found. Create one with test source files.");
    }

    std::fs::create_dir_all(&build_dir)?;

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
    BuildSystem::configure(&gen_dir, &build_dir, false)?;

    // Symlink compile_commands.json to project root for LSP
    crate::symlink_compile_commands(&build_dir, &root);

    crate::action_info("Compiling", &format!("{} v{} ({})",
        config.project.name, config.project.version, root.display()));
    BuildSystem::build(&build_dir)?;

    let mut lock = config.generate_lock();
    for (name, commit) in &commits {
        if let Some(entry) = lock.dependencies.get_mut(name) {
            entry.commit = Some(commit.clone());
        }
    }
    lock.write_to_file(&lock_path)?;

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
