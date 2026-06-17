use clap::{Parser, Subcommand};
use colored::Colorize;
use std::path::{Path, PathBuf};

mod build;
mod cache;
mod commands;
mod config;
mod project;

#[derive(Parser)]
#[command(name = "cart", version, about = "Cargo for C++ — build tool that doesn't suck")]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    /// Create a new C++ project
    New {
        /// Project name
        name: String,
        /// Create a library instead of executable
        #[arg(long)]
        lib: bool,
    },
    /// Build the project
    Build {
        /// Build in release mode
        #[arg(long)]
        release: bool,
    },
    /// Build and run the project
    Run {
        /// Build in release mode
        #[arg(long)]
        release: bool,
    },
    /// Run tests
    Test,
    /// Clean build artifacts
    Clean,
    /// Add a dependency
    Add {
        /// Dependency name (e.g., "glfw", "opengl")
        dependency: String,
        /// Git repository URL to fetch from
        #[arg(long)]
        git: Option<String>,
        /// Git tag/branch/commit to use (default: auto-detected per package)
        #[arg(long)]
        tag: Option<String>,
        /// Mark as system dependency (use pkg-config / find_package)
        #[arg(long)]
        system: bool,
        /// Use the latest available tag (auto-resolves from remote)
        #[arg(long)]
        latest: bool,
    },
    /// Remove a dependency
    Remove {
        /// Dependency name to remove
        dependency: String,
    },
    /// Print path to compile_commands.json for LSP integration
    Lsp {
        /// Use release build directory
        #[arg(long)]
        release: bool,
    },
}

fn main() {
    let cli = Cli::parse();

    let result = match cli.command {
        Commands::New { name, lib } => commands::new::execute(&name, lib),
        Commands::Build { release } => commands::build::execute(release),
        Commands::Run { release } => commands::run::execute(release),
        Commands::Test => commands::test::execute(),
        Commands::Clean => commands::clean::execute(),
        Commands::Add { dependency, git, tag, system, latest } => {
            commands::add::execute(&dependency, git.as_deref(), tag.as_deref(), system, latest)
        }
        Commands::Remove { dependency } => {
            commands::remove::execute(&dependency)
        }
        Commands::Lsp { release } => {
            commands::lsp::execute(release)
        }
    };

    if let Err(e) = result {
        let msg = format!("{}", e);
        for line in msg.lines() {
            action_error("Error", line);
        }
        std::process::exit(1);
    }
}

pub fn find_project_root() -> Option<PathBuf> {
    let mut dir = std::env::current_dir().ok()?;
    loop {
        if dir.join("cart.toml").exists() {
            return Some(dir);
        }
        if !dir.pop() {
            return None;
        }
    }
}

pub fn action(action: &str, msg: &str) {
    println!("  {:>8} {}", action.green().bold(), msg);
}

pub fn action_info(action: &str, msg: &str) {
    println!("  {:>8} {}", action.cyan().bold(), msg);
}

#[allow(dead_code)]
pub fn action_warn(action: &str, msg: &str) {
    println!("  {:>8} {}", action.yellow().bold(), msg);
}

pub fn action_error(action: &str, msg: &str) {
    eprintln!("  {:>8} {}", action.red().bold(), msg);
}

pub fn symlink_compile_commands(build_dir: &Path, root: &Path) {
    let src = build_dir.join("compile_commands.json");
    let dst = root.join("compile_commands.json");
    if !src.exists() {
        return;
    }
    let _ = std::fs::remove_file(&dst);
    #[cfg(unix)]
    {
        let _ = std::os::unix::fs::symlink(&src, &dst);
    }
    #[cfg(windows)]
    {
        match std::os::windows::fs::symlink_file(&src, &dst) {
            Ok(_) => {}
            Err(_) => {
                let _ = std::fs::copy(&src, &dst);
            }
        }
    }
}
