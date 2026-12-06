# Bluetooth Troubleshooting

Soundcore-Headphones-Controller communicates with Soundcore devices over Bluetooth Classic RFCOMM. Before connecting in Soundcore-Headphones-Controller, the device must be paired with your operating system.

## General Checks

1. **System Pairing First**: Pairing inside Soundcore-Headphones-Controller associates a Bluetooth MAC address with a `DeviceModel` in the application database. Your headphones/earbuds must already be paired (and on Linux/Windows, connected) in your OS Bluetooth settings.
2. **Close the Official Soundcore App**: Most Soundcore devices only allow one active RFCOMM control connection at a time.
3. **Demo Mode**: If you want to test settings without hardware, enable **Demo Mode** when adding a device (or pass `--demo` to `openscq30 paired-devices add`).

## Platform-Specific Notes

### Linux (BlueZ / `bluer`)
- Soundcore-Headphones-Controller lists devices currently connected to a BlueZ adapter (`is_connected()`).
- Ensure the `bluetooth` service (`bluetoothd`) is running and your user has permission to access BlueZ over D-Bus.

### Windows (WinRT / WinSock)
- Soundcore-Headphones-Controller tries WinRT `RfcommDeviceService` first and automatically falls back to WinSock RFCOMM if the RFCOMM service is not found.
- If you experience connection issues with WinRT, you can force the WinSock backend by setting the environment variable `OPENSCQ30_FORCE_WINSOCK=1` before launching `openscq30` or `openscq30-gui`.

### macOS (Beta / `IOBluetooth`)
- macOS support is currently in Beta.
- If an RFCOMM channel stalls in a "not open" state, `MacosRfcommBackend` automatically cycles the baseband connection once and retries, which may cause a brief disconnect/reconnect chime.

### Android
- **Android 12+ (API 31+)**: Requires **Nearby devices** (`BLUETOOTH_CONNECT`) runtime permission.
- **Android 10–11 (API 29–30)**: Requires `ACCESS_FINE_LOCATION` runtime permission for Bluetooth device access.
- **Notifications**: Requires `POST_NOTIFICATIONS` on Android 13+ for the persistent status notification.
- If Bluetooth is turned off or permissions are denied, enable Bluetooth / grant permissions in Android Settings and retry.

## Capturing Logs for Bug Reports

- **Desktop / CLI**: Set `RUST_LOG=debug` (or pass `-vvv` to `openscq30`) to inspect RFCOMM and packet logs.
- **Android**: See [capture-bluetooth-logs.md](capture-bluetooth-logs.md) for capturing Bluetooth HCI snoop logs.
