use dioxus::prelude::*;

use crate::Route;

#[component]
pub fn WebNavbarContent(sidebar_open: Signal<bool>) -> Element {
  let nav = use_navigator();
  let models = vec!["GPT-4", "GPT-3.5", "Custom-LLM"];
  let mut current_model = use_signal(|| models[0].to_string());

  rsx!(
    button {
      class: if sidebar_open() { "nav-toggle with-sidebar" } else { "nav-toggle" },
      onclick: move |_| {
        let open = *sidebar_open.read();
        sidebar_open.set(!open)
      },
      "☰"
    }
    button {
      onclick: move |_| {
        nav.push(Route::Home { current_model: current_model.into() });
      },
      "Home",
    }
    // Model selector and Settings
    div {
      class: "right-aligned-nav",
      select {
        onchange: move |evt| current_model.set(evt.value().clone()),
        {
          models.iter().map(|model| rsx!(
            option {
              selected: model == &*current_model.read(),
              "{model}"
            }
          ))
        }
      }
      button {
        onclick: move |_| {
          nav.push(Route::Settings {});
        },
        "Settings"
      }
    }
  )
}
