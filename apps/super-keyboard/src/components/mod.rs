//! The app's components. Each reads what it needs from [`crate::state::AppState`]
//! in context, so components take no props beyond what they draw.

mod calculator;
mod keyboard;
mod notices;
mod preview;
mod settings;
mod top_bar;
mod workspace_nav;

pub use calculator::Calculator;
pub use keyboard::KeyboardView;
pub use notices::Notices;
pub use preview::Preview;
pub use settings::SettingsPanel;
pub use top_bar::TopBar;
pub use workspace_nav::WorkspaceNav;
