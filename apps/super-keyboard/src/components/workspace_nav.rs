//! Primary navigation for the keyboard workspace, calculator and settings.

use dioxus::prelude::*;

use crate::state::{AppState, Panel};

#[component]
pub fn WorkspaceNav() -> Element {
    let mut state = use_context::<AppState>();
    let active = (state.panel)();

    rsx! {
        aside { class: "sidebar",
            nav { class: "side-nav", aria_label: "Main navigation",
                p { class: "sidebar-label", "WORKSPACE" }
                button {
                    class: if active == Panel::Preview { "nav-item active" } else { "nav-item" },
                    aria_pressed: active == Panel::Preview,
                    onclick: move |_| state.select_panel(Panel::Preview),
                    span { class: "nav-symbol", aria_hidden: "true", "⌨" }
                    span { class: "nav-copy",
                        span { class: "nav-title", "Keyboard" }
                        span { class: "nav-description", "Preview and type" }
                    }
                }
                p { class: "sidebar-label sidebar-label-tools", "TOOLS" }
                button {
                    class: if active == Panel::Calculator { "nav-item active" } else { "nav-item" },
                    aria_pressed: active == Panel::Calculator,
                    onclick: move |_| state.select_panel(Panel::Calculator),
                    span { class: "nav-symbol", aria_hidden: "true", "ƒx" }
                    span { class: "nav-copy",
                        span { class: "nav-title", "Calculator" }
                        span { class: "nav-description", "Scientific and algebra" }
                    }
                }
                p { class: "sidebar-label sidebar-label-settings", "PREFERENCES" }
                button {
                    class: if active == Panel::Settings { "nav-item active" } else { "nav-item" },
                    aria_pressed: active == Panel::Settings,
                    onclick: move |_| state.select_panel(Panel::Settings),
                    span { class: "nav-symbol", aria_hidden: "true", "⚙" }
                    span { class: "nav-copy",
                        span { class: "nav-title", "Settings" }
                        span { class: "nav-description", "Themes and behavior" }
                    }
                }
            }
            footer { class: "sidebar-footer",
                span { class: "privacy-status",
                    span { class: "privacy-dot", aria_hidden: "true" }
                    "Offline by design"
                }
                p { "Your typing stays on this device." }
            }
        }
    }
}
