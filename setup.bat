@echo off
echo ====================================
echo Full Web Shot - Setup
echo ====================================
echo.

echo [1/3] Installing Playwright...
pip install playwright
if %errorlevel% neq 0 (
    echo.
    echo Error: Failed to install Playwright!
    echo Please make sure Python and pip are installed.
    pause
    exit /b 1
)

echo.
echo [2/3] Installing Chromium browser...
python -m playwright install chromium
if %errorlevel% neq 0 (
    echo.
    echo Warning: Failed to install Chromium browser
    echo You may need to run this manually: python -m playwright install chromium
)

echo.
echo [3/3] Testing installation...
python full_web_shot.py

echo.
echo ====================================
echo Setup Complete!
echo ====================================
echo.
echo Usage:
echo   python full_web_shot.py https://example.com
echo   OR
echo   run.bat https://example.com
echo.
pause
