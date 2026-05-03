@echo off
call "D:\BULDER\Common7\Tools\VsDevCmd.bat" -arch=x64 -host_arch=x64
if errorlevel 1 exit /b 1

set "PATH=%PATH%;C:\Program Files\nodejs;C:\Users\amera\.cargo\bin"
where link || exit /b 1
where cl || exit /b 1
where cargo || exit /b 1
where npm || exit /b 1

cd /d "%~dp0..\app"
npm run build:exe
if errorlevel 1 exit /b 1