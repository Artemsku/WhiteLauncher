![WhiteLauncher | WhiteClient](docs/banner.svg)

**English** · [Русский](README.ru.md)

![Platform](https://img.shields.io/badge/Platform-Windows%20%7C%20macOS%20%7C%20Linux-536DFE?style=for-the-badge) ![Rust](https://img.shields.io/badge/Rust-536DFE?style=for-the-badge&logo=rust&logoColor=white) [![Stars and installer downloads](docs/counters.svg)](https://github.com/Artemsku/WhiteLauncher/releases) [![Checks](https://github.com/Artemsku/WhiteLauncher/actions/workflows/checks.yml/badge.svg)](https://github.com/Artemsku/WhiteLauncher/actions/workflows/checks.yml) [![GPL 3.0](https://img.shields.io/badge/license-GPL--3.0-536dfe)](LICENSE)

[FAQ](FAQ.md) · [Changelog](CHANGELOG.md) · [Security](SECURITY.md) · [Discussions](https://github.com/Artemsku/WhiteLauncher/discussions)

## **[WhiteLauncher is a fork of OneLauncher](https://github.com/Polyfrost/OneLauncher)**

This repository contains the source code for WhiteLauncher, WhiteClient and their shared components.

**WhiteLauncher** is a Minecraft launcher written in Rust. Create your own instances, manage mods and Java versions, and choose how to sign in.

**WhiteClient** is a Minecraft PvP client with preconfigured mods and a customizable interface. Install it in one click from WhiteLauncher.

## Installation

Download the latest version of WhiteLauncher from [GitHub Releases](https://github.com/Artemsku/WhiteLauncher/releases/latest).

### Compatibility · 1.0.1

| Windows (x64) | macOS 13+\* | Linux (x64)\* |
|:---:|:---:|:---:|
| [Windows 11](https://github.com/Artemsku/WhiteLauncher/releases/download/1.0.1/WhiteLauncher-Setup.exe) | [Apple Silicon](https://github.com/Artemsku/WhiteLauncher/releases/download/1.0.1/WhiteLauncher-1.0.1-macOS-arm64.dmg) | [Ubuntu 22.04](https://github.com/Artemsku/WhiteLauncher/releases/download/1.0.1/whitelauncher_1.0.1_amd64.deb) |
| [Windows 10](https://github.com/Artemsku/WhiteLauncher/releases/download/1.0.1/WhiteLauncher-Setup.exe)\* | [Intel](https://github.com/Artemsku/WhiteLauncher/releases/download/1.0.1/WhiteLauncher-1.0.1-macOS-x86_64.dmg) | [Debian 12](https://github.com/Artemsku/WhiteLauncher/releases/download/1.0.1/whitelauncher_1.0.1_amd64.deb) |
| | | [Fedora 45](https://github.com/Artemsku/WhiteLauncher/releases/download/1.0.1/whitelauncher-1.0.1-1.x86_64.rpm) |
| | | [Linux Mint](https://github.com/Artemsku/WhiteLauncher/releases/download/1.0.1/whitelauncher_1.0.1_amd64.deb) |
| | | [Pop!_OS](https://github.com/Artemsku/WhiteLauncher/releases/download/1.0.1/whitelauncher_1.0.1_amd64.deb) |

\* In-game testing required. The launcher itself is also untested on Windows 10, Linux Mint and Pop!_OS.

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

[Build on Windows](BUILD.md)

</details>

## Acknowledgments

- [OneLauncher / OneClient](https://github.com/Polyfrost/OneLauncher) — the foundation of our launcher and client.
- [OneForAllLauncher](https://github.com/OneForAllLauncher/OneForAllLauncher) — extended account and authentication support.
- [FreesmLauncher](https://github.com/FreesmTeam/FreesmLauncher) — offline account handling and custom authentication.
- [Prism Launcher](https://github.com/PrismLauncher/PrismLauncher) — ideas for managing instances and Java versions.

Thank you to the developers and community members who contributed to these projects.

## License

See [LICENSE](LICENSE), [NOTICE](NOTICE.txt) and [ATTRIBUTION](ATTRIBUTION.md) for licensing and third-party component information.
