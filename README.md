<div align="center">

<img src="gui/resources/ma-controller.svg" alt="Ma Controller Logo" width="112" height="112" />

# Ma Soundcore Headphones Controller

### **Ma Controller** — Modern Windows Desktop Audio Control Center for Soundcore Headphones & Earbuds

[![Platform](https://img.shields.io/badge/Platform-Windows%20x64-0A1224?style=for-the-badge&logo=windows&logoColor=22D3EE&labelColor=060B16)](https://github.com/martinwassimx/Soundcore-Headphones-Controller/releases)
[![Version](https://img.shields.io/badge/Version-2.13.0-3B82F6?style=for-the-badge&labelColor=060B16)](https://github.com/martinwassimx/Soundcore-Headphones-Controller/releases/tag/v2.13.0)
[![Language](https://img.shields.io/badge/Built%20with-Rust-22D3EE?style=for-the-badge&logo=rust&logoColor=F4F7FF&labelColor=060B16)](https://www.rust-lang.org/)
[![License](https://img.shields.io/badge/License-GPL--3.0--or--later-8B5CF6?style=for-the-badge&labelColor=060B16)](LICENSE.txt)

[Download Windows Installer (v2.13.0)](https://github.com/martinwassimx/Soundcore-Headphones-Controller/releases/download/v2.13.0/Ma-Soundcore-Headphones-Controller-Setup-2.13.0.exe) · [Supported Devices](#supported-soundcore-devices) · [EQ Sharing (`MAEQ`)](#eq-sharing-with-maeq-codes) · [Documentation](#documentation-index)

</div>

---

## Overview

**Ma Soundcore Headphones Controller** (**Ma Controller**) is a native, open-source Windows desktop application built in Rust for controlling Soundcore headphones, earbuds, open-ear audio wearables, and portable speakers over Bluetooth Classic RFCOMM—with zero cloud account or internet connection required.

Designed for speed, clean studio aesthetics, and full English & Arabic RTL support, Ma Controller is developed and maintained for Windows by **Martin**.

---

## Key Features

- **Featured Device Dashboard**: Midnight-navy and electric-blue desktop experience with a spotlight showcase for your primary paired headphones and quick-access device cards.
- **Authentic Product Catalog**: Transparent-background studio photography across all **41 supported Soundcore hardware models**, organized with live search and category filter chips (`Over-Ear`, `Earbuds`, `Open-Ear`, `Speakers`, `Sleep`).
- **Audio-Studio Equalizer**: Smooth Catmull-Rom spline frequency response graph with gradient fill, 60fps interpolated curve transitions, vertical studio faders, fine-step controls, and `0.0 dB` flat reset.
- **Interactive Sound Modes**: Tactile mode selector tiles for Noise Cancellation, Transparency, Normal, and device-specific modes—strictly filtered to each model's real capabilities.
- **Instant EQ Sharing (`MAEQ` Codes)**: Copy your live equalizer curve (including unsaved tweaks) as a compact, checksum-verified `MAEQ-...` clipboard code, then paste, preview, validate compatibility, and apply on any installation.
- **Custom Profiles & Quick Presets**: Save reusable custom EQ curves and one-click multi-setting Quick Presets locally in SQLite (`%APPDATA%\openscq30\database.sqlite`).
- **Complete Arabic (`العربية`) & Multilingual Support**: 20 GUI languages with instant live switching (no restart required), bundled `NotoSansArabic.ttf` font, and real Right-to-Left (RTL) layout mirroring.
- **Native Windows GUI Experience**: Launches with the `WINDOWS_GUI` subsystem (no unwanted console window), persistent file logging (`%APPDATA%\openscq30\openscq30-gui.log`), and an Inno Setup installer with English & Arabic setup wizards.

---

## Application Screenshots

> Capture status: Stale pre-redesign screenshots have been removed. See [screenshots/README.md](screenshots/README.md) for the list of interactive Windows desktop captures (`dashboard.png`, `device-selection.png`, `control-center.png`, `equalizer.png`, `eq-sharing.png`, `arabic-rtl.png`) pending capture from a live desktop session.

---

## Equalizer & MAEQ Sharing

### Studio Equalizer
- Live Catmull-Rom frequency response visualization (`EqualizerLine`) with glowing band nodes and dB/Hz reference gridlines.
- Vertical fader channels with color-coded boost/cut dB badges and `-` / `+` fine-step buttons.
- Works seamlessly alongside built-in Soundcore presets, custom saved profiles, and Quick Presets.

### EQ Sharing with `MAEQ` Codes
Share equalizer curves in seconds without exporting files or sharing databases:

```text
Copy Current EQ  ──▶  MAEQ-<base64url>-<CRC32>  ──▶  Paste & Validate  ──▶  Preview Curve  ──▶  Apply to Headphones
```

- **Versioned & Self-Contained**: Encodes format version (`v1`), decimal precision, dB bounds, band count, band frequencies (`Hz`), and band dB values.
- **Corruption & Compatibility Protection**: Verifies CRC32 integrity before decoding and checks band count, frequencies, and dB range against the connected headphone model before applying.
- **Live & Private**: Captures unsaved live slider changes without requiring saving a profile first, and contains zero Bluetooth MAC addresses or personal data.

---

## Multilingual & Arabic RTL Support

Ma Controller supports **20 GUI languages** with 100% key coverage verified by automated tests:

- **Instant Language Switching**: Change **Preferred Language** in Settings (`⚙`) to switch between **English**, **العربية (Arabic)**, and 18 other locales immediately without restarting.
- **True Arabic RTL Interface**: Mirrors headers, navigation icons, device showcases, badges, sound mode tiles, and EQ sharing cards right-to-left when Arabic (`ar`), Egyptian Arabic (`arz`), or Hebrew (`he`) is active.
- **Bundled Arabic Typography**: Embeds SIL OFL 1.1 `NotoSansArabic.ttf` at startup for crisp connected Arabic letter shaping across Windows systems.

---

## Supported Soundcore Devices

All **41 hardware models** feature authentic transparent-background product imagery in the in-app catalog (see [docs/product-images.md](docs/product-images.md)):

| Model | Device Name | Category |
| --- | --- | --- |
| `A3004` | Soundcore Q20I | Over-Ear Headphones |
| `A3005` | Soundcore Q11i | Over-Ear Headphones |
| `A3027` | Soundcore Life Q35 | Over-Ear Headphones |
| `A3028` | Soundcore Q30 / Life Q30 | Over-Ear Headphones |
| `A3029` | Soundcore Life Tune | Over-Ear Headphones |
| `A3030` | Soundcore Life Tune Pro | Over-Ear Headphones |
| `A3031` | Soundcore Vortex | Over-Ear Headphones |
| `A3033` | Soundcore Life 2 Neo | Over-Ear Headphones |
| `A3035` | Soundcore Space One | Over-Ear Headphones |
| `A3040` | Soundcore Space Q45 | Over-Ear Headphones |
| `A3062` | Soundcore Space One Pro | Over-Ear Headphones |
| `A3116` | Soundcore Motion+ | Portable Speaker |
| `A3330` | Soundcore C30i | Open-Ear Audio |
| `A3388` | Soundcore AeroClip | Open-Ear Audio |
| `A3876` | Soundcore V20i | Open-Ear Audio |
| `A3909` | Soundcore Liberty 2 Pro | True Wireless Earbuds |
| `A3926` | Soundcore Life Dot 2S | True Wireless Earbuds |
| `A3930` | Soundcore Liberty 2 Pro+ | True Wireless Earbuds |
| `A3931` | Soundcore Life Dot 2 NC | True Wireless Earbuds |
| `A3933` | Soundcore Life Note 3 | True Wireless Earbuds |
| `A3935` | Soundcore Life A2 NC | True Wireless Earbuds |
| `A3936` | Soundcore Space A40 | True Wireless Earbuds |
| `A3939` | Soundcore Life P3 | True Wireless Earbuds |
| `A3944` | Soundcore Life P2 Mini | True Wireless Earbuds |
| `A3945` | Soundcore Life Note 3S | True Wireless Earbuds |
| `A3947` | Soundcore Liberty 4 NC | True Wireless Earbuds |
| `A3948` | Soundcore A20i | True Wireless Earbuds |
| `A3949` | Soundcore P20i / P25i / R50i | True Wireless Earbuds |
| `A3951` | Soundcore Liberty Air 2 Pro | True Wireless Earbuds |
| `A3952` | Soundcore Liberty 3 Pro | True Wireless Earbuds |
| `A3953` | Soundcore Liberty 4 | True Wireless Earbuds |
| `A3954` | Soundcore Liberty 4 Pro | True Wireless Earbuds |
| `A3955` | Soundcore P40i | True Wireless Earbuds |
| `A3957` | Soundcore Liberty 5 | True Wireless Earbuds |
| `A3959` | Soundcore P30i / R50i NC | True Wireless Earbuds |
| `A3968` | Soundcore Sport X20 | True Wireless Earbuds |
| `D1101` | Soundcore C50i | Open-Ear Audio |
| `D1202` | Soundcore P31i | True Wireless Earbuds |
| `D1202C` | Soundcore R60i NC | True Wireless Earbuds |
| `D1301` | Soundcore Sleep A30 | Sleep Earbuds |
| `D1402` | Soundcore Space 2 | Over-Ear Headphones |

---

## Installation (Windows)

### Requirements
- **OS**: Windows 10 / Windows 11 (64-bit `x64`)
- **Hardware**: Bluetooth adapter with headphones paired in Windows Bluetooth Settings

### Using the Windows Installer
1. Download **`Ma-Soundcore-Headphones-Controller-Setup-2.13.0.exe`** from the [GitHub Releases](https://github.com/martinwassimx/Soundcore-Headphones-Controller/releases) page.
2. Run the installer (choose **English** or **Arabic**) and follow the setup wizard.
   - Default install directory: `C:\Program Files\Ma Soundcore Headphones Controller`
   - Start Menu & optional Desktop shortcut: **Ma Controller**
3. Launch **Ma Controller** from the Start Menu or Desktop shortcut.

---

## Usage Guide

1. **Pair in Windows First**: Pair and connect your Soundcore headphones in **Windows Settings → Bluetooth & devices**.
2. **Add Device**: Click **Add Device** in Ma Controller, filter or search for your model, and select your Bluetooth device (or toggle **Demo Mode** to explore without hardware).
3. **Control Your Audio**:
   - **Sound Modes**: Switch Noise Cancellation, Transparency, or Normal modes.
   - **Equalizer**: Adjust vertical band faders, reset to `0.0 dB`, or pick/save custom profiles.
   - **EQ Sharing**: Copy your live EQ as a `MAEQ-...` code or paste & preview a shared code before applying.
   - **Quick Presets**: Create one-click multi-setting presets.
4. **Language & Theme**: Open **Settings (`⚙`)** in the header to switch language (`English`, `العربية`, etc.) or theme (`Dark` / `Light`) live.

---

## Build from Source

See [docs/build-windows.md](docs/build-windows.md) for full Windows build and Inno Setup packaging instructions.

```powershell
# Run formatting, tests, and clippy checks
cargo fmt --all -- --check
cargo test --workspace --locked
cargo clippy --workspace --all-targets --locked

# Build release GUI executable
cargo build --package openscq30-gui --release --locked
```

---

## Troubleshooting & FAQ

- **My headphones aren't listed or won't connect**: See [docs/bluetooth-troubleshooting.md](docs/bluetooth-troubleshooting.md). Ensure the device is already paired in Windows Bluetooth Settings and not exclusively held by another app.
- **Where are my settings, profiles, and logs stored?**
  - Database (paired devices, custom EQ profiles, Quick Presets): `%APPDATA%\openscq30\database.sqlite`
  - GUI preferences (language, theme): `%APPDATA%\openscq30\openscq30-gui-config.toml`
  - Diagnostic log file: `%APPDATA%\openscq30\openscq30-gui.log`
- **Can I test the UI without physical headphones?** Yes—enable **Demo Mode** during **Add Device → Select Device** to inspect controls safely.

---

## Documentation Index

- [Windows Build Guide](docs/build-windows.md)
- [Architecture Overview](docs/architecture.md)
- [Bluetooth Troubleshooting](docs/bluetooth-troubleshooting.md)
- [Product Image Asset Status](docs/product-images.md)
- [Developer & Reverse-Engineering Guide](docs/development.md)
- [Request Support for a New Soundcore Device](docs/request-soundcore-device.md)
- [Screenshot Capture Checklist](screenshots/README.md)

---

## Contributing

Contributions are welcome! Please review [docs/architecture.md](docs/architecture.md) and [docs/development.md](docs/development.md), and ensure `cargo fmt --all -- --check`, `cargo test --workspace --locked`, and `cargo clippy --workspace --all-targets --locked` pass before submitting changes.

---

## License & Legal Notices

- **License**: [GPL-3.0-or-later](LICENSE.txt)
- **Maintainer**: **Martin** ([martinwassimx/Soundcore-Headphones-Controller](https://github.com/martinwassimx/Soundcore-Headphones-Controller))
- **Notices**: See [NOTICE.md](NOTICE.md) for copyright notices and legal attributions.
