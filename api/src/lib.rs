//! This crate contains all shared fullstack server functions.
use dioxus::prelude::*;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Deserialize, Serialize)]
struct MessageRequest {
  content: String,
  platform: String,
}

/// Chat the user input on the server.
#[server(POST)]
pub async fn chat(input: ResponseBody) -> Result<String, ServerFnError> {

  Ok(input)
}
