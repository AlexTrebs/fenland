use std::collections::HashMap;

use dotenv::dotenv;
use dioxus::prelude::*;
use theme::dioxus::ThemeProvider;
use theme::Theme;
use ui::{Navbar, Sidebar};
use views::{Home, Settings};

use crate::components::WebNavbarContent;

mod components;
mod views;

#[derive(Debug, Clone, Routable, PartialEq)]
#[rustfmt::skip]
enum Route {
  #[layout(Base)]
  #[route("/")]
  Home { 
    current_model: ReadOnlySignal<String>, 
  },
  #[route("/settings")]
  Settings {},
}

const FAVICON: Asset = asset!("/assets/favicon.ico");
const MAIN_CSS: Asset = asset!("/assets/main.css");

fn main() {
  dotenv().ok();
  #[cfg(target_arch = "wasm32")]
  {
    wasm_logger::init(wasm_logger::Config::new(log::Level::Info));
  }

  #[cfg(not(target_arch = "wasm32"))]
  {
    tracing_subscriber::fmt()
      .with_max_level(tracing::Level::INFO)
      .init();
  }
  dioxus::launch(App);
}

#[component]
fn App() -> Element {
  // Build cool things ✌️

  rsx! {
    // Global app resources
    document::Link { rel: "icon", href: FAVICON }
    document::Link { rel: "stylesheet", href: MAIN_CSS }

    Router::<Route> {}
  }
}

/// A web-specific Router around the shared `Navbar` component
/// which allows us to use the web-specific `Route` enum.
#[component]
fn Base() -> Element {
  let mut sidebar_open = use_signal(|| true);
  let sidebar_content = use_signal(|| None::<Element>);

  provide_context(sidebar_content);

  rsx! {
    // Wrap in ThemeProvider for dark/light themes:contentReference[oaicite:8]{index=8}
    ThemeProvider {
      default_theme: Theme::System,
      storage_type: theme::StorageType::LocalStorage,
      storage_name: "fenland_theme",
      custom_themes: HashMap::new(),
      forced_theme: None,

      div { class: "container",
        Navbar {
          sidebar_open: sidebar_open,
          WebNavbarContent { sidebar_open }
        }
        div { class: "body",
          Sidebar {
            visible: sidebar_open,
            content: sidebar_content
          }
          Outlet::<Route> {}
        }
      }
    }
  }
}
