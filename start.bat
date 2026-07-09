@echo off
echo ToReview - Tauri Dev Launcher
echo.

:: Check for Node.js
where node >nul 2>&1
if %errorlevel% neq 0 (
    echo [ERROR] Node.js not found. Please install Node.js >= 18 from https://nodejs.org
    pause
    exit /b 1
)

:: Check node_modules
if not exist "node_modules\" (
    echo Installing dependencies...
    call npm install
    if %errorlevel% neq 0 (
        echo [ERROR] npm install failed.
        pause
        exit /b 1
    )
)

:: Check Rust
where cargo >nul 2>&1
if %errorlevel% neq 0 (
    echo [ERROR] Rust not found. Please install Rust from https://rustup.rs
    echo You also need Visual Studio 2022 Build Tools ^(C++ workload^) or MinGW-w64.
    pause
    exit /b 1
)

:: Launch
echo Starting Tauri dev server...

:: Fix PATH: ensure Rust's bundled MinGW tools come before any broken system MinGW
if exist "%USERPROFILE%\.rustup\toolchains\stable-x86_64-pc-windows-gnu\lib\rustlib\x86_64-pc-windows-gnu\bin\self-contained" (
    set "PATH=%USERPROFILE%\.rustup\toolchains\stable-x86_64-pc-windows-gnu\lib\rustlib\x86_64-pc-windows-gnu\bin\self-contained;%USERPROFILE%\.rustup\toolchains\stable-x86_64-pc-windows-gnu\lib\rustlib\x86_64-pc-windows-gnu\bin;%PATH%"
)

npm run dev

if %errorlevel% neq 0 (
    echo.
    echo [ERROR] Tauri failed to start.
    echo Make sure you have installed:
    echo   - Visual Studio 2022 Build Tools ^(MSVC, C++ workload^)
    echo   OR
    echo   - Rust GNU toolchain + MinGW-w64
    pause
    exit /b 1
)
