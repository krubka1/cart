use crate::config::Config;
use std::path::Path;

pub fn create_project(name: &str, is_lib: bool) -> anyhow::Result<()> {
    let project_dir = Path::new(name);

    if project_dir.exists() {
        anyhow::bail!("Directory '{}' already exists", name);
    }

    std::fs::create_dir_all(project_dir)?;
    std::fs::create_dir_all(project_dir.join("src"))?;

    let project_type = if is_lib { "library" } else { "executable" };

    let config = Config {
        project: crate::config::ProjectConfig {
            name: name.to_string(),
            version: "0.1.0".to_string(),
            edition: "c++17".to_string(),
            r#type: project_type.to_string(),
        },
        ..Default::default()
    };

    config.write_to_file(&project_dir.join("cart.toml"))?;

    // Create main.cpp
    let main_content = if is_lib {
        format!(
            r#"#pragma once

namespace {} {{

    int add(int a, int b) {{
        return a + b;
    }}

}} // namespace {}
"#,
            name, name
        )
    } else {
        format!(
            r#"#include <iostream>

int main(int argc, char* argv[]) {{
    std::cout << "Hello from {}!" << std::endl;
    return 0;
}}
"#,
            name
        )
    };

    let src_filename = if is_lib {
        format!("{}.hpp", name)
    } else {
        "main.cpp".to_string()
    };
    std::fs::write(project_dir.join("src").join(&src_filename), main_content)?;

    // Create .gitignore
    let gitignore = r#".cart/
cmake-build-*/
build/
compile_commands.json
.vscode/
.idea/
*.o
*.obj
*.exe
*.out
*.app
*.dSYM/
*.log
"#;
    std::fs::write(project_dir.join(".gitignore"), gitignore)?;

    // Initialize git repo
    let _ = std::process::Command::new("git")
        .args(["init"])
        .current_dir(project_dir)
        .output();

    let _ = std::process::Command::new("git")
        .args(["add", "."])
        .current_dir(project_dir)
        .output();

    let _ = std::process::Command::new("git")
        .args(["commit", "-m", "Initial commit: cart project scaffold"])
        .current_dir(project_dir)
        .output();

    Ok(())
}
