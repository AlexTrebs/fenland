use dioxus::prelude::*;

const NAVBAR_CSS: Asset = asset!("/assets/styling/navbar.css");

#[component]
pub fn Navbar(sidebar_open: ReadOnlySignal<bool>, children: Element) -> Element {
  rsx! {
    document::Link { rel: "stylesheet", href: NAVBAR_CSS }
    nav {
      class: if sidebar_open() { "navbar with-sidebar" } else { "navbar" },
      id: "navbar",
      {children}
    }
  }
}
