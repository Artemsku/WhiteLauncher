# Contributing to WhiteLauncher and WhiteClient

**English** · [Русский](CONTRIBUTING.ru.md)

You can help by reporting a bug, improving a translation, testing a build or sending a patch. Please follow our [Code of Conduct](CODE_OF_CONDUCT.md).

## Report a bug or suggest a feature

Search [existing issues](https://github.com/Artemsku/WhiteLauncher/issues) first. Tell us where the problem occurs.

- **WhiteLauncher** — installation, accounts, Java, downloads and custom Minecraft instances.
- **WhiteClient** — preconfigured PvP builds, in-game menus and mods.

Include the launcher version, operating system, steps to reproduce, what you expected and what happened. For in-game issues, include the Minecraft version, loader and Java version. For a feature request, describe what you want to do and how the change would help.

Remove tokens, personal paths, server addresses and private messages from screenshots and logs. Never attach account files.

## Improve a translation

You can suggest a correction in an issue without writing code. Include the language, screen, current text and proposed wording. For example, the Russian button that confirms quitting the game should read “Выйти”.

- Launcher strings live in [packages/oneclient_app/lang](packages/oneclient_app/lang). Use [en_us.json](packages/oneclient_app/lang/en_us.json) as the reference.
- For the client, see [whiteclient](whiteclient) and its [language files](whiteclient/lang). Include the affected Minecraft version.
- Keep keys, placeholders and formatting intact. Leave in-game HUD text and physical key labels in English.

## Submit a change

1. Create a branch from the latest `main`. Keep each pull request focused on one change.
2. Launcher and installer code is in [packages](packages) and [setup](setup). In-game changes belong in [whiteclient](whiteclient). Keep WhiteClient additions out of custom launcher instances.
3. Check the affected behavior. For example, run `cargo test -p oneclient_discord --lib` for Discord changes. For translations, validate the files and check the text on screen. For documentation, check links and formatting.
4. Describe the change, link any related issue, and list what you tested and what remains unverified. Separate automated results from in-game checks.

Preserve [LICENSE](LICENSE), [ATTRIBUTION.md](ATTRIBUTION.md), [NOTICE.txt](NOTICE.txt) and original copyright notices.
