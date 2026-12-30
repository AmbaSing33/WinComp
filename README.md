
# WinComp

WinComp is an Android ARM64 Windows compatibility launcher.

## Project Goals

- Lightweight Android launcher.
- Keep the UI independent from the compatibility runtime.
- Initialize heavy runtime components only when a game is launched.
- Use Proton and FEXCore as the planned compatibility stack.
- Support ARM64 Android devices.

## Current Status

### Implemented
- Rust workspace.
- Android NativeActivity configuration.
- Egui launcher interface.
- Android ARM64 APK build workflow.
- GitHub Actions artifact output.

### Not Implemented Yet
- Proton integration.
- FEXCore integration.
- Windows game prefix management.
- Wine configuration.
- DXVK and graphics translation.
- Game installation and library management.
- Runtime process management.
- Per-game configuration.

## Build

The Android build uses:

- Rust stable (Rust 1.95.0 or newer).
- Android SDK.
- Android NDK.
- cargo-apk2 1.7.0.

Build command:

```bash
cargo apk2 build \
  --package wincomp-ui \
  --target aarch64-linux-android \
  --lib \
  --release
```

The APK is generated in:

```text
target/release/apk/
```

## Architecture

The launcher UI and compatibility runtime are intended to remain separate.

The runtime must not initialize while the launcher is idle.

## License

MIT
