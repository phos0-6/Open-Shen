@echo off
title Open-Shen 7.3 Deneme
rem Tries a new server version on a COPY of the from-zero world: data73-sifirdan itself is never
rem opened. The copy is made on the first run; delete data73-deneme to start from a fresh one.
rem The new pack is read from pack\7.3-yeni, so pack\7.3 stays as it is too.
cd /d "%~dp0"

echo ========================================
echo          OPEN-SHEN 7.3 DENEME (KOPYA)
echo ========================================
echo.

where pwsh >nul 2>&1
if errorlevel 1 (
  echo pwsh bulunamadi: PowerShell 7 kurulu olmali.
  pause
  exit /b 1
)

if not exist "pack\7.3-yeni\pack.toml" (
  echo pack\7.3-yeni bulunamadi: once yeni pack'i derleyip oraya kopyala.
  pause
  exit /b 1
)

if exist "data73-deneme\" goto run

echo Hesabin kopyasi olusturulacak. Oyun ve diger sunucu pencereleri KAPALI olmali.
pause
robocopy "data73-sifirdan" "data73-deneme" /E /R:1 /W:1 /NFL /NDL /NJH /NJS
if errorlevel 8 (
  echo Kopyalama basarisiz. data73-deneme klasorunu silip yeniden dene.
  pause
  exit /b 1
)

:run
echo Sunucu baslatiliyor... (log: sunucu73-deneme.log)
echo.

set OPEN_SHEN__SDK__DATABASE__URL=sqlite://data73-deneme/accounts.db
set OPEN_SHEN__DBGATE__DATABASE__URL=sqlite://data73-deneme/region-dev.db
set OPEN_SHEN__RESOURCES__PATH=pack/7.3-yeni
set RUST_LOG=info,open_shen_gate=debug,open_shen_game=debug
pwsh -NoProfile -Command "cargo run -p open-shen --bin open-shen -- --config resources/open-shen-7.3-sifirdan.toml 2>&1 | Tee-Object -FilePath sunucu73-deneme.log"

echo.
echo ========================================
echo Sunucu durduruldu veya hata olustu.
echo ========================================
pause
