//! The app header: brand, active layer, language switches and profile picker.

use dioxus::prelude::*;

use crate::state::AppState;

#[component]
pub fn TopBar() -> Element {
    let mut state = use_context::<AppState>();
    let (active, profiles) = {
        let config = state.config.read();
        let active = config.active_profile().name().to_owned();
        // The menu's profiles, plus the active one even if it is hidden.
        let profiles: Vec<(String, String)> = config
            .menu()
            .into_iter()
            .filter(|(profile, shown)| *shown || profile.name() == active)
            .map(|(profile, _)| (profile.name().to_owned(), profile.title().to_owned()))
            .collect();
        (active, profiles)
    };
    let (layer, on_base) = {
        let keyboard = state.keyboard.keyboard.read();
        (keyboard.layer().name.clone(), keyboard.layer_index() == 0)
    };
    let vi = state.config.read().settings.vietnamese;
    let vi_title = if vi.enabled {
        format!(
            "Vietnamese ({}): on. Tap for plain keys.",
            vi.method.label()
        )
    } else {
        "Vietnamese: off. Tap to type Vietnamese.".to_owned()
    };
    let ja = state.config.read().settings.japanese;
    let ja_title = if ja.enabled {
        format!("Japanese ({}): on. Tap for plain keys.", ja.script.label())
    } else {
        "Japanese: off. Tap to type Japanese.".to_owned()
    };

    rsx! {
        header { class: "bar",
            div { class: "brand",
                img {
                    class: "brand-mark",
                    src: asset!("/assets/icons/super-keyboard.svg"),
                    alt: "",
                    aria_hidden: "true",
                }
                span { class: "brand-copy",
                    span { class: "brand-name", "Super Keyboard" }
                    span { class: "brand-caption", "Keyboard for code" }
                }
            }
            div { class: "topbar-controls",
                button {
                    class: "layer-indicator",
                    aria_label: "Layer {layer}",
                    title: if on_base { "The base layer" } else { "Return to the base layer" },
                    disabled: on_base,
                    onclick: move |_| state.keyboard.show_base_layer(),
                    span { class: "layer-led", aria_hidden: "true" }
                    span { class: "layer-copy",
                        span { class: "layer-caption", "LAYER" }
                        span { class: "layer-name", "{layer}" }
                    }
                }
                button {
                    class: "lang-toggle",
                    role: "switch",
                    aria_checked: vi.enabled,
                    aria_label: "Vietnamese typing",
                    title: "{vi_title}",
                    onclick: move |_| state.toggle_vietnamese(),
                    span { class: "lang-code", if vi.enabled { "VI" } else { "EN" } }
                    span { class: "lang-method", "{vi.method.label()}" }
                }
                button {
                    class: "lang-toggle",
                    role: "switch",
                    aria_checked: ja.enabled,
                    aria_label: "Japanese typing",
                    title: "{ja_title}",
                    onclick: move |_| state.toggle_japanese(),
                    span { class: "lang-code", if ja.enabled { "JA" } else { "ja" } }
                    span { class: "lang-method", "{ja.script.label()}" }
                }
                label { class: "profile-control",
                    span { "PROFILE" }
                    select {
                        class: "profile-picker",
                        aria_label: "Profile",
                        onchange: move |evt| state.select_profile(evt.value()),
                        for (name, title) in profiles {
                            option {
                                key: "{name}",
                                value: "{name}",
                                selected: name == active,
                                "{title}"
                            }
                        }
                    }
                }
            }
        }
    }
}
