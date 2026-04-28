# 7DTD Anime Launcher

Интуитивный лаунчер для `7 Days to Die` с аниме-стилистикой и установкой модпака из `GitHub Releases`.

## Быстрый старт

1. Собрать: двойной клик `build-release.bat`
2. Запустить: двойной клик `Launcher.exe` (в корне)
3. Если `Launcher.exe` ещё нет: `run-launcher.bat`

## Навигация по проекту

- `Launcher.exe` — главный видимый запуск (появляется после сборки)
- `src/` — frontend (React + TS)
- `src-tauri/` — backend/desktop (Tauri + Rust)
- `scripts/` — скрипты сборки и автоматизации
- `_legacy/` — архив старых CMake/phase0 файлов

## Сборка релизов

Используется рабочий toolchain: `D:\BULDER\Common7\Tools\VsDevCmd.bat`.

Сборка создаёт:

- `Launcher.exe` в корне
- NSIS setup: `src-tauri/target/release/bundle/nsis/*.exe`
- MSI: `src-tauri/target/release/bundle/msi/*.msi`

## Публикация релиза

См. чеклист: `.github/ISSUE_TEMPLATE/release-checklist.md`.
Шаблон заметок релиза: `.github/release-template.md`.