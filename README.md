# WhiteLauncher 1.0.0

Сборка 25 для Windows x64. WhiteLauncher управляет пользовательскими сборками Minecraft, а WhiteClient запускает готовые PvP-сборки.

[Скачать WhiteLauncher-Setup.exe](https://github.com/Artemsku/WhiteLauncher/releases/download/1.0.0/WhiteLauncher-Setup.exe)

## Что входит

- Клиентские версии 1.8.9, 1.21.1, 1.21.11, 26.1.2, 26.2, 26.3 и 26.4.1.
- Discord Rich Presence с отдельными статусами для лаунчера и клиента. Показ игрового ника и домена сервера включён по умолчанию. Оба переключателя находятся в настройках лаунчера.
- Исходники лаунчера в packages, установщика в setup и клиентских модификаций в whiteclient.

## Разработка

Снимок текущей версии. Лаунчер собран в профиле dev, установщик в release. Скрипты build-local.ps1 и pack-local.ps1 рассчитаны на локальное окружение Windows и запуск из родительского каталога рядом с папками WhiteLauncher, deps и tmp. Пути к инструментам и внешние зависимости нужно настроить отдельно. Сценарии автоматизации исходного форка сохранены в .github/workflows-disabled.

[Описание исходного форка](README-upstream.md) · [Лицензия](LICENSE) · [Авторы и компоненты](ATTRIBUTION.md) · [Уведомления](NOTICE.txt)
