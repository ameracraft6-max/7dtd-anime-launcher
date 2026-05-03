# 7DTD Anime Launcher

Cyber Tokyo anime-лаунчер для `7 Days to Die` с синхронизацией модпака из `GitHub Releases`.
Интерфейс оформлен как Anime Poster Dashboard: локальный poster-фон, HUD-панели, мониторинг сервера и live-log.

## Быстрый запуск

1. Собрать: двойной клик `build-release.bat`
2. Запустить: двойной клик `Launcher.exe`
3. Fallback запуск: `run-launcher.bat`

## Карта папок

- `Launcher.exe` — главный видимый запуск в корне
- `app/` — весь рабочий код приложения (frontend + tauri backend)
- `app/src/assets/poster-survivor-bg.png` — локальный bitmap-фон dashboard
- `scripts/` — скрипты сборки и автоматизации
- `_legacy/` — архив старых CMake/phase0 файлов
- `.github/` — release-шаблоны и чеклисты публикации

## Дефолтный modpack

Из коробки в лаунчере уже преднастроено:
- `repo`: `ameracraft6-max/7dtd-anime-launcher`
- `channel`: `latest`

## Подготовка modpack release

1. Убедиться, что эталонные моды лежат в `E:\SteamLibrary\steamapps\common\7 Days To Die\Mods`
2. Запустить `prepare-modpack-release.bat`
3. Загрузить в GitHub Release файлы из `release-modpack/`:
   - `modpack-001.zip`, `modpack-002.zip`, ... если архив разбит на части
   - `manifest.json`

Лаунчер скачивает эти файлы из GitHub Release, сверяет SHA-256/размер каждого файла и приводит папку игры `Mods` к manifest.

## Проверка и запуск

- `Проверить` валидирует путь игры, manifest release и установленную папку `Mods`.
- `Установить / Обновить моды` скачивает release archive, синхронизирует `Mods` и повторно проверяет результат.
- `Играть` активна только после успешной проверки модов и запускает игру через Steam (`steam://run/251570`) с fallback на `7DaysToDie.exe`.

## GitHub кнопка

В верхней панели есть встроенная кнопка `GitHub`, которая открывает репозиторий проекта.

## Мониторинг сервера

В лаунчере встроен мониторинг сервера `5.39.17.52:26891`:
- Online/Offline
- Ping
- Players (online/max)
- Автообновление каждые 15 секунд + ручная кнопка обновления

## Сборка

Сборка запускается через `D:\BULDER\Common7\Tools\VsDevCmd.bat`.

Результаты:
- `Launcher.exe` (корень)
- `app/src-tauri/target/release/bundle/nsis/*.exe`
- `app/src-tauri/target/release/bundle/msi/*.msi`

## Installer

One-click installer собирается вместе с релизной сборкой Tauri:

- `app/src-tauri/target/release/bundle/nsis/7DTD Anime Launcher_*_x64-setup.exe`
- `app/src-tauri/target/release/bundle/msi/7DTD Anime Launcher_*_x64_en-US.msi`

Installer ставит лаунчер и WebView2 runtime через bootstrapper, если он отсутствует. Модпак внутрь installer не вшивается: лаунчер скачивает актуальные моды из GitHub Release.

## Деплой модов на сервер по SSH/SFTP

Скрипт `scripts/deploy-server-mods.ps1` упаковывает локальную папку `Mods`, делает backup серверной папки и заменяет её через `scp/ssh`.

Минимальные переменные окружения:

```powershell
$env:SEVEN_SERVER_HOST = "server.example.com"
$env:SEVEN_SERVER_USER = "steam"
$env:SEVEN_SERVER_MODS_PATH = "/path/to/7DaysToDie/Mods"
$env:SEVEN_SERVER_SSH_KEY = "C:\Users\you\.ssh\id_rsa"
$env:SEVEN_SERVER_RESTART_CMD = "systemctl --user restart 7dtd"
```

Запуск:

```powershell
powershell -ExecutionPolicy Bypass -File scripts\deploy-server-mods.ps1 -NoPause
```
