<p align="center">
  <img src="assets/banner.jpg" alt="Paleksić Clean — Clean Your Setup" width="100%">
</p>

# Paleksić Clean

**Clean Your Setup** is a focused Windows utility for cleaning a keyboard and mouse without unplugging either device. Choose what to block, set a timer, and the app restores input automatically when the session ends.

## Features

- Temporarily block the keyboard, mouse, or both.
- Choose a cleaning session from 1 to 30 minutes.
- Optional end chime.
- Automatic input restoration when the timer expires.
- Emergency stop: **Ctrl + Alt + F12**.
- No account, network access, telemetry, or saved personal data.

## Install

Download the latest **Paleksić Clean Setup** installer from [Releases](https://github.com/velimirpaleksic/Clean-Your-Setup/releases). The app is built for Windows 10 and Windows 11, 64-bit.

## Use

1. Open Paleksić Clean.
2. Select **Tastatura**, **Miš**, or both.
3. Choose the duration and whether to play the end chime.
4. Select **Započni čišćenje**, then wipe your devices.
5. Wait for the timer or press **Ctrl + Alt + F12** to restore input immediately.

Keep the emergency shortcut in mind before starting a session. The app also restores input as soon as the timer finishes.

## Build from source

Install the [Rust stable toolchain](https://rustup.rs/) and build on Windows:

```powershell
cargo build --release
```

The executable is written to `target/release/paleksic-clean.exe`.

## Brand

- Product system ID: `clean`
- Full name: **Paleksić Clean**
- Short name: **Clean**
- Symbol: keyboard with the Paleksić crimson dot
- Palette: `#0B0B0B`, `#141414`, `#1D1D1D`, `#2A2A2A`, `#F2F2F2`
- Fonts: Manrope for headings; Inter for interface text

The crimson `#981B1E` is reserved for the brand dot. Status colors are used only for status text. The banner, font files, and the generated completion chime are included in `assets/`.

## Platform and safety

Input blocking uses Windows low-level keyboard and mouse hooks. The app requests no administrator privileges. It does not alter system settings or install a driver. If Windows refuses to install a hook, the session will not begin and the app will show an error.

## License

Commercial distribution terms: **[DOPUNITI: vlasnik licence, prava distribucije i uslovi korišćenja]**.


