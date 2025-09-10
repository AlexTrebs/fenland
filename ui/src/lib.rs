//! This crate contains all shared UI for the workspace.
mod navbar;
pub use navbar::Navbar;

mod chat;
pub use chat::Chat;

mod sidebar;
pub use sidebar::Sidebar;

mod loading_bar;
pub use loading_bar::LoadingBar;
