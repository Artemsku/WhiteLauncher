[English](BUILD.md) · [Русский](BUILD.ru.md)

# Сборка для Windows x64

Используйте актуальную ветку main. Установите PowerShell 7, Git, Rust stable 1.97 или новее (MSVC), Visual Studio C++ Build Tools с Windows SDK и x64 CRT, Python 3.11+ и JDK 21. Укажите папку JDK в JAVA_HOME. В корне репозитория выполните

```powershell
./prepare-build.ps1
./build-local.ps1 -Release
cargo test --locked -p oneclient_discord --lib
./pack-local.ps1 -Release
Get-FileHash ./WhiteLauncher-Setup.exe -Algorithm SHA256
```

Скрипт подготовки скачивает ASM, Minisign и вспомогательный агент в .deps, проверяет контрольные суммы и подпись манифеста. При ошибке проверки остановитесь. При упаковке проверяются встроенный клиент, шесть распакованных файлов и ярлык. Для отладки уберите -Release из обеих команд.

Перед новым выпуском обновите Cargo.toml, Cargo.lock и обе истории версий. Запустите **Windows installer** из main с опцией создания черновика. До ручной публикации проверьте установку в чистом профиле Windows и запуск своей сборки и WhiteClient.
