# WhiteLauncher | WhiteClient

**English** · [Русский](README.ru.md)

![Version](https://img.shields.io/badge/Release-1.0.0-536DFE?style=for-the-badge&logo=github&logoColor=white) ![Platform](https://img.shields.io/badge/Platform-Windows-536DFE?style=for-the-badge) ![Rust](https://img.shields.io/badge/Rust-536DFE?style=for-the-badge&logo=rust&logoColor=white) [![Stars and installer downloads](docs/counters.svg)](https://github.com/Artemsku/WhiteLauncher/releases)

## **[WhiteLauncher is a fork of OneLauncher](https://github.com/Polyfrost/OneLauncher)**

This repository contains the source code for WhiteLauncher, WhiteClient and their shared components.

**WhiteLauncher** is a Minecraft launcher written in Rust. Create your own instances, manage mods and Java versions, and choose how to sign in.

**WhiteClient** is a Minecraft PvP client with preconfigured mods and a customizable interface. Install it in one click from WhiteLauncher.

## Installation

Download the latest version of WhiteLauncher from [GitHub Releases](https://github.com/Artemsku/WhiteLauncher/releases/latest).

| Windows (x86_64) | macOS | Linux |
|:---:|:---:|:---:|
| [Installer](https://github.com/Artemsku/WhiteLauncher/releases/download/1.0.0/WhiteLauncher-Setup.exe) | — | — |

WhiteClient comes with WhiteLauncher. You can download the required Java version directly from the launcher.

## Features

### WhiteLauncher

- Create and manage Minecraft instances.
- Choose Fabric, Forge, NeoForge or Quilt.
- Browse Modrinth, CurseForge and FTB.
- Manage Java versions in the launcher.
- Sign in with Microsoft, Ely.by or a custom authentication server, or use an offline account.
- Import and export modpacks.
- Review game logs and diagnose crashes.
- Share your activity with Discord Rich Presence.

### WhiteClient

- Preconfigured PvP instances.
- In-game mod settings.
- Customizable HUD.
- Settings profiles and configuration sharing.
- In-game chat.
- Animated capes and 3D skins.
- Discord Rich Presence.

---

<details>
<summary><strong>For developers</strong></summary>

### Contributing

Contributions are welcome! Read the [contributing guidelines](CONTRIBUTING.md) before getting started.

### Requirements

You only need these tools to build the project from source.

- [Rust](https://rustup.rs/)
- [Java Development Kit](https://adoptium.net/)
- Visual Studio Build Tools
- Windows SDK

### Building and running

```sh
# Run the launcher
cargo run -p oneclient_app --bin WhiteLauncher

# Build a release binary
cargo build -p oneclient_app --bin WhiteLauncher --release
```

</details>

## Acknowledgments

- [OneLauncher / OneClient](https://github.com/Polyfrost/OneLauncher) — the foundation of our launcher and client.
- [OneForAllLauncher](https://github.com/OneForAllLauncher/OneForAllLauncher) — extended account and authentication support.
- [FreesmLauncher](https://github.com/FreesmTeam/FreesmLauncher) — offline account handling and custom authentication.
- [Prism Launcher](https://github.com/PrismLauncher/PrismLauncher) — ideas for managing instances and Java versions.

Thank you to the developers and community members who contributed to these projects.

## License

See [LICENSE](LICENSE), [NOTICE](NOTICE.txt) and [ATTRIBUTION](ATTRIBUTION.md) for licensing and third-party component information.
