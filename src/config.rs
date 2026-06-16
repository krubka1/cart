use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::path::Path;

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct Config {
    #[serde(default)]
    pub project: ProjectConfig,
    #[serde(default)]
    pub dependencies: HashMap<String, String>,
    #[serde(default)]
    pub fetch: HashMap<String, FetchEntry>,
    #[serde(default)]
    pub build: BuildConfig,
    #[serde(default)]
    pub source: SourceConfig,
    #[serde(default)]
    pub include: IncludeConfig,
    #[serde(default)]
    pub defines: HashMap<String, String>,
    #[serde(default)]
    pub links: HashMap<String, Vec<String>>,
    #[serde(default)]
    pub compile: CompileConfig,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct CompileConfig {
    #[serde(default)]
    pub force_include: Vec<String>,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct SourceConfig {
    #[serde(default)]
    pub extra_dirs: Vec<String>,
    #[serde(default)]
    pub extra_files: Vec<String>,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct IncludeConfig {
    #[serde(default)]
    pub dirs: Vec<String>,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct ProjectConfig {
    pub name: String,
    #[serde(default = "default_version")]
    pub version: String,
    #[serde(default = "default_edition")]
    pub edition: String,
    #[serde(default = "default_type")]
    pub r#type: String,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct BuildConfig {
    #[serde(default = "default_standard")]
    pub standard: String,
    pub compiler: Option<String>,
    #[serde(default = "default_warnings")]
    pub warnings: String,
    #[serde(default = "default_optimization")]
    pub optimization: String,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct FetchEntry {
    pub url: String,
    #[serde(default = "default_tag")]
    pub tag: String,
}

fn default_tag() -> String { "main".to_string() }

impl Default for ProjectConfig {
    fn default() -> Self {
        Self {
            name: String::new(),
            version: default_version(),
            edition: default_edition(),
            r#type: default_type(),
        }
    }
}

impl Default for BuildConfig {
    fn default() -> Self {
        Self {
            standard: default_standard(),
            compiler: None,
            warnings: default_warnings(),
            optimization: default_optimization(),
        }
    }
}

impl Default for SourceConfig {
    fn default() -> Self {
        Self {
            extra_dirs: Vec::new(),
            extra_files: Vec::new(),
        }
    }
}

impl Default for IncludeConfig {
    fn default() -> Self {
        Self {
            dirs: Vec::new(),
        }
    }
}

impl Default for CompileConfig {
    fn default() -> Self {
        Self {
            force_include: Vec::new(),
        }
    }
}

impl Default for Config {
    fn default() -> Self {
        Self {
            project: ProjectConfig::default(),
            dependencies: HashMap::new(),
            fetch: HashMap::new(),
            build: BuildConfig::default(),
            source: SourceConfig::default(),
            include: IncludeConfig::default(),
            defines: HashMap::new(),
            links: HashMap::new(),
            compile: CompileConfig::default(),
        }
    }
}

fn default_version() -> String { "0.1.0".to_string() }
fn default_edition() -> String { "c++17".to_string() }
fn default_type() -> String { "executable".to_string() }
fn default_standard() -> String { "c++17".to_string() }
fn default_warnings() -> String { "all".to_string() }
fn default_optimization() -> String { "default".to_string() }

/// Additional source file from a fetched package that must be compiled
/// as part of the user's project (e.g., imgui backends).
#[derive(Debug, Clone)]
pub struct ExtraSource {
    /// Path relative to the fetched repo root
    pub path: &'static str,
    /// Dep names that must also be present to include this file.
    /// Empty means always include.
    pub requires: &'static [&'static str],
}

/// A package that can be auto-fetched from a git URL
#[derive(Debug, Clone)]
pub struct KnownPackage {
    pub name: &'static str,
    pub url: &'static str,
    pub tag: &'static str,
    /// CMake target name when used with add_subdirectory (FetchContent)
    pub subdir_target: &'static str,
    /// Subdirectory within the repo that contains CMakeLists.txt (empty = root)
    pub cmake_subdir: &'static str,
    /// True if this lib can never be auto-fetched (e.g. OpenGL — driver-level)
    pub system_only: bool,
    /// Extra source files to compile as part of the user project
    pub extra_sources: &'static [ExtraSource],
}

/// Known packages — auto-downloaded via FetchContent by default
pub static KNOWN_PACKAGES: &[KnownPackage] = &[
    KnownPackage { name: "glfw",    url: "https://github.com/glfw/glfw",              tag: "3.3.9",   subdir_target: "glfw",       cmake_subdir: "", system_only: false, extra_sources: &[] },
    // GLEW's GitHub mirror was force-pushed — tags point to restructured repo without source files.
    // Use --system flag (system package) instead.
    KnownPackage { name: "glew",    url: "https://github.com/nigels-com/glew",         tag: "glew-2.3.1",   subdir_target: "GLEW::GLEW",       cmake_subdir: "", system_only: true, extra_sources: &[] },
    KnownPackage { name: "glad",    url: "https://github.com/Dav1dde/glad",            tag: "2.0.7",   subdir_target: "glad",       cmake_subdir: "", system_only: false, extra_sources: &[] },
    KnownPackage { name: "sdl2",    url: "https://github.com/libsdl-org/SDL",          tag: "release-2.32.8",  subdir_target: "SDL2-static", cmake_subdir: "", system_only: false, extra_sources: &[] },
    KnownPackage { name: "sfml",    url: "https://github.com/SFML/SFML",               tag: "2.6.1",   subdir_target: "sfml-system", cmake_subdir: "", system_only: false, extra_sources: &[] },
    KnownPackage { name: "imgui",   url: "https://github.com/ocornut/imgui",           tag: "v1.92.8",   subdir_target: "",      cmake_subdir: "", system_only: false, extra_sources: &[
        ExtraSource { path: "imgui.cpp",  requires: &[] },
        ExtraSource { path: "imgui_draw.cpp",  requires: &[] },
        ExtraSource { path: "imgui_tables.cpp",  requires: &[] },
        ExtraSource { path: "imgui_widgets.cpp",  requires: &[] },
        ExtraSource { path: "backends/imgui_impl_sdl2.cpp",  requires: &["sdl2"] },
        ExtraSource { path: "backends/imgui_impl_glfw.cpp",  requires: &["glfw"] },
        ExtraSource { path: "backends/imgui_impl_opengl3.cpp", requires: &["opengl"] },
    ]},
    KnownPackage { name: "imguizmo", url: "https://github.com/CedricGuillemet/ImGuizmo", tag: "master",   subdir_target: "", cmake_subdir: "", system_only: false, extra_sources: &[
        ExtraSource { path: "src/ImGuizmo.cpp", requires: &["imgui"] },
        ExtraSource { path: "src/ImGradient.cpp", requires: &["imgui"] },
        ExtraSource { path: "src/ImSequencer.cpp", requires: &["imgui"] },
        ExtraSource { path: "src/ImCurveEdit.cpp", requires: &["imgui"] },
        ExtraSource { path: "src/GraphEditor.cpp", requires: &["imgui"] },
        ExtraSource { path: "src/ImVectorEditor.cpp", requires: &["imgui"] },
    ]},
    KnownPackage { name: "fmt",     url: "https://github.com/fmtlib/fmt",              tag: "10.2.1",  subdir_target: "fmt::fmt",   cmake_subdir: "", system_only: false, extra_sources: &[] },
    KnownPackage { name: "spdlog",  url: "https://github.com/gabime/spdlog",           tag: "1.14.1",  subdir_target: "spdlog::spdlog", cmake_subdir: "", system_only: false, extra_sources: &[] },
    KnownPackage { name: "catch2",  url: "https://github.com/catchorg/Catch2",         tag: "v3.5.4",  subdir_target: "Catch2::Catch2", cmake_subdir: "", system_only: false, extra_sources: &[] },
    KnownPackage { name: "doctest", url: "https://github.com/doctest/doctest",         tag: "v2.4.11", subdir_target: "doctest::doctest", cmake_subdir: "", system_only: false, extra_sources: &[] },
    KnownPackage { name: "nlohmann_json", url: "https://github.com/nlohmann/json",     tag: "v3.11.3", subdir_target: "nlohmann_json::nlohmann_json", cmake_subdir: "", system_only: false, extra_sources: &[] },
    KnownPackage { name: "assimp",  url: "https://github.com/assimp/assimp",           tag: "v5.3.1",  subdir_target: "assimp::assimp", cmake_subdir: "", system_only: false, extra_sources: &[] },
    KnownPackage { name: "zlib",    url: "https://github.com/madler/zlib",             tag: "v1.3.1",  subdir_target: "ZLIB::ZLIB", cmake_subdir: "", system_only: false, extra_sources: &[] },
    KnownPackage { name: "curl",    url: "https://github.com/curl/curl",               tag: "curl-8_9_1", subdir_target: "CURL::libcurl", cmake_subdir: "", system_only: false, extra_sources: &[] },
    KnownPackage { name: "freetype",url: "https://gitlab.freedesktop.org/freetype/freetype", tag: "VER-2-13-2", subdir_target: "freetype", cmake_subdir: "", system_only: false, extra_sources: &[] },
    KnownPackage { name: "box2d",   url: "https://github.com/erincatto/box2d",         tag: "v3.0.0",  subdir_target: "box2d",      cmake_subdir: "", system_only: false, extra_sources: &[] },
    KnownPackage { name: "bullet3", url: "https://github.com/bulletphysics/bullet3",   tag: "3.25",    subdir_target: "Bullet3Common", cmake_subdir: "", system_only: false, extra_sources: &[] },

    // --- System-only (cannot be auto-fetched) ---
    KnownPackage { name: "opengl",  url: "", tag: "", subdir_target: "OpenGL::GL",  cmake_subdir: "", system_only: true, extra_sources: &[] },
    KnownPackage { name: "glu",     url: "", tag: "", subdir_target: "OpenGL::GLU", cmake_subdir: "", system_only: true, extra_sources: &[] },
    KnownPackage { name: "glut",    url: "", tag: "", subdir_target: "GLUT::GLUT",  cmake_subdir: "", system_only: true, extra_sources: &[] },
    KnownPackage { name: "x11",     url: "", tag: "", subdir_target: "X11::X11",    cmake_subdir: "", system_only: true, extra_sources: &[] },
    KnownPackage { name: "threads", url: "", tag: "", subdir_target: "Threads::Threads", cmake_subdir: "", system_only: true, extra_sources: &[] },
];

/// System-package metadata: (name, pkg-config module, cmake find_package target, [find_package names])
pub static SYSTEM_LIBS: &[(&str, &str, &str, &[&str])] = &[
    ("opengl",  "gl",       "OpenGL::GL",   &["OpenGL"]),
    ("glu",     "glu",       "OpenGL::GLU",  &["GLU"]),
    ("glut",    "glut",      "GLUT::GLUT",   &["GLUT"]),
    ("x11",     "x11",       "X11::X11",     &["X11"]),
    ("threads", "",          "Threads::Threads", &["Threads"]),
    ("glfw",    "glfw3",     "glfw",         &["glfw3"]),
    ("glew",    "glew",      "GLEW::GLEW",   &["GLEW"]),
    ("sdl2",    "sdl2",      "SDL2::SDL2",   &["SDL2"]),
    ("zlib",    "zlib",      "ZLIB::ZLIB",   &["ZLIB"]),
    ("curl",    "libcurl",   "CURL::libcurl", &["CURL"]),
    ("freetype","freetype2", "Freetype::Freetype", &["freetype", "Freetype"]),
    ("assimp",  "assimp",    "assimp::assimp", &["assimp"]),
];

pub fn find_known_package(name: &str) -> Option<&'static KnownPackage> {
    KNOWN_PACKAGES.iter().find(|p| p.name == name)
}

pub fn find_system_lib(name: &str) -> Option<&'static (&'static str, &'static str, &'static str, &'static [&'static str])> {
    SYSTEM_LIBS.iter().find(|(n, _, _, _)| *n == name)
}

/// Lock file
#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct LockEntry {
    pub version: String,
    pub url: Option<String>,
    pub hash: Option<String>,
    /// Resolved commit SHA after fetch
    #[serde(default)]
    pub commit: Option<String>,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct LockFile {
    pub version: String,
    pub dependencies: HashMap<String, LockEntry>,
}

impl LockFile {
    pub fn from_file(path: &Path) -> anyhow::Result<Self> {
        let contents = std::fs::read_to_string(path)?;
        Ok(toml::from_str(&contents)?)
    }

    pub fn write_to_file(&self, path: &Path) -> anyhow::Result<()> {
        let contents = toml::to_string_pretty(self)?;
        std::fs::write(path, contents)?;
        Ok(())
    }

    /// Returns warnings about deps in config that aren't yet locked
    pub fn verify(&self, config: &Config) -> Vec<String> {
        let mut warnings = Vec::new();
        for name in config.fetch.keys() {
            if !self.dependencies.contains_key(name) {
                warnings.push(format!("Dependency '{}' is not yet locked", name));
            }
        }
        for name in config.dependencies.keys() {
            if !self.dependencies.contains_key(name) {
                warnings.push(format!("System dependency '{}' is not yet locked", name));
            }
        }
        warnings
    }
}

impl Config {
    pub fn from_file(path: &Path) -> anyhow::Result<Self> {
        let contents = std::fs::read_to_string(path)?;
        Ok(toml::from_str(&contents)?)
    }

    pub fn write_to_file(&self, path: &Path) -> anyhow::Result<()> {
        let contents = toml::to_string_pretty(self)?;
        std::fs::write(path, contents)?;
        Ok(())
    }

    pub fn warning_flags(&self) -> Vec<&str> {
        let arr: &[&str] = match self.build.warnings.as_str() {
            "all" => &["-Wall", "-Wextra", "-Wpedantic"],
            "extra" => &["-Wall", "-Wextra"],
            "none" => &[],
            _ => &["-Wall"],
        };
        arr.to_vec()
    }

    pub fn has_dep(&self, name: &str) -> bool {
        self.dependencies.contains_key(name) || self.fetch.contains_key(name)
    }

    pub fn generate_lock(&self) -> LockFile {
        let mut deps = HashMap::new();
        for (name, version) in &self.dependencies {
        deps.insert(name.clone(), LockEntry {
            version: version.clone(),
            url: None,
            hash: None,
            commit: None,
        });
        }
        for (name, entry) in &self.fetch {
            deps.insert(name.clone(), LockEntry {
                version: entry.tag.clone(),
                url: Some(entry.url.clone()),
                hash: None,
                commit: None,
            });
        }
        LockFile {
            version: "1".to_string(),
            dependencies: deps,
        }
    }
}
