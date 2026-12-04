//! The Messages API of Anthropic: the body of a request and the answer as it streams
//! in (server-sent events). Blocks the conversation does not know (the thinking of
//! the model with its signature, fallbacks) are kept as they came and sent back.

use crate::chat::{Block, Message, Reply, Role, Stop, Wire};
use crate::provider::Request;
use openecraft_i18n::tr_fmt;
use serde_json::{json, Map, Value};

pub const VERSION: &str = "2026-10-21";

/// The beta of the fallback models: a request a model declines goes on with another.
pub const FALLBACK_BETA: &str = "server-side-fallback-2026-07-01";

/// The models that take `fallbacks`.
const FALLBACK_MODELS: [&str; 5] = ["claude-fable-5-2", "claude-fable-5-1", "claude-opus-5-5", "claude-opus-5", "claude-sonnet-5-5"];

const MAX_TOKENS: u64 = 64_000;

pub fn falls_back(model: &str) -> bool {
    FALLBACK_MODELS.contains(&model.trim())
}

/// The body of a streamed request.
pub fn body(r: &Request) -> Value {
    let tools: Vec<Value> = r
        .tools
        .iter()
        .map(|t| json!({ "name": t.name, "description": t.help, "input_schema": t.schema(), "eager_input_streaming": true }))
        .collect();
    let mut body = json!({
        "model": r.model.trim(),
        "max_tokens": MAX_TOKENS,
        "stream": true,
        // The tools and the instructions stay the same during a conversation.
        "system": [{ "type": "text", "text": r.system, "cache_control": { "type": "ephemeral" } }],
        "messages": messages(r.messages),
        "cache_control": { "type": "ephemeral" },
    });
    if !tools.is_empty() {
        body["tools"] = Value::Array(tools);
    }
    if falls_back(r.model) {
        body["fallbacks"] = "default".into();
    }
    body
}

fn messages(list: &[Message]) -> Vec<Value> {
    list.iter()
        .filter_map(|m| {
            let content: Vec<Value> = m.blocks.iter().filter_map(block).collect();
            let role = match m.role {
                Role::User => "user",
                Role::Assistant => "assistant",
            };
            (!content.is_empty()).then(|| json!({ "role": role, "content": content }))
        })
        .collect()
}

fn block(b: &Block) -> Option<Value> {
    Some(match b {
        Block::Text { text } | Block::Context { text } if text.trim().is_empty() => return None,
        Block::Text { text } | Block::Context { text } => json!({ "type": "text", "text": text }),
        Block::ToolUse { id, name, input } => json!({ "type": "tool_use", "id": id, "name": name, "input": input }),
        Block::ToolResult { id, content, is_error } => json!({ "type": "tool_result", "tool_use_id": id, "content": content, "is_error": is_error }),
        Block::Opaque { wire: Wire::Anthropic, raw } => raw.clone(),
        Block::Opaque { .. } | Block::Ran { .. } => return None,
    })
}

/// A block as it streams in.
enum Part {
    Text(String),
    Tool { id: String, name: String, json: String, input: Option<Value> },
    Other(Value),
}

/// The answer of a streamed request, put together from its events.
#[derive(Default)]
pub struct Stream {
    parts: Vec<(usize, Part)>,
    stop: Option<String>,
    refusal: String,
    pub done: bool,
}

impl Stream {
    /// Takes one event; an error event of the service is an error.
    pub fn event(&mut self, name: &str, data: &str) -> Result<(), String> {
        if data.trim().is_empty() {
            return Ok(());
        }
        let v: Value = serde_json::from_str(data).map_err(|e| tr_fmt!("Unexpected answer of the service: {}", e))?;
        let kind = v.get("type").and_then(Value::as_str).unwrap_or(name);
        let index = v.get("index").and_then(Value::as_u64).unwrap_or_default() as usize;
        match kind {
            "content_block_start" => {
                let b = v.get("content_block").cloned().unwrap_or(Value::Null);
                let part = match b.get("type").and_then(Value::as_str) {
                    Some("text") => Part::Text(b.get("text").and_then(Value::as_str).unwrap_or_default().to_string()),
                    Some("tool_use") => Part::Tool {
                        id: b.get("id").and_then(Value::as_str).unwrap_or_default().to_string(),
                        name: b.get("name").and_then(Value::as_str).unwrap_or_default().to_string(),
                        json: String::new(),
                        input: b.get("input").filter(|i| i.as_object().is_some_and(|o| !o.is_empty())).cloned(),
                    },
                    _ => Part::Other(b),
                };
                self.parts.push((index, part));
            }
            "content_block_delta" => {
                let delta = v.get("delta").cloned().unwrap_or(Value::Null);
                let text = |key: &str| delta.get(key).and_then(Value::as_str).unwrap_or_default().to_string();
                match (self.parts.iter_mut().rev().find(|(i, _)| *i == index).map(|(_, p)| p), delta.get("type").and_then(Value::as_str)) {
                    (Some(Part::Text(t)), Some("text_delta")) => t.push_str(&text("text")),
                    (Some(Part::Tool { json, .. }), Some("input_json_delta")) => json.push_str(&text("partial_json")),
                    (Some(Part::Other(raw)), Some("thinking_delta")) => append(raw, "thinking", &text("thinking")),
                    (Some(Part::Other(raw)), Some("signature_delta")) => append(raw, "signature", &text("signature")),
                    _ => {}
                }
            }
            "content_block_stop" => {
                if let Some((_, Part::Tool { json, input, .. })) = self.parts.iter_mut().rev().find(|(i, _)| *i == index) {
                    if !json.trim().is_empty() {
                        // An input cut off or not valid JSON stays unparsed: the tool call
                        // gets an error result.
                        *input = serde_json::from_str(json).ok();
                    } else if input.is_none() {
                        *input = Some(Value::Object(Map::new()));
                    }
                }
            }
            "message_delta" => {
                if let Some(stop) = v.pointer("/delta/stop_reason").and_then(Value::as_str) {
                    self.stop = Some(stop.to_string());
                }
                if let Some(why) = v.pointer("/delta/stop_details/explanation").and_then(Value::as_str) {
                    self.refusal = why.to_string();
                }
            }
            "message_stop" => self.done = true,
            "error" => {
                let message = v.pointer("/error/message").and_then(Value::as_str).unwrap_or(data);
                return Err(tr_fmt!("The service answered with an error: {}", message));
            }
            _ => {}
        }
        Ok(())
    }

    /// The text written so far (shown while the answer streams in).
    pub fn text(&self) -> String {
        let parts: Vec<&str> = self.parts.iter().filter_map(|(_, p)| if let Part::Text(t) = p { Some(t.as_str()) } else { None }).collect();
        parts.join("\n\n")
    }

    /// Names of the tools the model is calling.
    pub fn calling(&self) -> Vec<String> {
        self.parts.iter().filter_map(|(_, p)| if let Part::Tool { name, .. } = p { Some(name.clone()) } else { None }).collect()
    }

    pub fn finish(self) -> Reply {
        let mut blocks = Vec::new();
        for (_, part) in self.parts {
            match part {
                Part::Text(text) if text.is_empty() => {}
                Part::Text(text) => blocks.push(Block::Text { text }),
                // A tool input that is not an object: the call gets an error result.
                Part::Tool { id, name, input, json } => blocks.push(Block::ToolUse { id, name, input: input.unwrap_or(Value::String(json)) }),
                Part::Other(raw) => blocks.push(Block::Opaque { wire: Wire::Anthropic, raw }),
            }
        }
        let stop = match self.stop.as_deref() {
            Some("tool_use") => Stop::Tools,
            Some("max_tokens") => Stop::Length,
            Some("refusal") => Stop::Refusal(self.refusal),
            _ => Stop::End,
        };
        Reply { blocks, stop }
    }
}

fn append(raw: &mut Value, key: &str, text: &str) {
    if let Some(map) = raw.as_object_mut() {
        let old = map.get(key).and_then(Value::as_str).unwrap_or_default().to_string();
        map.insert(key.into(), Value::String(old + text));
    }
}

#[cfg(test)]
mod tests;
