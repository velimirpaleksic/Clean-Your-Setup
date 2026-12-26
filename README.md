# Paleksić Clean


**Clean Your Setup** is a Windows utility for wiping a keyboard and mouse without unplugging them. Select the devices, choose a timer, and the app restores input automatically when the session ends.

[Download the Windows installer](https://github.com/velimirpaleksic/Clean-Your-Setup/releases/tag/v0.1.0) · [View all releases](https://github.com/velimirpaleksic/Clean-Your-Setup/releases) · [Report an issue](https://github.com/velimirpaleksic/Clean-Your-Setup/issues/new)

## What it does

- Blocks the **keyboard**, **mouse**, or both while you clean.
- Offers seven session lengths: **1, 3, 5, 10, 15, 20, or 30 minutes**.
- Plays an optional three-note completion chime when the timer ends.
- Restores input automatically when the session finishes.
- Provides two emergency stops: hold **Esc** and click the left mouse button, or press **Ctrl + Alt + F12**.
- Installs per user and does not require administrator privileges.

The app does not collect or send data. Its runtime does not use the network, save personal information, change Windows settings, or install a driver.

## Install

1. Download **Paleksic-Clean-Setup-0.1.0-x64.exe** from the [v0.1.0 release](https://github.com/velimirpaleksic/Clean-Your-Setup/releases/tag/v0.1.0).
2. Run the installer. It installs under `%LOCALAPPDATA%\Programs\Paleksić Clean`.
3. Open **Paleksić Clean** from the Start menu or desktop shortcut.

The installer includes an uninstaller and adds shortcuts to the Start menu and desktop.

## Use

1. Select the **keyboard**, **mouse**, or both.
2. Select a duration.
3. Turn the end chime on or off.
4. Select **Start cleaning** and wipe the selected devices.
5. Wait for the timer, or hold **Esc** and click the left mouse button to stop early. **Ctrl + Alt + F12** is also available.

The app stays above other windows during cleaning. Both emergency stop methods stay visible, and input returns automatically at the end.

## Compatibility

- Windows 10 or Windows 11
- 64-bit Windows
- Keyboard and mouse hooks must be available to the current Windows session

If Windows cannot install either input hook, the app reports the error and does not start the session. No administrator elevation is requested.

## Build from source

Install the [Rust stable toolchain](https://rustup.rs/), then run these commands from the repository root on Windows:

```powershell
cargo build --release
```

The executable is written to `target/release/paleksic-clean.exe`. GitHub Actions builds the executable, creates the NSIS installer, and publishes it to GitHub Releases when `main` changes.

On Windows, run `build-and-install.bat` from the project folder to build and install the app. Rust is required. If NSIS is installed, the script creates and opens the setup installer; otherwise it installs the executable for the current user and tries to create Start menu and desktop shortcuts.

## Project contents

| Path | Contents |
| --- | --- |
| `src/main.rs` | Application UI, timer, input hooks, and completion sound |
| `assets/icon.svg` | Product icon source |
| `assets/fonts/` | Manrope and Inter font files with their OFL notices |
| `assets/cleaning-finished.wav` | Completion chime |
| `installer/PaleksicClean.nsi` | Per-user Windows installer and uninstaller |
| `.github/workflows/` | Windows build and release workflows |

## Brand

- Product system ID: `clean`
- Product name: **Paleksić Clean**; short name: **Clean**
- Symbol: keyboard with the Paleksić crimson dot
- UI palette: `#0B0B0B`, `#141414`, `#1D1D1D`, `#2A2A2A`, `#F2F2F2`
- Typography: Manrope for headings; Inter for interface text
- Crimson `#981B1E` is reserved for the product mark

## Development and AI documentation

- [AGENTS.md](AGENTS.md) — repository instructions for coding agents.
- [Project context](docs/PROJECT_CONTEXT.md) — purpose, constraints, current behavior and file map.
- [Architecture](docs/ARCHITECTURE.md) — application state, Windows hooks and emergency-stop flow.
- [Build and release](docs/BUILD_AND_RELEASE.md) — local build, installer and GitHub Actions behavior.

## License

The application source code is available under the [MIT License](LICENSE), which permits commercial use, modification, and distribution subject to the license terms. The bundled Manrope and Inter fonts are separately licensed under the SIL Open Font License; their notices are in `assets/fonts/`.


