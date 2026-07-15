@echo off
echo ==========================================
echo   ToReview - Build Installer
echo ==========================================
echo.

REM Check Node.js
where node >nul 2>&1
if %errorlevel% neq 0 (
    echo [ERROR] Node.js is not installed. Please install Node.js first.
    pause
    exit /b 1
)
echo [OK] Node.js found: 
node -v

REM Check Rust
where cargo >nul 2>&1
if %errorlevel% neq 0 (
    echo [ERROR] Rust/Cargo is not installed. Please install Rust first.
    pause
    exit /b 1
)
echo [OK] Rust/Cargo found:
cargo --version

REM Install dependencies
echo.
echo [1/3] Installing npm dependencies...
call npm install
if %errorlevel% neq 0 (
    echo [ERROR] npm install failed.
    pause
    exit /b 1
)

REM Run tests
echo.
echo [2/3] Running tests...
call npm run test:all
if %errorlevel% neq 0 (
    echo [WARNING] Some tests failed. Continuing anyway...
)

REM Build
echo.
echo [3/3] Building installer...
call npm run tauri build
if %errorlevel% neq 0 (
    echo [ERROR] Build failed.
    pause
    exit /b 1
)

echo.
echo ==========================================
echo   Build completed successfully!
echo   Installer location: src-tauri\target\release\bundle\
echo ==========================================
pause
