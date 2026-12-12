use dioxus::prelude::*;

mod storage;

const PALETTES: [(&str, &str); 7] = [
    ("default", "Default"),
    ("lavender", "Lavender"),
    ("fuchsia", "Fuchsia"),
    ("cobalt", "Cobalt"),
    ("persimmon", "Persimmon"),
    ("lime", "Lime"),
    ("butter", "Butter"),
];

fn main() {
    #[cfg(feature = "desktop")]
    LaunchBuilder::desktop().launch(App);
    #[cfg(all(feature = "mobile", not(feature = "desktop")))]
    LaunchBuilder::mobile().launch(App);
    #[cfg(all(feature = "web", not(feature = "desktop"), not(feature = "mobile")))]
    LaunchBuilder::web().launch(App);
}

#[component]
fn App() -> Element {
    let mut theme = use_signal(|| "dark".to_string());
    let mut style = use_signal(|| "classic".to_string());
    let mut palette = use_signal(|| "default".to_string());
    let mut draft = use_signal(String::new);
    let mut messages = use_signal(Vec::<String>::new());
    let mut memory_view = use_signal(|| false);
    let mut memories = use_signal(Vec::<storage::MemoryItem>::new);
    let mut memory_content = use_signal(String::new);
    let mut memory_category = use_signal(|| "General".to_string());
    let mut editing_memory_id = use_signal(|| None::<String>);
    let mut next_memory_id = use_signal(|| 1_u64);
    let mut memory_status = use_signal(String::new);

    // Restore the last active conversation once when the PWA starts.
    let restore_messages = messages;
    let _restore = use_future(move || async move {
        if let Ok(saved) = storage::load_messages().await {
            restore_messages.set(saved);
        }
    });

    let send_message = move |_| {
        let value = draft().trim().to_string();
        if !value.is_empty() {
            let mut updated = messages();
            updated.push(value);
            messages.set(updated.clone());
            spawn(async move {
                let _ = storage::save_messages(updated).await;
            });
            draft.set(String::new());
        }
    };

    rsx! {
        style { {include_str!("../assets/main.css")} }
        main {
            class: "app-shell",
            "data-theme": "{theme}",
            "data-style": "{style}",
            "data-palette": "{palette}",
            header {
                div { class: "brand-mark", "F" }
                div {
                    h1 { "FOXY AI" }
                    p { class: "subtitle", "Your personal AI workspace" }
                }
                button {
                    class: "theme-toggle",
                    title: "Toggle light and dark mode",
                    onclick: move |_| theme.set(if theme() == "dark" { "light" } else { "dark" }.to_string()),
                    if theme() == "dark" { "☀" } else { "☾" }
                }
            }
            section { class: "workspace",
                aside { class: "sidebar",
                    button {
                        class: "new-chat",
                        onclick: move |_| {
                            memory_view.set(false);
                            messages.set(Vec::new());
                            spawn(async move {
                                let _ = storage::save_messages(Vec::new()).await;
                            });
                        },
                        "+  New chat"
                    }
                    div { class: "sidebar-label", "WORKSPACE" }
                    button {
                        class: if !memory_view() { "sidebar-item active" } else { "sidebar-item" },
                        onclick: move |_| memory_view.set(false),
                        "◈  Assistant"
                    }
                    div { class: "sidebar-item", "▤  Reference files" }
                    button {
                        class: if memory_view() { "sidebar-item active" } else { "sidebar-item" },
                        onclick: move |_| {
                            memory_view.set(true);
                            memory_status.set(String::new());
                            spawn(async move {
                                if let Ok(items) = storage::list_memories().await {
                                    let next = items.iter()
                                        .filter_map(|item| item.id.strip_prefix("memory-")?.parse::<u64>().ok())
                                        .max()
                                        .unwrap_or(0) + 1;
                                    next_memory_id.set(next);
                                    memories.set(items);
                                }
                            });
                        },
                        "⌁  Memory"
                    }
                    div { class: "sidebar-spacer" }
                    div { class: "appearance",
                        label { "APPEARANCE" }
                        select {
                            value: "{style}",
                            onchange: move |event| style.set(event.value()),
                            option { value: "classic", "Classic" }
                            option { value: "teal", "Teal" }
                        }
                        select {
                            value: "{theme}",
                            onchange: move |event| theme.set(event.value()),
                            option { value: "dark", "Dark" }
                            option { value: "light", "Light" }
                        }
                        select {
                            value: "{palette}",
                            onchange: move |event| palette.set(event.value()),
                            for (name, label) in PALETTES {
                                option { value: "{name}", "{label}" }
                            }
                        }
                    }
                    p { class: "version", "FOXY AI · Preview" }
                }
                section { class: "chat-panel",
                    if memory_view() {
                        div { class: "chat-heading",
                            div { h2 { "Memory" } p { "Your saved notes on this device" } }
                            span { class: "memory-count", "{memories.read().len()} saved" }
                        }
                        div { class: "memory-page",
                            div { class: "memory-intro",
                                h2 { "Manage your memory" }
                                p { "Add details you want FOXY AI to keep available. These notes are stored locally in this browser." }
                            }
                            div { class: "memory-editor",
                                h3 { if editing_memory_id().is_some() { "Edit memory" } else { "Add a memory" } }
                                textarea {
                                    class: "memory-input",
                                    value: "{memory_content}",
                                    placeholder: "Write a preference, project detail, or useful fact…",
                                    rows: "4",
                                    oninput: move |event| memory_content.set(event.value())
                                }
                                div { class: "memory-editor-footer",
                                    select {
                                        value: "{memory_category}",
                                        onchange: move |event| memory_category.set(event.value()),
                                        option { value: "General", "General" }
                                        option { value: "Preference", "Preference" }
                                        option { value: "Project", "Project" }
                                        option { value: "Learning", "Learning" }
                                    }
                                    button {
                                        class: "memory-save",
                                        disabled: memory_content().trim().is_empty(),
                                        onclick: move |_| {
                                            let content = memory_content().trim().to_string();
                                            if !content.is_empty() {
                                                let id = editing_memory_id().unwrap_or_else(|| {
                                                    let sequence = next_memory_id();
                                                    next_memory_id.set(sequence + 1);
                                                    format!("memory-{sequence}")
                                                });
                                                let record = storage::MemoryItem {
                                                    id,
                                                    content,
                                                    category: memory_category(),
                                                    updated_at: 0,
                                                };
                                                spawn(async move {
                                                    match storage::save_memory(record).await {
                                                        Ok(()) => {
                                                            if let Ok(items) = storage::list_memories().await {
                                                                memories.set(items);
                                                            }
                                                            memory_content.set(String::new());
                                                            editing_memory_id.set(None);
                                                            memory_status.set("Memory saved on this device.".to_string());
                                                        }
                                                        Err(error) => memory_status.set(format!("Could not save: {error}")),
                                                    }
                                                });
                                            }
                                        },
                                        if editing_memory_id().is_some() { "Save changes" } else { "Save memory" }
                                    }
                                    if editing_memory_id().is_some() {
                                        button {
                                            class: "memory-cancel",
                                            onclick: move |_| {
                                                editing_memory_id.set(None);
                                                memory_content.set(String::new());
                                            },
                                            "Cancel"
                                        }
                                    }
                                }
                            }
                            if !memory_status().is_empty() {
                                p { class: "memory-status", "{memory_status}" }
                            }
                            div { class: "memory-list-heading",
                                h3 { "Saved memories" }
                                span { "{memories.read().len()} items" }
                            }
                            if memories.read().is_empty() {
                                div { class: "memory-empty",
                                    div { "◇" }
                                    p { "No saved memories yet." }
                                    span { "Add a note above to start building your personal memory." }
                                }
                            } else {
                                for item in memories.read().iter().cloned() {
                                    let edit_id = item.id.clone();
                                    let edit_content = item.content.clone();
                                    let edit_category = item.category.clone();
                                    let delete_id = item.id.clone();
                                    article { class: "memory-card", key: "{item.id}",
                                        div { class: "memory-card-top",
                                            span { class: "memory-category", "{item.category}" }
                                            div { class: "memory-actions",
                                                button {
                                                    onclick: move |_| {
                                                        editing_memory_id.set(Some(edit_id.clone()));
                                                        memory_content.set(edit_content.clone());
                                                        memory_category.set(edit_category.clone());
                                                        memory_status.set(String::new());
                                                    },
                                                    "Edit"
                                                }
                                                button {
                                                    class: "memory-delete",
                                                    onclick: move |_| {
                                                        let id = delete_id.clone();
                                                        spawn(async move {
                                                            match storage::delete_memory(id).await {
                                                                Ok(()) => {
                                                                    if let Ok(items) = storage::list_memories().await {
                                                                        memories.set(items);
                                                                    }
                                                                    memory_status.set("Memory deleted.".to_string());
                                                                }
                                                                Err(error) => memory_status.set(format!("Could not delete: {error}")),
                                                            }
                                                        });
                                                    },
                                                    "Delete"
                                                }
                                            }
                                        }
                                        p { "{item.content}" }
                                    }
                                }
                            }
                            p { class: "memory-disclaimer", "Local storage only · Not yet connected to AI responses or cloud backup." }
                        }
                    } else {
                        div { class: "chat-heading",
                            div { h2 { "Assistant" } p { "Connected AI workspace" } }
                            span { class: "status-dot" }
                        }
                        div { class: "messages",
                            if messages.read().is_empty() {
                                div { class: "welcome",
                                    div { class: "welcome-orb", "✦" }
                                    h2 { "What can I help you with?" }
                                    p { "Start a conversation. Your chats and memory will be managed locally." }
                                    div { class: "suggestions",
                                        button { onclick: move |_| draft.set("Help me plan my project.".to_string()), "Plan a project" }
                                        button { onclick: move |_| draft.set("Explain a difficult topic simply.".to_string()), "Explain a topic" }
                                        button { onclick: move |_| draft.set("Review this code for issues.".to_string()), "Review code" }
                                    }
                                }
                            } else {
                                for (index, message) in messages.read().iter().enumerate() {
                                    article { class: "message user-message", key: "{index}",
                                        div { class: "avatar", "Y" }
                                        div { class: "message-body",
                                            span { class: "message-author", "You" }
                                            p { "{message}" }
                                        }
                                    }
                                }
                                div { class: "prototype-note", "UI preview only — AI provider streaming is not connected yet." }
                            }
                        }
                        div { class: "composer-wrap",
                            div { class: "composer",
                                textarea {
                                    value: "{draft}",
                                    placeholder: "Message FOXY AI…",
                                    rows: "1",
                                    oninput: move |event| draft.set(event.value()),
                                    onkeydown: move |event| {
                                        if event.key() == Key::Enter && !event.modifiers().shift() {
                                            event.prevent_default();
                                            let value = draft().trim().to_string();
                                            if !value.is_empty() {
                                                let mut updated = messages();
                                                updated.push(value);
                                                messages.set(updated.clone());
                                                spawn(async move {
                                                    let _ = storage::save_messages(updated).await;
                                                });
                                                draft.set(String::new());
                                            }
                                        }
                                    }
                                }
                                button { class: "send-button", onclick: send_message, "↑" }
                            }
                            p { class: "composer-hint", "Enter to send · Shift + Enter for a new line" }
                        }
                    }
                }
            }
        }
    }
}
