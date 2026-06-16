use crate::{build::BuildSystem, config::Config, find_project_root};
use std::path::Path;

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

    let project_name = &config.project.name;
    let exe_path = find_executable(&build_dir, project_name);

    if let Some(exe) = exe_path {
        crate::action_info("Running", &format!("`{}`", project_name));
        let status = std::process::Command::new(&exe).status()?;
        if !status.success() {
            anyhow::bail!("Program exited with code: {:?}", status.code());
        }
    } else {
        anyhow::bail!(
            "Executable '{}' not found in build directory. Is this an executable project?",
            project_name
        );
    }

    Ok(())
}

fn find_executable(build_dir: &Path, name: &str) -> Option<std::path::PathBuf> {
    let candidates = [
        build_dir.join(name),
        build_dir.join(format!("{}.exe", name)),
        build_dir.join("Debug").join(format!("{}.exe", name)),
        build_dir.join("Release").join(format!("{}.exe", name)),
        build_dir.join(name).join(name),
    ];

    for c in &candidates {
        if c.exists() {
            return Some(c.clone());
        }
    }

    if let Ok(entries) = std::fs::read_dir(build_dir) {
        for entry in entries.flatten() {
            let path = entry.path();
            if path.is_dir() {
                if let Some(found) = find_executable(&path, name) {
                    return Some(found);
                }
            } else if let Some(fname) = path.file_stem() {
                if fname == name && path.is_file() {
                    return Some(path);
                }
            }
        }
    }

    None
}
