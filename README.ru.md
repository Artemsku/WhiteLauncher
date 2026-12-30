# WhiteLauncher | WhiteClient

[English](README.md) · **Русский**

![Version](https://img.shields.io/badge/Release-1.0.0-536DFE?style=for-the-badge&logo=github&logoColor=white) ![Platform](https://img.shields.io/badge/Platform-Windows-536DFE?style=for-the-badge) ![Rust](https://img.shields.io/badge/Rust-536DFE?style=for-the-badge&logo=rust&logoColor=white) [![Звёзды и скачивания установщика](docs/counters.svg)](https://github.com/Artemsku/WhiteLauncher/releases)

## **[WhiteLauncher является форком OneLauncher](https://github.com/Polyfrost/OneLauncher)**

Единый репозиторий, содержащий исходный код WhiteLauncher, WhiteClient и их общей программной части.

**WhiteLauncher** — современный лаунчер Minecraft, написанный на Rust, с поддержкой пользовательских сборок, управления модами, версиями Java и несколькими способами авторизации.

**WhiteClient** — PvP-клиент Minecraft с набором предварительно настроенных модов, гибкой персонализацией интерфейса и возможностью установки в один клик.

## Установка

Вы можете скачать последнюю версию WhiteLauncher в разделе [GitHub Releases](https://github.com/Artemsku/WhiteLauncher/releases/latest).

| Windows (x86_64) | macOS | Linux |
|:---:|:---:|:---:|
| [Установщик](https://github.com/Artemsku/WhiteLauncher/releases/download/1.0.0/WhiteLauncher-Setup.exe) | — | — |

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

### Требования

Следующие инструменты необходимы исключительно для самостоятельной сборки проекта из исходного кода.

- [Rust](https://rustup.rs/)
- [Java Development Kit](https://adoptium.net/)
- Visual Studio Build Tools
- Windows SDK

### Сборка и запуск

```sh
# Запуск приложения
cargo run -p oneclient_app --bin WhiteLauncher

# Сборка релизной версии
cargo build -p oneclient_app --bin WhiteLauncher --release
```

</details>

## Благодарности

- [OneLauncher / OneClient](https://github.com/Polyfrost/OneLauncher) — основа лаунчера и клиента.
- [OneForAllLauncher](https://github.com/OneForAllLauncher/OneForAllLauncher) — расширенная система авторизации.
- [FreesmLauncher](https://github.com/FreesmTeam/FreesmLauncher) — механизмы офлайн-аккаунтов и пользовательской авторизации.
- [Prism Launcher](https://github.com/PrismLauncher/PrismLauncher) — идеи управления сборками и версиями Java.

Благодарим разработчиков и сообщество за вклад в развитие Minecraft.

## Лицензия

Информация о лицензировании и используемых компонентах доступна в файлах [LICENSE](LICENSE), [NOTICE](NOTICE.txt) и [ATTRIBUTION](ATTRIBUTION.md).
