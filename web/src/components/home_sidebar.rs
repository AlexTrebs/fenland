use dioxus::prelude::*;

#[component]
pub fn HomeSidebarContent() -> Element {
  rsx!(
    div {
      class: "chat-sidebar",
      button { "New Chat" }
      form { class: "chat-search",
        onsubmit: move |evt| {
          evt.prevent_default();
          // ... handle send ...
        },
        textarea {
          rows: "2",
          placeholder: "🔍︎ Search chats..."
        }
      }
      ul {
        {["Session A", "Session B"].iter().map(|chat| rsx!(
          li { "{chat}" }
        ))}
      }
    }
  )
}
