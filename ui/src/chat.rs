use dioxus::prelude::*;

/// Chat component that demonstrates fullstack server functions.
#[component]
pub fn Chat(current_model: ReadOnlySignal<String>) -> Element {
  let mut response = use_signal(|| String::new());
  rsx! {
    // Chat area: message history + input
    section { class: "chat",
      // Messages display (scrollable)
      div { class: "messages",
        div { class: "message user", "Hello, how are you?" }
        div { class: "message ai", "I'm good! How can I assist?" }
        div { class: "message user", "Can you tell me about Fenland?" }
        div { class: "message ai", "Sure! Fenland is your Rust+Dioxus LLM wrapper." }
      }
      // Input form
      div { 
        class: "input-area",
        textarea {
          rows: "2",
          placeholder: "Type your message here...",
          onkeydown: move |evt| {
            if evt.key() == Key::Enter && evt.modifiers() != Modifiers::SHIFT {
              log::info!("event: {:?}", evt);

              evt.prevent_default();
              // handle send here
            }
          }
        }
        button {
          type: "button",
          onclick: move |_| {
            log::info!("button");

            // handle send here
          },
          "Send"
        }
      }
    }
  }
}
