[English](BUILD.md) · [Русский](BUILD.ru.md)

# Building on Windows x64

Use the current main branch. Install PowerShell 7, Git, Rust stable 1.97 or newer (MSVC), Visual Studio C++ Build Tools with Windows SDK and x64 CRT, Python 3.11+ and JDK 21. Set JAVA_HOME to the JDK directory. From the repository root run

```powershell
./prepare-build.ps1
./build-local.ps1 -Release
cargo test --locked -p oneclient_discord --lib
./pack-local.ps1 -Release
Get-FileHash ./WhiteLauncher-Setup.exe -Algorithm SHA256
```

Preparation downloads ASM, Minisign and the helper agent into .deps and verifies checksums and the signed manifest. Stop if verification fails. Packaging verifies the embedded client, six extracted files and the shortcut. Omit -Release from both scripts for a debug launcher.

For a new release update Cargo.toml, Cargo.lock and both changelogs. Run **Windows installer** from main with the draft option. Check the installer on a clean Windows profile and launch a custom instance and WhiteClient before publishing manually.
