# Architecture

## Layers

1. **Presentation** — Dioxus UI and shared CSS. Platform-independent screens, accessibility, responsive layout and theme controls.
2. **Application core** — conversation/session state, message orchestration, memory policy, reference-file indexing and import/export.
3. **Provider adapters** — OpenAI-compatible chat transport, streaming decoder, cancellation, retry and provider configuration. Provider secrets must never be embedded in client builds.
4. **Persistence** — the PWA uses IndexedDB (`rexie`) with separate `conversations` and `memories` object stores. The active conversation is restored at startup and saved after each user message; memory records have list/upsert/delete repository operations. Native targets will receive platform-specific adapters later. Export/import uses a versioned JSON schema.
5. **Optional sync** — Supabase through a server-side boundary with per-user authorization and row-level security. Never ship a Supabase service-role key in desktop/mobile/web clients.
6. **Platform adapters** — file picker, secure credential storage, app data directory, share sheet and native lifecycle.

## Theme contract inherited from X-VPN

Three independent axes are preserved:

- Style: `classic` or `teal`
- Appearance: `dark` or `light`
- Palette: `default`, `lavender`, `fuchsia`, `cobalt`, `persimmon`, `lime`, or `butter`

That produces 28 combinations. FOXY AI keeps these axes independent and uses a 380 ms color transition unless `prefers-reduced-motion: reduce` is active. The current scaffold contains the controls and token foundation; pixel-level parity with the X-VPN screens remains future work.

## Data flow

```text
Dioxus UI
  -> application commands
     -> provider adapter (streaming)
     -> local repository (chat + memory + references)
     -> optional authenticated sync service
```

## Security boundaries

- Provider credentials are user-supplied secrets and belong in OS credential storage where available.
- Supabase service-role credentials stay server-side only.
- Reference files are untrusted input. Retrieval is bounded by size/type and treated as data, never executable instructions.
- Import files are schema-versioned and validated before replacing local data.
