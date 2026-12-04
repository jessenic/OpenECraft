//! The conversation with a model in a form of its own: written in the wire format of
//! the provider for every request ([`crate::anthropic`], [`crate::openai`]) and kept
//! by the editor with the project.

use serde::{Deserialize, Serialize};
use serde_json::Value;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Role {
    User,
    Assistant,
}

/// The wire format a provider speaks.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Wire {
    /// The Messages API of Anthropic.
    Anthropic,
    /// Chat completions as OpenAI defines them, spoken by most other providers.
    OpenAi,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum Block {
    Text { text: String },
    /// What the editor adds to a request of the user (the page shown, the selection,
    /// the messages of the check): sent as text, shown apart.
    Context { text: String },
    ToolUse { id: String, name: String, input: Value },
    ToolResult { id: String, content: String, is_error: bool },
    /// A block of the provider passed back as it came, in the format `wire` (the
    /// thinking of a model with its signature): other formats leave it out.
    Opaque { wire: Wire, raw: Value },
    /// A tool an agent program called and ran itself ([`crate::program`]): shown, never
    /// sent to a model of a service.
    Ran { id: String, name: String, input: Value, result: Option<String>, is_error: bool },
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Message {
    pub role: Role,
    pub blocks: Vec<Block>,
}

impl Message {
    pub fn user(text: impl Into<String>) -> Message {
        Message { role: Role::User, blocks: vec![Block::Text { text: text.into() }] }
    }

    /// The text written by the user or the model (not the context).
    pub fn text(&self) -> String {
        let parts: Vec<&str> = self.blocks.iter().filter_map(|b| if let Block::Text { text } = b { Some(text.as_str()) } else { None }).collect();
        parts.join("\n\n")
    }

    /// A request of the user (not only results of tools).
    pub fn is_request(&self) -> bool {
        self.role == Role::User && self.blocks.iter().any(|b| matches!(b, Block::Text { .. }))
    }

    pub fn tool_uses(&self) -> impl Iterator<Item = (&str, &str, &Value)> {
        self.blocks.iter().filter_map(|b| if let Block::ToolUse { id, name, input } = b { Some((id.as_str(), name.as_str(), input)) } else { None })
    }
}

/// Why the model stopped.
#[derive(Clone, Debug, PartialEq)]
pub enum Stop {
    /// Done: its answer is complete.
    End,
    /// It asks for the results of the tools it called.
    Tools,
    /// The answer reached the length limit.
    Length,
    /// The provider declined the request (the text says why, if it did).
    Refusal(String),
}

/// An answer of the model.
#[derive(Clone, Debug, PartialEq)]
pub struct Reply {
    pub blocks: Vec<Block>,
    pub stop: Stop,
}

/// Text of a tool result for the model: a string as it is, other values as JSON, cut
/// after `limit` characters.
pub fn result_text(value: &Value, limit: usize) -> String {
    let text = match value {
        Value::String(s) => s.clone(),
        Value::Null => "Done.".into(),
        v => {
            let mut v = v.clone();
            crate::host::tidy(&mut v);
            serde_json::to_string_pretty(&v).unwrap_or_default()
        }
    };
    cut(text, limit)
}

/// `text` with at most `limit` characters; a cut text says how much is left out.
pub fn cut(text: String, limit: usize) -> String {
    match text.char_indices().nth(limit) {
        Some((at, _)) => {
            let rest = text[at..].chars().count();
            format!("{}\n[{rest} more characters left out]", &text[..at])
        }
        None => text,
    }
}

#[cfg(test)]
mod tests;
