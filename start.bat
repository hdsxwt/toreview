@echo off
cd /d "%~dp0"
echo ================================
echo   ToReview - Review Planner
echo ================================
echo.
echo Checking dependencies...
if not exist "node_modules\" (
    echo Installing dependencies...
    call npm install
    if errorlevel 1 (
        echo Failed to install dependencies.
        pause
        exit /b 1
    )
)
echo Starting ToReview...
echo.
call npm run dev
pause
