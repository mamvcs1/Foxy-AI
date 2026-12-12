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
    let mut messages = use_signal(Vec::<String>::new);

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
                            messages.set(Vec::new());
                            spawn(async move {
                                let _ = storage::save_messages(Vec::new()).await;
                            });
                        },
                        "+  New chat"
                    }
                    div { class: "sidebar-label", "WORKSPACE" }
                    div { class: "sidebar-item active", "◈  Assistant" }
                    div { class: "sidebar-item", "▤  Reference files" }
                    div { class: "sidebar-item", "⌁  Memory" }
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
