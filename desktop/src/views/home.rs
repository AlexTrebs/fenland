use dioxus::prelude::*;
use ui::{Chat, Hero};

#[component]
pub fn Home() -> Element {
  rsx! {
      Hero {}
      Chat {}
  }
}
