use crate::cache;
use crate::config::{find_known_package, find_system_lib, Config};
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::process::Command;

pub struct BuildSystem;

impl BuildSystem {
    pub fn generate_cmake_lists(
        config: &Config,
        cache_dirs: &HashMap<String, PathBuf>,
    ) -> anyhow::Result<String> {
        let project_name = &config.project.name;
        let is_lib = config.project.r#type == "library";
        let has_deps = !config.dependencies.is_empty();
        let has_fetch = !config.fetch.is_empty();

        let mut cm = String::new();
        cm.push_str("cmake_minimum_required(VERSION 3.18)\n");
        cm.push_str("get_filename_component(PROJECT_ROOT \"${CMAKE_CURRENT_LIST_DIR}/../..\" ABSOLUTE)\n");
        cm.push_str(&format!("project({} LANGUAGES C CXX)\n\n", project_name));

        // === FetchContent for git/fetch dependencies ===
        if has_fetch {
            cm.push_str("include(FetchContent)\n");
            // Silence deprecation warnings for older FetchContent usage patterns
            cm.push_str("cmake_policy(SET CMP0169 OLD)\n");

            if !cache_dirs.is_empty() {
                for (name, path) in cache_dirs {
                    cm.push_str(&format!(
                        "set(FETCHCONTENT_SOURCE_DIR_{} \"{}\")\n",
                        name.to_uppercase(),
                        path.display()
                    ));
                }
            }
            cm.push_str("\n");

            for (name, entry) in &config.fetch {
                cm.push_str(&format!(
                    "FetchContent_Declare(\n  {}\n  GIT_REPOSITORY {}\n  GIT_TAG {}",
                    name, entry.url, entry.tag
                ));
                if let Some(pkg) = find_known_package(name) {
                    if !pkg.cmake_subdir.is_empty() {
                        cm.push_str(&format!("\n  SOURCE_SUBDIR {}", pkg.cmake_subdir));
                    }
                }
                cm.push_str("\n)\n");
            }
            cm.push_str("\n");
            for (name, _) in &config.fetch {
                // Skip MakeAvailable for packages that are compiled via extra_sources
                // (e.g. imgui, imguizmo) — we just need their source dir available.
                let has_extra = find_known_package(name)
                    .map(|p| !p.extra_sources.is_empty())
                    .unwrap_or(false);
                if has_extra {
                    cm.push_str(&format!(
                        "FetchContent_GetProperties({})\n", name
                    ));
                    cm.push_str(&format!(
                        "if(NOT {}_POPULATED)\n  FetchContent_Populate({})\nendif()\n",
                        name, name
                    ));
                } else {
                    cm.push_str(&format!(
                        "FetchContent_MakeAvailable({})\n", name
                    ));
                }
            }
        }

        // === Source files ===
        cm.push_str("file(GLOB_RECURSE SOURCES\n");
        cm.push_str("    ${PROJECT_ROOT}/src/*.cpp ${PROJECT_ROOT}/src/*.cxx ${PROJECT_ROOT}/src/*.cc ${PROJECT_ROOT}/src/*.c\n");
        for dir in &config.source.extra_dirs {
            cm.push_str(&format!("    ${{PROJECT_ROOT}}/{}/*.cpp ${{PROJECT_ROOT}}/{}/*.cxx ${{PROJECT_ROOT}}/{}/*.cc ${{PROJECT_ROOT}}/{}/*.c\n",
                dir, dir, dir, dir));
        }
        cm.push_str(")\n");
        for file in &config.source.extra_files {
            cm.push_str(&format!("list(APPEND SOURCES ${{PROJECT_ROOT}}/{})\n", file));
        }
        cm.push_str("file(GLOB_RECURSE HEADERS\n");
        cm.push_str("    ${PROJECT_ROOT}/src/*.hpp ${PROJECT_ROOT}/src/*.h ${PROJECT_ROOT}/src/*.hxx\n    ${PROJECT_ROOT}/include/*.hpp ${PROJECT_ROOT}/include/*.h\n");
        for dir in &config.source.extra_dirs {
            cm.push_str(&format!("    ${{PROJECT_ROOT}}/{}/*.hpp ${{PROJECT_ROOT}}/{}/*.h ${{PROJECT_ROOT}}/{}/*.hxx\n", dir, dir, dir));
        }
        cm.push_str(")\n\n");

        // === Target ===
        let target_type = if is_lib { "add_library" } else { "add_executable" };
        cm.push_str(&format!(
            "{}(${{PROJECT_NAME}} ${{SOURCES}} ${{HEADERS}})\n\n",
            target_type
        ));

        // === System dependencies (pkg-config / find_package) ===
        if has_deps {
            cm.push_str("# --- System dependencies ---\n");
            let needs_pkgconfig = config.dependencies.values().any(|v| v == "system");
            if needs_pkgconfig {
                cm.push_str("find_package(PkgConfig QUIET)\n");
            }

            for (dep_name, _) in &config.dependencies {
                if let Some(known) = find_system_lib(dep_name) {
                    let (_, pkg_name, cmake_target, cmake_pkgs) = known;
                    if !pkg_name.is_empty() {
                        cm.push_str(&format!(
                            "if(PkgConfig_FOUND)\n  pkg_check_modules({}_pc REQUIRED IMPORTED_TARGET {})\n  target_link_libraries(${{PROJECT_NAME}} PRIVATE PkgConfig::{}_pc)\nelse()\n",
                            dep_name, pkg_name, dep_name
                        ));
                    }
                    for cmake_pkg in cmake_pkgs.iter() {
                        cm.push_str(&format!(
                            "  find_package({} REQUIRED)\n", cmake_pkg
                        ));
                    }
                    cm.push_str(&format!(
                        "  target_link_libraries(${{PROJECT_NAME}} PRIVATE {})\n",
                        cmake_target
                    ));
                    if !pkg_name.is_empty() {
                        cm.push_str("endif()\n");
                    }
                } else {
                    let cmake_name = capitalize(dep_name);
                    cm.push_str(&format!("find_package({} QUIET)\n", cmake_name));
                    cm.push_str(&format!("if({}_FOUND)\n", cmake_name));
                    cm.push_str(&format!(
                        "  target_link_libraries(${{PROJECT_NAME}} PRIVATE {}::{})\n",
                        cmake_name, cmake_name
                    ));
                    cm.push_str("endif()\n");
                }
            }
        }

        // === Fetch dependency linking ===
        if has_fetch {
            cm.push_str("\n# --- Fetched dependencies ---\n");
            for (name, _) in &config.fetch {
                let target = find_known_package(name)
                    .map(|p| p.subdir_target)
                    .unwrap_or(name);
                if target.is_empty() { continue; }
                cm.push_str(&format!(
                    "target_link_libraries(${{PROJECT_NAME}} PRIVATE {})\n",
                    target
                ));
            }
        }

        // === Extra sources from fetched packages (e.g., imgui backends) ===
        {
            let mut has_extra = false;
            for (name, _) in &config.fetch {
                if let Some(pkg) = find_known_package(name) {
                    for src in pkg.extra_sources {
                        if src.requires.is_empty() || src.requires.iter().all(|r| config.has_dep(r)) {
                            if !has_extra {
                                cm.push_str("\n# --- Extra sources from fetched packages ---\n");
                                has_extra = true;
                            }
                            let source_dir_var = format!("{}_SOURCE_DIR", name);
                            cm.push_str(&format!(
                                "target_sources(${{PROJECT_NAME}} PRIVATE ${{{}}}/{})\n",
                                source_dir_var, src.path
                            ));
                        }
                    }
                }
            }
        }

        // === Include directories ===
        cm.push_str("\ntarget_include_directories(${PROJECT_NAME} PRIVATE\n");
        cm.push_str("    ${PROJECT_ROOT}\n");
        for dir in &config.include.dirs {
            cm.push_str(&format!("    ${{PROJECT_ROOT}}/{}\n", dir));
        }
        for (name, _) in &config.fetch {
            cm.push_str(&format!("    ${{{}}}\n", format!("{}_SOURCE_DIR", name)));
        }
        cm.push_str(")\n");

        // === Force-include headers ===
        for header in &config.compile.force_include {
            cm.push_str(&format!(
                "target_compile_options(${{PROJECT_NAME}} PRIVATE -include ${{PROJECT_ROOT}}/{})\n",
                header
            ));
        }

        // === Compile definitions ===
        if !config.defines.is_empty() {
            cm.push_str("\ntarget_compile_definitions(${PROJECT_NAME} PRIVATE\n");
            for (key, val) in &config.defines {
                if val.is_empty() {
                    cm.push_str(&format!("    {}\n", key));
                } else {
                    cm.push_str(&format!("    {}={}\n", key, val));
                }
            }
            cm.push_str(")\n");
        }

        // === Platform-specific link libraries ===
        if !config.links.is_empty() {
            cm.push_str("\n# --- Platform-specific link libraries ---\n");
            for (platform, libs) in &config.links {
                if libs.is_empty() { continue; }
                let cond = match platform.as_str() {
                    "linux" => "CMAKE_SYSTEM_NAME STREQUAL \"Linux\"",
                    "windows" => "CMAKE_SYSTEM_NAME STREQUAL \"Windows\"",
                    "macos" => "CMAKE_SYSTEM_NAME STREQUAL \"Darwin\"",
                    "apple" => "APPLE",
                    _ => continue,
                };
                cm.push_str(&format!("if({})\n", cond));
                for lib in libs {
                    cm.push_str(&format!("    target_link_libraries(${{PROJECT_NAME}} PRIVATE {})\n", lib));
                }
                cm.push_str("endif()\n");
            }
        }

        // === Warnings ===
        let warning_level = config.build.warnings.as_str();
        if warning_level != "none" {
            cm.push_str("\nif(CMAKE_CXX_COMPILER_ID MATCHES \"GNU|Clang|AppleClang\")\n");
            cm.push_str("target_compile_options(${PROJECT_NAME} PRIVATE\n");
            for flag in config.warning_flags() {
                cm.push_str(&format!("    $<$<COMPILE_LANGUAGE:CXX>:{}>\n", flag));
            }
            cm.push_str(")\n");
            cm.push_str("elseif(MSVC)\n");
            cm.push_str("target_compile_options(${PROJECT_NAME} PRIVATE\n");
            let msvc = match warning_level {
                "all" => "/W4",
                "extra" => "/W3",
                _ => "/W3",
            };
            cm.push_str(&format!("    $<$<COMPILE_LANGUAGE:CXX>:{}>\n", msvc));
            cm.push_str(")\n");
            cm.push_str("endif()\n");
        }

        // === C++ Standard ===
        let std_num = config.project.edition.trim_start_matches("c++");
        cm.push_str(&format!(
            "\nset_target_properties(${{PROJECT_NAME}} PROPERTIES\n\
             CXX_STANDARD {}\n\
             CXX_STANDARD_REQUIRED ON\n\
             CXX_EXTENSIONS OFF\n\
             )\n", std_num
        ));

        // === Tests ===
        cm.push_str("\nif(EXISTS ${PROJECT_ROOT}/tests)\n");
        cm.push_str("    add_subdirectory(tests)\n");
        cm.push_str("endif()\n");

        Ok(cm)
    }

    pub fn configure(project_root: &Path, build_dir: &Path, release: bool) -> anyhow::Result<()> {
        let mut cmd = Command::new("cmake");
        cmd.arg("-S")
            .arg(project_root)
            .arg("-B")
            .arg(build_dir);

        // Use Ninja if available (fast), fall back to CMake's default generator
        if has_ninja() {
            cmd.arg("-GNinja");
        }

        cmd.arg("-DCMAKE_EXPORT_COMPILE_COMMANDS=ON");

        if release {
            cmd.arg("-DCMAKE_BUILD_TYPE=Release");
        } else {
            cmd.arg("-DCMAKE_BUILD_TYPE=Debug");
        }

        if let Some(vcpkg_path) = find_vcpkg() {
            cmd.arg(format!(
                "-DCMAKE_TOOLCHAIN_FILE={}",
                vcpkg_path.join("scripts/buildsystems/vcpkg.cmake").display()
            ));
        }

        let output = cmd.output()?;
        if !output.status.success() {
            let stderr = String::from_utf8_lossy(&output.stderr);
            anyhow::bail!("CMake configuration failed:\n{}", stderr);
        }
        Ok(())
    }

    pub fn build(build_dir: &Path) -> anyhow::Result<()> {
        let status = Command::new("cmake")
            .args(["--build", &build_dir.to_string_lossy()])
            .status()?;

        if !status.success() {
            anyhow::bail!("Build failed");
        }
        Ok(())
    }

    pub fn fetch_deps(config: &Config, project_root: &Path) -> anyhow::Result<(HashMap<String, PathBuf>, HashMap<String, String>)> {
        let mut cache_dirs = HashMap::new();
        let mut commits = HashMap::new();
        for (name, entry) in &config.fetch {
            let (cache_path, commit) = cache::ensure_fetched(project_root, name, &entry.url, &entry.tag)?;
            cache_dirs.insert(name.clone(), cache_path);
            commits.insert(name.clone(), commit);
        }
        Ok((cache_dirs, commits))
    }
}

fn has_ninja() -> bool {
    Command::new("ninja")
        .arg("--version")
        .output()
        .is_ok()
}

fn capitalize(s: &str) -> String {
    let mut c = s.chars();
    match c.next() {
        None => String::new(),
        Some(f) => f.to_uppercase().to_string() + c.as_str(),
    }
}

fn find_vcpkg() -> Option<std::path::PathBuf> {
    let candidates = vec![
        dirs::home_dir()?.join("vcpkg"),
        dirs::home_dir()?.join("dev/vcpkg"),
        Path::new("/opt/vcpkg").to_path_buf(),
        Path::new("/usr/local/vcpkg").to_path_buf(),
    ];
    for path in candidates {
        if path.join("scripts/buildsystems/vcpkg.cmake").exists() {
            return Some(path);
        }
    }
    if let Ok(root) = std::env::var("VCPKG_ROOT") {
        let path = Path::new(&root).to_path_buf();
        if path.join("scripts/buildsystems/vcpkg.cmake").exists() {
            return Some(path);
        }
    }
    None
}
