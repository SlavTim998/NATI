@echo off
cd /d "%~dp0"
cargo test --locked || exit /b 1
cargo build --release --locked || exit /b 1
copy /y target\release\nati.exe installer\NATI.exe || exit /b 1
makensis installer\setup.nsi || exit /b 1
