# cart — Cargo for C++

**cart** is a zero-config build tool and package manager for C++. Declare your dependencies in `cart.toml`, run `cart build`, and it handles the rest — fetching packages, generating CMake, and building with Ninja.

```toml
[project]
name = "my-game"
version = "0.1.0"
edition = "c++17"
type = "executable"

[dependencies]
sdl2 = "system"
glm = "system"
opengl = "system"

[fetch]
imgui = { url = "https://github.com/ocornut/imgui", tag = "v1.92.7-docking" }
```

## Quickstart

```bash
# Install
cargo install cart

# Create a project
cart new my-project
cd my-project

# Add dependencies
cart add glfw
cart add imgui

# Build and run
cart run
```

## Commands

| Command | Description |
|---------|-------------|
| `cart new <name>` | Create a new C++ project |
| `cart build` | Build the project |
| `cart run` | Build and run |
| `cart test` | Run tests |
| `cart add <dep>` | Add a dependency |
| `cart remove <dep>` | Remove a dependency |
| `cart clean` | Clean build artifacts |
| `cart lsp` | Print path to `compile_commands.json` for editors |

## Dependencies

cart supports three kinds of dependencies:

### Known packages
Auto-fetched from GitHub — just `cart add <name>`:

`glfw` `sdl2` `imgui` `imguizmo` `spdlog` `fmt` `catch2` `doctest` `nlohmann_json` `assimp` `box2d` `bullet3` `zlib` `curl` `freetype`

### Git dependencies
Any git repository:

```bash
cart add my-lib --git https://github.com/user/my-lib --tag v1.0
```

### System packages
For libraries installed on your system (OpenGL, X11, etc.):

```bash
cart add opengl --system
cart add x11 --system
```

## How it works

1. `cart build` reads `cart.toml` from the current directory
2. Fetches git dependencies into `.cart/vendor/` (project-local, not global cache)
3. Generates `CMakeLists.txt` into `.cart/generated/` with FetchContent and pkg-config
4. Configures with CMake (Ninja preferred, auto-detected)
5. Builds your project

The generated `CMakeLists.txt` lives in `.cart/generated/` — your project root stays clean with only `cart.toml` visible. A `compile_commands.json` symlink is placed at the project root for LSP support (clangd picks it up automatically).

### Version safety

Every build pins the exact commit SHA of each dependency in `.cart/cart.lock`:

```toml
[dependencies.fmt]
version = "10.2.1"
url = "https://github.com/fmtlib/fmt"
commit = "e69e5f977d458f2650bb346dadf2ad30c5320281"
```

If a dependency's remote changes (force-push, rewrite), cart warns you because the fetched commit doesn't match the locked SHA. Update by changing the tag in `cart.toml` and rebuilding.

### Editor integration

`cart lsp` prints the path to `compile_commands.json`. Editors like Neovim (clangd) and VS Code find it automatically at the project root — no manual LSP configuration needed.

## cart.toml reference

```toml
[project]
name = "my-project"          # Project name
version = "0.1.0"            # Version
edition = "c++17"            # C++ standard
type = "executable"          # "executable" or "library"

[build]
standard = "c++17"           # C++ standard override
compiler = "clang++"         # Optional: compiler path
warnings = "all"             # "all", "extra", or "none"
optimization = "default"     # Optimization level

[dependencies]
sdl2 = "system"              # System packages
glm = "system"

[fetch]
imgui = { url = "...", tag = "v1.92.7-docking" }   # Git packages

[source]
extra_dirs = ["Editor/src", "Runtime/src"]          # Extra source dirs
extra_files = ["lib/special.cpp"]                    # Extra source files

[include]
dirs = ["include", "lib"]                           # Extra include dirs

[compile]
force_include = ["GL/glew.h"]                       # Forced includes

[defines]
SOL_NO_LUA_HPP = "1"                                # Compile definitions
IMGUI_IMPL_OPENGL_LOADER_GLEW = ""

[links]
linux = ["pthread", "dl"]                           # Platform link libs
windows = ["ws2_32"]
macos = ["pthread"]
```

## How this was made

This project was made entirely with AI. I came up with the idea and directed it;
the code was written by AI tools, not by hand. I made it out of boredom, for fun.

## License

MIT
