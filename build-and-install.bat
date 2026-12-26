@echo off
setlocal
cd /d "%~dp0"

echo Building Paleksic Clean...
where cargo >nul 2>&1
if errorlevel 1 (
    echo ERROR: Rust and Cargo are not installed or are not on PATH.
    echo Install Rust from https://rustup.rs/ and run this file again.
    pause
    exit /b 1
)

cargo build --release
if errorlevel 1 (
    echo.
    echo ERROR: The release build failed. Check the Cargo output above.
    pause
    exit /b 1
)

set "MAKENSIS=%ProgramFiles(x86)%\NSIS\makensis.exe"
if exist "%MAKENSIS%" goto package
set "MAKENSIS=%ProgramFiles%\NSIS\makensis.exe"
if exist "%MAKENSIS%" goto package
for /f "delims=" %%I in ('where makensis.exe 2^>nul') do set "MAKENSIS=%%I"
if exist "%MAKENSIS%" goto package

echo.
echo The app built successfully, but NSIS was not found, so no installer was created.
echo Install NSIS from https://nsis.sourceforge.io/Download and run this file again.
echo The executable is at target\release\paleksic-clean.exe
pause
exit /b 1

:package
echo Creating the Windows installer...
"%MAKENSIS%" /NOCD installer\PaleksicClean.nsi
if errorlevel 1 (
    echo.
    echo ERROR: NSIS could not create the installer.
    pause
    exit /b 1
)

echo Starting the Paleksic Clean installer...
start "" "%~dp0installer\Paleksic-Clean-Setup-0.1.0-x64.exe"
exit /b 0
