@echo off
where cargo >nul 2>nul
if errorlevel 1 (
  echo Rust is not installed. Get it from https://rustup.rs and run this file again.
  pause
  exit /b 1
)
cargo build --release
if errorlevel 1 (
  echo Build failed.
  pause
  exit /b 1
)
copy /y target\release\SSA-Downloader.exe SSA-Downloader.exe >nul
echo Done: SSA-Downloader.exe is in this folder.
pause
