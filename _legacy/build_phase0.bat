@echo off
REM Temporary build helper for Phase 0 verification.
REM Activates the MSVC env, configures CMake with Ninja, and builds.

call "D:\VS CODE 1\VC\Auxiliary\Build\vcvars64.bat" >NUL
if errorlevel 1 (
    echo [build_phase0] vcvars64 failed
    exit /b 1
)

pushd "%~dp0"
cmake -S . -B build -G "Ninja" -DCMAKE_BUILD_TYPE=RelWithDebInfo
if errorlevel 1 (
    popd
    exit /b 1
)
cmake --build build --config RelWithDebInfo
set BUILD_RC=%ERRORLEVEL%
popd
exit /b %BUILD_RC%
