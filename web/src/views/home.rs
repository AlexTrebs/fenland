use dioxus::prelude::*;
use ui::{Chat};

use crate::components::HomeSidebarContent;

#[component]
pub fn Home(current_model: ReadOnlySignal<String>) -> Element {
  let mut sidebar_content = use_context::<Signal<Option<Element>>>();

  use_effect(move || {
    sidebar_content.set(Some(HomeSidebarContent()));
  });

  rsx! {
    Chat {current_model}
  }
}
