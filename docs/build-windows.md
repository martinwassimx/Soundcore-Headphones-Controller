# Building Ma Controller on Windows

## Prerequisites

- [Rust toolchain](https://rustup.rs/) (stable MSVC)
- [just](https://github.com/casey/just) (optional task runner)
- [Inno Setup 6](https://jrsoftware.org/isinfo.php) (for building the Windows installer)

## Building the CLI (`openscq30.exe`)

```powershell
cargo build --package openscq30-cli --profile release-fast
# Output: .\target\release-fast\openscq30.exe
```

For full LTO optimization, replace `--profile release-fast` with `--release`.

## Building the Desktop GUI (`openscq30-gui.exe`)

```powershell
cargo build --package openscq30-gui --release --locked
# Output: .\target\release\openscq30-gui.exe
```

The GUI binary targets the Windows GUI subsystem (`WINDOWS_GUI`), so launching it directly or from shortcuts does not spawn a console window. Runtime diagnostics are written to `%APPDATA%\openscq30\openscq30-gui.log`.

## Building the Windows Installer

1. Stage the release binary into `packaging\windows\root\openscq30-gui.exe`.
2. Compile `packaging\windows\setup.iss` with Inno Setup (`ISCC.exe`):

```powershell
New-Item -ItemType Directory -Force -Path packaging\windows\root, build-output | Out-Null
Copy-Item target\release\openscq30-gui.exe packaging\windows\root\openscq30-gui.exe -Force
$outDir = (Resolve-Path '.\build-output').Path
& "$env:LOCALAPPDATA\Programs\Inno Setup 6\ISCC.exe" "/O$outDir" packaging\windows\setup.iss
```

The resulting installer is created at:

`build-output\Ma-Soundcore-Headphones-Controller-Setup-2.13.0.exe`
