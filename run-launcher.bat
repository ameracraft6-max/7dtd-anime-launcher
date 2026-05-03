@echo off
setlocal

if exist ".\Launcher.exe" (
  start "" ".\Launcher.exe"
  exit /b 0
)

set EXE_FALLBACK=app\src-tauri\target\release\seven_anime_launcher.exe
if exist "%EXE_FALLBACK%" (
  start "" "%EXE_FALLBACK%"
  exit /b 0
)

echo Launcher.exe not found in root.
echo Build first: build-release.bat
pause
exit /b 1