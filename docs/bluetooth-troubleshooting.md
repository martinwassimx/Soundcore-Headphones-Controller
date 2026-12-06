# Bluetooth Troubleshooting

Ma Soundcore Headphones Controller (**Ma Controller**) communicates with Soundcore devices over Bluetooth Classic RFCOMM. Before connecting in Ma Controller, the device must be paired with your operating system.

## General Checks

1. **System Pairing First**: Pairing inside Ma Controller associates a Bluetooth MAC address with a `DeviceModel` in the application database. Your headphones/earbuds must already be paired and connected in Windows Bluetooth settings.
2. **Close the Official Soundcore App**: Most Soundcore devices only allow one active RFCOMM control connection at a time.
3. **Demo Mode**: If you want to test settings without hardware, enable **Demo Mode** when adding a device (or pass `--demo` to `openscq30 paired-devices add`).

## Windows Bluetooth Notes (WinRT / WinSock)

- Ma Controller tries WinRT `RfcommDeviceService` first and automatically falls back to WinSock RFCOMM if the RFCOMM service is not found.
- If you experience connection issues with WinRT, you can force the WinSock backend by setting the environment variable `OPENSCQ30_FORCE_WINSOCK=1` before launching `openscq30` or `openscq30-gui`.

## Capturing Logs for Bug Reports

- **Desktop / CLI**: Set `RUST_LOG=debug` (or pass `-vvv` to `openscq30`) to inspect RFCOMM and packet logs.
