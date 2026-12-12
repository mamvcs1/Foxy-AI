# FOXY AI

Cross-platform AI assistant inspired by the visual language and engineering workflow of [X-VPN](https://github.com/mamvcs1/x-vpn).

## Project goals

- One Rust/Dioxus codebase for Windows, Linux, macOS, Android and Apple mobile platforms.
- Preserve the X-VPN visual system: Classic/Teal styles, Dark/Light modes, seven palettes and the reduced-motion-aware 380 ms theme transition.
- AI chat with streaming, conversation history, editable local memory, reference files and JSON import/export.
- Optional online backup through a server-side Supabase integration. No service-role key or private secret is shipped in client builds.
- CI workflows for tests and platform builds, with release publishing kept separate from pull-request validation.

## Compatibility policy

| Platform | Delivery target | Notes |
|---|---|---|
| Windows 10/11 | Native desktop | Primary Windows desktop target. |
| Windows 7 | Web/PWA fallback first | Modern embedded WebView runtimes do not guarantee Windows 7 support. A native Windows 7 package will only be claimed after a real legacy-runtime build and device test. |
| Linux | Native desktop | Build on an older compatible glibc baseline; publish AppImage where practical. |
| macOS Intel + Apple Silicon | Native desktop | Separate architecture builds or universal packaging after validation. |
| Android | APK | Include arm64, x86_64 and legacy 32-bit ARM only where the current Dioxus/NDK dependency graph builds and passes device tests. |
| iOS / iPadOS | Mobile target | Build and signing require Apple tooling; App Store distribution additionally requires Apple Developer account access. |

Compatibility is a test result, not a promise based only on a successful compile. The support matrix will be updated only after runtime tests.

## Development

The project follows the X-VPN pattern: Rust workspace, Dioxus UI, shared assets, platform-specific adapters, GitHub Actions validation on pushes and pull requests, and release jobs gated behind successful tests.

See [docs/PLATFORM_SUPPORT.md](docs/PLATFORM_SUPPORT.md) and [docs/ARCHITECTURE.md](docs/ARCHITECTURE.md).

## Current status

Initial repository scaffold. Chat UI, provider integration, persistent memory, reference-file retrieval, platform adapters and release packaging are staged for implementation. No production API connection or platform release is claimed yet.

## License

MIT. See [LICENSE](LICENSE).
