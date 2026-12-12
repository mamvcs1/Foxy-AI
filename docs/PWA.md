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

The service worker caches the app shell and same-origin GET resources for repeat visits and offline startup after the first successful load. Private conversation data is stored separately in the browser's IndexedDB database and is not placed in the service-worker cache.

## Local data and memory

The PWA uses IndexedDB through the Rust `rexie` crate. The database is named `foxy-ai` and currently has two object stores:

- `conversations`: stores the active conversation snapshot; messages are restored on startup and saved after each user message.
- `memories`: stores structured, user-editable memory records (`id`, `content`, `category`, `updated_at`). The Memory screen now supports creating, listing, editing and deleting these records.

IndexedDB is asynchronous and supports substantially larger structured data than `localStorage`. Data remains on the current browser profile and device. Clearing site data, using private browsing, or losing the device can remove it. This is local persistence, not a backup. Export/import and authenticated encrypted cloud sync are separate future features.

## Current limitations

The chat screen is still a UI prototype: AI provider connectivity, assistant responses, reference-file retrieval, export/import and cloud backup are not implemented yet. Saved memories are not automatically extracted from chats and are not yet injected into AI prompts. The current conversation persistence and memory repository are PWA-only; native desktop/mobile storage adapters will be added when those targets resume. Offline support for the compiled WASM and all runtime assets must be confirmed against the generated production bundle before calling the PWA release-ready.
