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
echo NSIS was not found. Installing directly for this Windows user...
set "PROJECT_ROOT=%~dp0"
powershell.exe -NoProfile -ExecutionPolicy Bypass -Command "$ErrorActionPreference = 'Stop'; $source = Join-Path $env:PROJECT_ROOT 'target\release\paleksic-clean.exe'; $install = Join-Path $env:LOCALAPPDATA 'Programs\Paleksic Clean'; if (!(Test-Path -LiteralPath $source)) { throw 'Release executable was not found.' }; New-Item -ItemType Directory -Path $install -Force | Out-Null; $destination = Join-Path $install 'paleksic-clean.exe'; Copy-Item -LiteralPath $source -Destination $destination -Force; try { $shell = New-Object -ComObject WScript.Shell; $startDir = Join-Path $env:APPDATA 'Microsoft\Windows\Start Menu\Programs\Paleksic Clean'; New-Item -ItemType Directory -Path $startDir -Force | Out-Null; $startLink = $shell.CreateShortcut((Join-Path $startDir 'Paleksic Clean.lnk')); $startLink.TargetPath = $destination; $startLink.WorkingDirectory = $install; $startLink.Save(); $desktopLink = $shell.CreateShortcut((Join-Path ([Environment]::GetFolderPath('Desktop')) 'Paleksic Clean.lnk')); $desktopLink.TargetPath = $destination; $desktopLink.WorkingDirectory = $install; $desktopLink.Save() } catch { Write-Warning ('App installed, but shortcuts could not be created: ' + $_.Exception.Message) }; Start-Process -FilePath $destination; Write-Output ('Installed app: ' + $destination)"
if errorlevel 1 (
    echo.
    echo ERROR: The app was built, but direct per-user installation failed.
    pause
    exit /b 1
)
echo Per-user installation complete. Shortcut creation was attempted when Windows allowed it.
exit /b 0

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
