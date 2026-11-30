@echo off
chcp 65001 >nul
cd /d "%~dp0"
set JAVA_HOME=F:\NOT GAME\programming\Android\jdk17
set ANDROID_HOME=F:\NOT GAME\programming\Android\sdk
set NDK_HOME=F:\NOT GAME\programming\Android\sdk\ndk\27.2.12479018
set ANDROID_NDK_HOME=%NDK_HOME%
set PATH=%JAVA_HOME%\bin;%ANDROID_HOME%\platform-tools;%PATH%
if exist "src\main.rs" del "src\main.rs"
echo [1/3] ?? Rust ...
cargo build --release --target aarch64-linux-android || goto :err
echo [2/3] ?? APK ...
powershell -NoProfile -ExecutionPolicy Bypass -File "pack.ps1" || goto :err
echo [3/3] ???APK ? dist\????-v0.3.0-arm64.apk
pause
exit /b 0
:err
echo ?????????????
pause
