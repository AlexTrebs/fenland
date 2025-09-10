use dioxus::prelude::*;

const LOADING_BAR_CSS: Asset = asset!("/assets/styling/loading_bar.css");

#[component]
pub fn LoadingBar() -> Element {
  rsx! {
    document::Link { rel: "stylesheet", href: LOADING_BAR_CSS }
    section {
      class: "dots-container",
      div {class: "dot"}
      div {class: "dot"}
      div {class: "dot"}
      div {class: "dot"}
      div {class: "dot"}
    }
  }
}
