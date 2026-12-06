# Soundcore-Headphones-Controller Architecture

Soundcore-Headphones-Controller (originally forked from OpenSCQ30) is structured around a shared, UI-agnostic Rust core library (`openscq30-lib`) consumed by three frontends: Desktop GUI (`openscq30-gui`), CLI (`openscq30-cli`), and Android (`openscq30-android` via UniFFI).

## Workspace Crates

| Crate | Purpose |
| :--- | :--- |
| `lib` (`openscq30-lib`) | Core session API, RFCOMM backends, Soundcore protocol engine, SQLite storage |
| `lib-has` | `Has<T>` / `MaybeHas<T>` traits for generic device state composition |
| `lib-macros` | `#[derive(Has)]` and `#[derive(MigrationSteps)]` proc macros |
| `i18n` / `i18n-macros` | `Translate` trait and `#[derive(Translate)]` macro using Fluent (`i18n-embed`) |
| `cli` (`openscq30-cli`) | `clap`-based CLI with table/JSON output and shell completions |
| `gui` (`openscq30-gui`) | Desktop GUI built on `libcosmic` (Iced) |
| `android` (`openscq30-android`) | `cdylib` exposing `openscq30-lib` to Kotlin via `uniffi` |
| `uniffi-bindgen` | Generates Kotlin UniFFI bindings from `openscq30-android` |

## Core Abstractions (`lib/src/api/`)

- **`OpenSCQ30Session`**: Owns `Arc<OpenSCQ30Database>`, pairs MAC addresses with `DeviceModel`s, lists connectable or demo devices, and creates `OpenSCQ30Device` connections.
- **`OpenSCQ30Device` & `Setting` Schema**: Devices expose ordered `CategoryId`s, `SettingId`s, and `Setting` variants (`Toggle`, `I32Range`, `Select`, `OptionalSelect`, `ModifiableSelect`, `MultiSelect`, `Equalizer`, `PresetEqualizerProfileSelect`, `Information`, `ImportString`, `HueColorPicker`, `Action`, `TimeOfDay`). Frontends render dynamically from this schema.
- **`SettingId` Compatibility**: `SettingId` is append-only so saved Quick Presets remain compatible across versions.

## Soundcore Protocol & Backends (`lib/src/`)

- **Protocol (`devices/soundcore/common/`)**: `PacketIOController` frames and parses RFCOMM packets with `nom`, matches request/response commands via `MultiQueue`, and forwards unsolicited device notifications. Devices are composed declaratively using `soundcore_device!` and reusable feature modules in `common/modules/`, which also generate `DemoConnectionRegistry` support.
- **RFCOMM Backends (`connection_backend/`)**: Abstracted behind `RfcommBackend` and `RfcommConnection` (`bluer` on Linux, WinRT + WinSock fallback on Windows, `objc2-io-bluetooth` on macOS, Kotlin callbacks via UniFFI on Android, and `MockRfcommBackend` for tests).
- **Persistence (`storage/`)**: `OpenSCQ30Database` runs `rusqlite` on a dedicated background thread behind `mpsc`/`oneshot` channels (`paired_device`, `quick_preset`, `equalizer_profile`).
