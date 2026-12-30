//! Japanese input settings: mode, kana script, and an example of romaji input.

use dioxus::prelude::*;
use super_keyboard_core::KanaScript;

use crate::state::AppState;

#[component]
pub fn JapaneseSettings() -> Element {
    let mut state = use_context::<AppState>();
    let japanese = state.config.read().settings.japanese;

    rsx! {
        div { class: "settings-tab japanese",
            section { class: "ja-hero", "data-on": japanese.enabled,
                div { class: "ja-hero-text",
                    h3 { class: "ja-title", "Japanese · 日本語" }
                    p { class: "ja-subtitle",
                        "Type romaji, convert to kana or kanji, and choose a candidate."
                    }
                    p { class: "ja-status", span { class: "ja-dot" }
                        if japanese.enabled { "On · offline conversion" } else { "Off · plain keys" }
                    }
                }
                button {
                    class: "switch",
                    role: "switch",
                    aria_checked: japanese.enabled,
                    aria_label: "Japanese typing",
                    onclick: move |_| state.toggle_japanese(),
                    span { class: "switch-thumb" }
                }
            }

            h3 { class: "group-title", "Kana script" }
            div { class: "segmented", role: "radiogroup", aria_label: "Kana script",
                for script in KanaScript::ALL {
                    button {
                        key: "{script.name()}",
                        class: "segment",
                        role: "radio",
                        aria_checked: japanese.script == script,
                        onclick: move |_| {
                            state.update_settings(|settings| settings.japanese.script = script);
                        },
                        span { class: "segment-label", "{script.label()}" }
                        span { class: "segment-sample",
                            if script == KanaScript::Hiragana { "ひらがな" } else { "カタカナ" }
                        }
                    }
                }
            }

            h3 { class: "group-title", "How to type" }
            p { class: "hint",
                "Type " code { "nihon" } " then press Space to see offline kanji candidates."
                " Hiragana and katakana can be selected in this tab. Enter commits the current"
                " candidate; Backspace edits the reading."
            }
            p { class: "hint",
                "Japanese and Vietnamese input are mutually exclusive. The converter runs locally"
                " and does not save typed text or learning history."
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::state::AppEnv;

    #[test]
    fn the_japanese_tab_explains_conversion_and_script_choices() {
        #[component]
        fn Root() -> Element {
            use_context_provider(|| AppState::load(&AppEnv::isolated()));
            rsx! { JapaneseSettings {} }
        }

        let mut dom = VirtualDom::new(Root);
        dom.rebuild_in_place();
        let html = dioxus_ssr::render(&dom);
        for text in [
            "Japanese · 日本語",
            "Kana script",
            "Hiragana",
            "Katakana",
            "nihon",
        ] {
            assert!(html.contains(text), "{text}: {html}");
        }
    }
}
