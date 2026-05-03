param(
  [switch]$NoPause
)

$ErrorActionPreference = "Stop"
$root = "e:\LAUCHER7DAY"
$appDir = Join-Path $root "app"
$env:Path += ";C:\Program Files\nodejs;C:\Users\amera\.cargo\bin"
$launcherBuiltExe = Join-Path $appDir "src-tauri\target\release\seven_anime_launcher.exe"
$launcherRootExe = Join-Path $root "Launcher.exe"

Write-Host "[1/4] Installing dependencies..." -ForegroundColor Cyan
Push-Location $appDir
npm.cmd install
Pop-Location

Write-Host "[2/4] Building with D:\BULDER toolchain..." -ForegroundColor Cyan
cmd /c ".\scripts\build-with-d-tools.bat"
if ($LASTEXITCODE -ne 0) {
  throw "Build failed"
}

Write-Host "[3/4] Copying Launcher.exe to project root..." -ForegroundColor Cyan
if (!(Test-Path $launcherBuiltExe)) {
  throw "Built exe not found: $launcherBuiltExe"
}
Copy-Item -Force $launcherBuiltExe $launcherRootExe
if (!(Test-Path $launcherRootExe)) {
  throw "Failed to place Launcher.exe in root"
}

Write-Host "[4/4] Done." -ForegroundColor Green
Write-Host "Visible launcher:" -ForegroundColor Green
Write-Host "- $launcherRootExe"
Write-Host "Installers:" -ForegroundColor Green
Write-Host "- app/src-tauri/target/release/bundle/nsis/*.exe"
Write-Host "- app/src-tauri/target/release/bundle/msi/*.msi"

if (-not $NoPause) {
  Write-Host "Press Enter to close..." -ForegroundColor DarkGray
  [void][System.Console]::ReadLine()
}