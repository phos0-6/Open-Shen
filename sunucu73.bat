@echo off
title Open-Shen 7.3 Server
rem Starts the 7.3 server from the repository root and logs to sunucu73.log (PowerShell 7).
cd /d "%~dp0"

echo ========================================
echo          OPEN-SHEN 7.3 SERVER
echo ========================================
echo.

where pwsh >nul 2>&1
if errorlevel 1 (
  echo pwsh bulunamadi: PowerShell 7 kurulu olmali.
  pause
  exit /b 1
)

echo Sunucu baslatiliyor... (log: sunucu73.log)
echo.

set RUST_LOG=info,open_shen_gate=debug,open_shen_game=debug
pwsh -NoProfile -Command "cargo run -p open-shen --bin open-shen -- --config resources/open-shen-7.3.toml 2>&1 | Tee-Object -FilePath sunucu73.log"

echo.
echo ========================================
echo Sunucu durduruldu veya hata olustu.
echo ========================================
pause
