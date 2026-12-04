//! Chat completions as OpenAI defines them, spoken by OpenAI, Gemini, Mistral,
//! OpenRouter, Ollama, LM Studio and most other services: the body of a request and
//! the answer as it streams in.

use crate::chat::{Block, Message, Reply, Role, Stop};
use crate::provider::Request;
use openecraft_i18n::tr_fmt;
use serde_json::{json, Value};

/// The body of a streamed request.
pub fn body(r: &Request) -> Value {
    let mut messages = vec![json!({ "role": "system", "content": r.system })];
    for m in r.messages {
        messages.extend(message(m));
    }
    let mut body = json!({ "model": r.model.trim(), "stream": true, "messages": messages });
    if !r.tools.is_empty() {
        let tools: Vec<Value> = r.tools.iter().map(|t| json!({ "type": "function", "function": { "name": t.name, "description": t.help, "parameters": t.schema() } })).collect();
        body["tools"] = Value::Array(tools);
    }
    body
}

/// A message of the conversation as one or more messages of this format: results of
/// tools are messages of their own.
fn message(m: &Message) -> Vec<Value> {
    let mut out = Vec::new();
    let mut text = Vec::new();
    let mut calls = Vec::new();
    for b in &m.blocks {
        match b {
            Block::Text { text: t } | Block::Context { text: t } if !t.trim().is_empty() => text.push(t.clone()),
            Block::ToolUse { id, name, input } => {
                let arguments = if input.is_object() { input.to_string() } else { input.as_str().unwrap_or_default().to_string() };
                calls.push(json!({ "id": id, "type": "function", "function": { "name": name, "arguments": arguments } }));
            }
            Block::ToolResult { id, content, .. } => out.push(json!({ "role": "tool", "tool_call_id": id, "content": content })),
            _ => {}
        }
    }
    match m.role {
        Role::User if !text.is_empty() => out.push(json!({ "role": "user", "content": text.join("\n\n") })),
        Role::User => {}
        // Only tools an agent program ran: nothing for the model.
        Role::Assistant if text.is_empty() && calls.is_empty() => {}
        Role::Assistant => {
            let mut msg = json!({ "role": "assistant", "content": if text.is_empty() { Value::Null } else { Value::String(text.join("\n\n")) } });
            if !calls.is_empty() {
                msg["tool_calls"] = Value::Array(calls);
            }
            out.push(msg);
        }
    }
    out
}

#[derive(Default)]
struct Call {
    id: String,
    name: String,
    arguments: String,
}

/// The answer of a streamed request, put together from its chunks.
#[derive(Default)]
pub struct Stream {
    text: String,
    calls: Vec<(u64, Call)>,
    finish: Option<String>,
    pub done: bool,
}

impl Stream {
    /// Takes the data of one event: a chunk or `[DONE]`.
    pub fn event(&mut self, data: &str) -> Result<(), String> {
        let data = data.trim();
        if data.is_empty() {
            return Ok(());
        }
        if data == "[DONE]" {
            self.done = true;
            return Ok(());
        }
        let v: Value = serde_json::from_str(data).map_err(|e| tr_fmt!("Unexpected answer of the service: {}", e))?;
        if let Some(error) = v.get("error") {
            let message = error.get("message").and_then(Value::as_str).map(str::to_string).unwrap_or_else(|| error.to_string());
            return Err(tr_fmt!("The service answered with an error: {}", message));
        }
        let Some(choice) = v.pointer("/choices/0") else { return Ok(()) };
        let delta = choice.get("delta").or_else(|| choice.get("message")).cloned().unwrap_or(Value::Null);
        if let Some(t) = delta.get("content").and_then(Value::as_str) {
            self.text.push_str(t);
        }
        for (n, c) in delta.get("tool_calls").and_then(Value::as_array).into_iter().flatten().enumerate() {
            let index = c.get("index").and_then(Value::as_u64).unwrap_or(n as u64);
            let pos = match self.calls.iter().position(|(i, _)| *i == index) {
                Some(p) => p,
                None => {
                    self.calls.push((index, Call::default()));
                    self.calls.len() - 1
                }
            };
            let call = &mut self.calls[pos].1;
            if let Some(id) = c.get("id").and_then(Value::as_str) {
                call.id = id.to_string();
            }
            if let Some(name) = c.pointer("/function/name").and_then(Value::as_str) {
                call.name.push_str(name);
            }
            match c.pointer("/function/arguments") {
                Some(Value::String(a)) => call.arguments.push_str(a),
                // Some services send the arguments as an object.
                Some(a @ Value::Object(_)) => call.arguments = a.to_string(),
                _ => {}
            }
        }
        if let Some(f) = choice.get("finish_reason").and_then(Value::as_str) {
            self.finish = Some(f.to_string());
        }
        Ok(())
    }

    pub fn text(&self) -> String {
        self.text.clone()
    }

    pub fn calling(&self) -> Vec<String> {
        self.calls.iter().map(|(_, c)| c.name.clone()).collect()
    }

    pub fn finish(self) -> Reply {
        let mut blocks = Vec::new();
        if !self.text.trim().is_empty() {
            blocks.push(Block::Text { text: self.text });
        }
        let has_calls = !self.calls.is_empty();
        for (n, (_, c)) in self.calls.into_iter().enumerate() {
            let input = if c.arguments.trim().is_empty() { json!({}) } else { serde_json::from_str(&c.arguments).unwrap_or(Value::String(c.arguments)) };
            // Some local services leave out the id.
            let id = if c.id.is_empty() { format!("call_{n}") } else { c.id };
            blocks.push(Block::ToolUse { id, name: c.name, input });
        }
        let stop = match self.finish.as_deref() {
            _ if has_calls => Stop::Tools,
            Some("length") => Stop::Length,
            Some("content_filter") => Stop::Refusal(String::new()),
            _ => Stop::End,
        };
        Reply { blocks, stop }
    }
}

#[cfg(test)]
mod tests;
