# Platform support and compatibility

| Platform | Planned runtime | Release gate |
|---|---|---|
| Windows 10/11 | Dioxus desktop | Build + clean-machine smoke test |
| Windows 7 | Browser/PWA compatibility route | Test with a supported legacy browser on a real Windows 7 VM/device; native packaging is not promised yet |
| Linux | Dioxus desktop | Build on the oldest supported glibc baseline + AppImage smoke test |
| macOS Intel / Apple Silicon | Dioxus desktop | Build and launch on both architectures |
| Android | Dioxus mobile | APK install + launch on API/ABI test devices |
| iOS / iPadOS | Dioxus mobile | Xcode build + simulator/device smoke test; signing for distribution is separate |

## Constraints

- Dioxus desktop uses a platform webview. Current WebView2 deployments are not a reliable Windows 7 target. Keep the web/PWA route available for legacy Windows rather than falsely labeling a modern desktop bundle as Windows 7 compatible.
- Android support depends on Android API level and CPU ABI. The X-VPN workflow explicitly handles arm64, x86_64 and legacy armv7; FOXY AI will publish an ABI only after its own dependency graph passes the same checks.
- iOS builds require macOS + Xcode. App Store distribution requires signing/provisioning and an Apple Developer account; unsigned CI artifacts are not App Store releases.
- macOS support must cover Intel and Apple Silicon separately until universal packaging is validated.
- Reduced-motion preferences and safe-area insets are part of the shared UI baseline.

A successful compile is not proof of compatibility. A platform is marked supported only after the release artifact launches and basic chat, persistence and theme flows pass on a real device or VM.
