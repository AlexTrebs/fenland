use dioxus::prelude::*;

use crate::LoadingBar;

const SIDEBAR_CSS: Asset = asset!("/assets/styling/sidebar.css");

#[component]
pub fn Sidebar(visible: ReadOnlySignal<bool>, content: ReadOnlySignal<Option<Element>>) -> Element {
  rsx! {
    document::Link { rel: "stylesheet", href: SIDEBAR_CSS }

    aside {
      class: if visible() { "sidebar" } else { "sidebar hidden" },
      match content() {
        Some(c) => c,
        None => rsx!(LoadingBar {})
      }
    }
  }
}
