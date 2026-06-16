use crate::project;

pub fn execute(name: &str, is_lib: bool) -> anyhow::Result<()> {
    crate::action_info("Creating", &format!("{} project '{}'...",
        if is_lib { "library" } else { "binary" }, name));
    project::create_project(name, is_lib)?;
    let kind = if is_lib { "library" } else { "executable" };
    crate::action("Created", &format!("{} `{}` ({})", kind, name, if is_lib { "lib" } else { "bin" }));
    println!();
    Ok(())
}
