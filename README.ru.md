![WhiteLauncher | WhiteClient](docs/banner.svg)

[English](README.md) · **Русский**

![Platform](https://img.shields.io/badge/Platform-Windows%20%7C%20macOS%20%7C%20Linux-536DFE?style=for-the-badge) ![Rust](https://img.shields.io/badge/Rust-536DFE?style=for-the-badge&logo=rust&logoColor=white) [![Звёзды и скачивания установщика](docs/counters.svg)](https://github.com/Artemsku/WhiteLauncher/releases) [![Checks](https://github.com/Artemsku/WhiteLauncher/actions/workflows/checks.yml/badge.svg)](https://github.com/Artemsku/WhiteLauncher/actions/workflows/checks.yml) [![GPL 3.0](https://img.shields.io/badge/license-GPL--3.0-536dfe)](LICENSE)

[Частые вопросы](FAQ.ru.md) · [История версий](CHANGELOG.ru.md) · [Безопасность](SECURITY.ru.md) · [Обсуждения](https://github.com/Artemsku/WhiteLauncher/discussions)

## **[WhiteLauncher является форком OneLauncher](https://github.com/Polyfrost/OneLauncher)**

Единый репозиторий, содержащий исходный код WhiteLauncher, WhiteClient и их общей программной части.

**WhiteLauncher** — современный лаунчер Minecraft, написанный на Rust, с поддержкой пользовательских сборок, управления модами, версиями Java и несколькими способами авторизации.

**WhiteClient** — PvP-клиент Minecraft с набором предварительно настроенных модов, гибкой персонализацией интерфейса и возможностью установки в один клик.

## Установка

Вы можете скачать последнюю версию WhiteLauncher в разделе [GitHub Releases](https://github.com/Artemsku/WhiteLauncher/releases/latest).

### Совместимость · 1.0.1

| Windows (x64) | macOS 13+\* | Linux (x64)\* |
|:---:|:---:|:---:|
| [Windows 11](https://github.com/Artemsku/WhiteLauncher/releases/download/1.0.1/WhiteLauncher-Setup.exe) | [Apple Silicon](https://github.com/Artemsku/WhiteLauncher/releases/download/1.0.1/WhiteLauncher-1.0.1-macOS-arm64.dmg) | [Ubuntu 22.04](https://github.com/Artemsku/WhiteLauncher/releases/download/1.0.1/whitelauncher_1.0.1_amd64.deb) |
| [Windows 10](https://github.com/Artemsku/WhiteLauncher/releases/download/1.0.1/WhiteLauncher-Setup.exe)\* | [Intel](https://github.com/Artemsku/WhiteLauncher/releases/download/1.0.1/WhiteLauncher-1.0.1-macOS-x86_64.dmg) | [Debian 12](https://github.com/Artemsku/WhiteLauncher/releases/download/1.0.1/whitelauncher_1.0.1_amd64.deb) |
| | | [Fedora 45](https://github.com/Artemsku/WhiteLauncher/releases/download/1.0.1/whitelauncher-1.0.1-1.x86_64.rpm) |
| | | [Linux Mint](https://github.com/Artemsku/WhiteLauncher/releases/download/1.0.1/whitelauncher_1.0.1_amd64.deb) |
| | | [Pop!_OS](https://github.com/Artemsku/WhiteLauncher/releases/download/1.0.1/whitelauncher_1.0.1_amd64.deb) |

\* Требуется проверка непосредственно в игре. На Windows 10, Linux Mint и Pop!_OS сам лаунчер пока тоже не проверяли.

WhiteClient встроен в WhiteLauncher и не требует отдельной установки. Необходимую версию Java можно скачать непосредственно через лаунчер.

## Возможности

### WhiteLauncher

- Создание и управление сборками Minecraft.
- Поддержка Fabric, Forge, NeoForge и Quilt.
- Интеграция Modrinth, CurseForge и FTB.
- Встроенный менеджер версий Java.
- Поддержка Microsoft, Ely.by, автономных аккаунтов и собственных серверов авторизации.
- Импорт и экспорт сборок.
- Встроенный анализ игровых журналов и ошибок.
- Discord Rich Presence.

### WhiteClient

- Предварительно настроенные PvP-сборки.
- Встроенное меню управления модами.
- Настраиваемый HUD.
- Профили настроек и обмен конфигурациями.
- Внутриигровое общение.
- Анимация плащей и объёмные скины.
- Discord Rich Presence.

---

<details>
<summary><strong>Для разработчиков</strong></summary>

### Участие в разработке

Мы приветствуем любой вклад в развитие проекта! Перед началом работы ознакомьтесь с [руководством для участников](CONTRIBUTING.ru.md).

[Сборка для Windows](BUILD.ru.md)

</details>

## Благодарности

- [OneLauncher / OneClient](https://github.com/Polyfrost/OneLauncher) — основа лаунчера и клиента.
- [OneForAllLauncher](https://github.com/OneForAllLauncher/OneForAllLauncher) — расширенная система авторизации.
- [FreesmLauncher](https://github.com/FreesmTeam/FreesmLauncher) — механизмы офлайн-аккаунтов и пользовательской авторизации.
- [Prism Launcher](https://github.com/PrismLauncher/PrismLauncher) — идеи управления сборками и версиями Java.

Благодарим разработчиков и сообщество за вклад в развитие Minecraft.

## Лицензия

Информация о лицензировании и используемых компонентах доступна в файлах [LICENSE](LICENSE), [NOTICE](NOTICE.txt) и [ATTRIBUTION](ATTRIBUTION.md).
