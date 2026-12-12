# FOXY AI PWA

The first delivery target for FOXY AI is an installable Progressive Web App (PWA). The web client is built with Dioxus 0.7 and WebAssembly.

## Requirements

- Rust stable
- The `wasm32-unknown-unknown` target
- Dioxus CLI (`dx`)

Install the CLI and target:

```sh
rustup target add wasm32-unknown-unknown
cargo install dioxus-cli --locked
```

## Run locally

```sh
dx serve --platform web
```

## Production build

```sh
dx build --platform web --release
```

The generated static site is written to `dist/`. Deploy the contents of that directory to any static host that serves the site over HTTPS. Service workers and PWA installation require a secure context (HTTPS, or localhost during development).

## Install

- **Android / Chromium browsers:** open the HTTPS site, then choose Install app or Add to Home screen.
- **iOS / iPadOS Safari:** use Share, then Add to Home Screen.
- **Desktop Chromium browsers:** use the install icon in the address bar or the browser menu.

The service worker caches the app shell and same-origin GET resources for repeat visits and offline startup after the first successful load. It does not cache API requests or private conversation data.

## Current limitations

This milestone delivers the PWA shell, manifest, app icon, service worker and CI build artifact. The chat screen is still a UI prototype: AI provider connectivity, persistent conversations, local memory, file retrieval and cloud backup are not implemented yet. Offline support for the compiled WASM and all runtime assets must be confirmed against the generated production bundle before calling the PWA release-ready.
