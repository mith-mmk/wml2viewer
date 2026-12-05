# wml2viewer 0.1.0

A lightweight native image viewer built with `egui` and `wml2`.

- This is a major update of WML21 (essentially a completely new implementation)
- Currently tested on Windows 11 (64-bit), Ubuntu 24.04, and Android 10+ (Pixel 6a x86_64 emulator)
- This is a preview version, and specifications may change at a later date.

## Main Features

- Native support for jpeg/webp/bmp/tiff/png/gif/mag/maki/pi/pic
- Optional native AVIF support with the `avif` Cargo feature
- Native support for Animation GIF/PNG/Webp
- Native JPEG XL still-image and bounded RGB/XYB/SDR Gray animation decoding with sRGB colour management (WML2 0.0.44)
- EXIF Orientation rotation and reflection for images and thumbnails using the native decoder
- Direct browsing of zip files
- Plugin support: susie64 plugin(windows) / OS decoders(windows) / ffmpeg
- Per-format preferred decoder settings with automatic fallback to the legacy decode order
- Browsing via listed files (.wmltxt)
- Manga mode
- English/Japanese support (font required)
- Android uses the system CJK font for Japanese, Chinese, and Korean names
- Smooth image browsing with multi-worker architecture
- OS integration features (Windows)

## Launch

wml2viewer

Command Line

```bash
wml2viewer Normal launch
wml2viewer [path] Launch with specified image
wml2viewer --config <path> [path] Launch with custom config file
wml2viewer --clean system Reset configuration
```

### Android 10+

Android 0.0.30 is a mobile-first Jetpack Compose application. It accesses selected folders directly through the Storage Access Framework, supports SMB2/3 sources, uses a dedicated 3×3 touch map and phone/tablet layouts, and keeps the desktop UI and `config.toml` unchanged. Passwords are encrypted with an Android Keystore key and are never passed to Rust.

Build prerequisites are JDK 17, Android SDK 36, NDK r27c (`27.2.12479018`), the Rust Android targets, and `cargo-ndk`. The repository includes the Gradle 9.1.0 Wrapper and uses AGP 9.0.1.

```powershell
rustup target add aarch64-linux-android x86_64-linux-android
cargo install cargo-ndk --version 4.1.2 --locked
Push-Location android
.\gradlew.bat assembleDebug
.\gradlew.bat installDebug
Pop-Location
```

On Linux and macOS, run `cd android && bash ./gradlew assembleDebug` from the repository root. To run from Android Studio, open the `android` directory as a project, select a device, and run the `app` configuration.

The debug APK is written to `android/app/build/outputs/apk/debug/app-debug.apk` and includes `x86_64` plus `arm64-v8a`. Unsigned arm64 release outputs are `android/app/build/outputs/apk/release/app-release-unsigned.apk` and `android/app/build/outputs/bundle/release/app-release.aab`. Production signing and publication remain separate approval-gated work.

The Android app uses `MobileConfigV1` Proto DataStore rather than desktop `config.toml`. Long transfers are journaled in Room and run through foreground WorkManager. Files selected from SAF or SMB are materialized on demand into a temporary bounded LRU only when the Rust codec/archive core needs a local seekable item. See [Android architecture](docs/android-v2.md) and the [future iOS/iPadOS contract](docs/ios-platform-contract.md).

The Rust JNI bridge returns explicitly owned image, archive, and encoded-byte handles. Animated GIF/APNG/WebP decoding exposes composited frame count, loop count, duration, and independently releasable frame buffers so Compose can schedule playback without retaining a Rust borrow. The same byte-handle contract returns bounded PNG/JPEG/WebP output when Android routes RGBA encoding through the internal codec. Android spread, navigation-anchor, and prefetch planning is also delegated to `wml2viewer-core` through a stateless, versioned JNI result parsed by the typed Kotlin `NativeReadingPlanner`.

## Help

https://mith-mmk.github.io/wml2/help.html

## Configuration

Configuration is stored in OS-specific directories:

- Windows: %USERAPP%\mith-mmk\wml2\config\config.toml
- Linux: ~/.wml2/config/config.toml

###Example workaround for large / network ZIP:

```toml
[runtime.workaround.archive.zip]
threshold_mb = 256
local_cache = false

[filesystem.thumbnail]
suppress_large_files = true

[resources]
font_paths = ["C:/Windows/Fonts/NotoSansJP-Regular.otf"]
```

## Notes

- Low-I/O workaround is enabled for large or network-based ZIP files.
- Windows: file association can be managed via `Settings -> System`
- `ffmpeg` decoding is currently done via external `ffmpeg.exe`
- `susie64` (Windows only) supports only image plugin decoding
- system plugin:
  - Windows: WIC decode implemented
  - macOS: planned
- Enabling providers allows formats like `avif` and `jp2` to be handled
- The built-in AVIF decoder is opt-in for the PC build: `cargo run --features avif`

# update log

- 2026-04-17 0.0.14 preview3 released
- 2026-04-25 0.0.15 preview4 released, right click menu added, key bidings added, and some bugs fixed.
- 2026-05-17 0.0.16 preview4 released, adjusted the UI.
- 2026-05-31 0.0.17 beta1 released, add LZH support, images draw effects
- 2026-07-18 0.0.18 released, macOS build and Android build added
- 2026-08-11 0.0.19 prepared, Android rebuilt with Compose, direct SAF/SMB providers, secure credentials, mobile UI/config, and OS codec routing
- 2026-08-16 0.0.20 released, Android and iOS mobile viewers, CI action updates, and generated release notes
- 2026-08-30 0.0.21 released, optional native AVIF decoding and CI action updates
- 2026-10-04 0.0.22 released, desktop UI updates, synchronized filer/navigation, image transitions, recursive manga navigation, and preload/animation fixes
- 2026-10-10 0.0.23 released, upgraded to crates.io WML2 0.0.33 while preserving bounded and cancellable animation decoding
- 2026-10-18 0.0.24 released, added EXIF Orientation support and accelerated image navigation in large SMB folders
- 2026-10-23: 0.0.25, adopt WML2 0.0.39 JPEG/EXIF fixes and preserve original decoder errors
- 2026-10-24: 0.0.26, add per-format preferred decoders with safe fallback and single-read built-in decoding
- 2026-10-30: 0.0.27, add colour-managed JPEG XL decoding, correct orientation and MKI plugin routing
- 2026-11-11: 0.0.28 prepared, align WML2 0.0.44 and bin-rs 0.0.11, add bounded JPEG XL animation decoding and cancellation coverage
- 2026-11-11: 0.0.29 prepared, align WML2 0.0.45, bin-rs 0.1.0, WebP 0.5.0, AVIF 0.3.0 and ICC 0.0.8 without changing the display pipeline
- 2026-11-14: 0.0.30 prepared, update to WML2 0.0.47 / icc-profile 0.1.0 and show retained decoder color outcomes, source ICC metadata and warnings.
- 2026-12-05: 0.1.0 prepared, upgrade to WML2 0.1.0 / icc-profile 0.1.1 (supporting >4M-pixel and associated/subsampled-alpha JPEG XL), fix load-failure path sync and alert wrapping, and clear Rust compiler warnings.

The orientation-applied metadata handling retains the JPEG XL orientation contract introduced with WML2 0.0.40.
