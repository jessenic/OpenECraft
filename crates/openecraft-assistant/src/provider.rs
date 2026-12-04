//! The services a user connects: their addresses, the wire format they speak and the
//! requests for their models and for an answer. The key of a provider is not part of
//! it: the front end keeps keys in the credential store of the system.

use crate::chat::{Message, Wire};
use crate::host::ToolInfo;
use openecraft_i18n::{tr, tr_const, tr_fmt};
use serde::{Deserialize, Serialize};
use serde_json::Value;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Kind {
    Anthropic,
    OpenAi,
    Gemini,
    Mistral,
    OpenRouter,
    Ollama,
    LmStudio,
    /// Any service with chat completions as OpenAI defines them.
    Custom,
    /// Claude Code on this computer, signed in with a Claude subscription.
    ClaudeCode,
    /// Codex on this computer, signed in with a ChatGPT subscription.
    Codex,
    /// Gemini CLI on this computer, signed in with a Google account.
    GeminiCli,
}

impl Kind {
    pub const ALL: [Kind; 11] = [
        Kind::ClaudeCode,
        Kind::Codex,
        Kind::GeminiCli,
        Kind::Anthropic,
        Kind::OpenAi,
        Kind::Gemini,
        Kind::Mistral,
        Kind::OpenRouter,
        Kind::Ollama,
        Kind::LmStudio,
        Kind::Custom,
    ];

    /// Name to show; brand names are not translated.
    pub fn title(self) -> &'static str {
        match self {
            Kind::Anthropic => "Anthropic (Claude)",
            Kind::OpenAi => "OpenAI",
            Kind::Gemini => "Google Gemini",
            Kind::Mistral => "Mistral AI",
            Kind::OpenRouter => "OpenRouter",
            Kind::Ollama => tr_const!("Ollama (on this computer)"),
            Kind::LmStudio => tr_const!("LM Studio (on this computer)"),
            Kind::Custom => tr_const!("Other service (OpenAI compatible)"),
            Kind::ClaudeCode => tr_const!("Claude subscription (Claude Code)"),
            Kind::Codex => tr_const!("ChatGPT subscription (Codex)"),
            Kind::GeminiCli => tr_const!("Gemini subscription (Gemini CLI)"),
        }
    }

    pub fn wire(self) -> Wire {
        match self {
            Kind::Anthropic => Wire::Anthropic,
            _ => Wire::OpenAi,
        }
    }

    pub fn default_url(self) -> &'static str {
        match self {
            Kind::Anthropic => "https://api.anthropic.com/v1",
            Kind::OpenAi => "https://api.openai.com/v1",
            Kind::Gemini => "https://generativelanguage.googleapis.com/v1beta/openai",
            Kind::Mistral => "https://api.mistral.ai/v1",
            Kind::OpenRouter => "https://openrouter.ai/api/v1",
            Kind::Ollama => "http://localhost:11434/v1",
            Kind::LmStudio => "http://localhost:1234/v1",
            Kind::Custom | Kind::ClaudeCode | Kind::Codex | Kind::GeminiCli => "",
        }
    }

    /// The model chosen for a new provider; empty: the user picks one of the list.
    pub fn default_model(self) -> &'static str {
        match self {
            Kind::Anthropic => "claude-opus-5-5",
            _ => "",
        }
    }

    /// The service runs on this computer and needs no key.
    pub fn local(self) -> bool {
        matches!(self, Kind::Ollama | Kind::LmStudio) || self.program().is_some()
    }

    /// The agent program of a subscription that runs the requests ([`crate::program`]):
    /// its name on the search path. It signs in itself; the editor never sees the account.
    pub fn program(self) -> Option<&'static str> {
        match self {
            Kind::ClaudeCode => Some("claude"),
            Kind::Codex => Some("codex"),
            Kind::GeminiCli => Some("gemini"),
            _ => None,
        }
    }

    /// The models offered before any were listed: aliases the program knows.
    pub fn suggested_models(self) -> &'static [&'static str] {
        match self {
            Kind::ClaudeCode => &["opus", "sonnet", "haiku"],
            _ => &[],
        }
    }
}

/// A connected service.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Provider {
    /// Stable id: the name of its key in the credential store.
    pub id: String,
    pub kind: Kind,
    /// Name the user gave it.
    pub name: String,
    /// Address of the API, without the path of a request (`…/v1`).
    pub url: String,
    pub model: String,
    /// The models of the service as last listed.
    #[serde(default)]
    pub models: Vec<String>,
    /// The agent program to run (path); empty: found on the search path.
    #[serde(default)]
    pub program: String,
}

impl Provider {
    pub fn new(kind: Kind, id: impl Into<String>) -> Provider {
        let models = kind.suggested_models().iter().map(|m| m.to_string()).collect();
        Provider { id: id.into(), kind, name: tr(kind.title()).into(), url: kind.default_url().into(), model: kind.default_model().into(), models, program: String::new() }
    }

    fn endpoint(&self, path: &str) -> String {
        format!("{}/{path}", self.url.trim().trim_end_matches('/'))
    }

    /// Whether requests can be made: an address (with http or https) and a model.
    pub fn problem(&self) -> Option<String> {
        // A program chooses its model itself unless one is given.
        if self.kind.program().is_some() {
            return None;
        }
        let url = self.url.trim();
        if !(url.starts_with("https://") || url.starts_with("http://")) {
            return Some(tr("The address of the service must start with https:// or http://").to_string());
        }
        if self.model.trim().is_empty() {
            return Some(tr("Choose a model of the service").to_string());
        }
        None
    }

    /// The request for the list of models.
    pub fn models_request(&self, key: &str) -> HttpRequest {
        HttpRequest { method: Method::Get, url: self.endpoint("models"), headers: headers(self.kind.wire(), key, false), body: Vec::new() }
    }

    /// The model names of an answer to [`Provider::models_request`].
    pub fn parse_models(&self, body: &[u8]) -> Result<Vec<String>, String> {
        let v: Value = serde_json::from_slice(body).map_err(|e| tr_fmt!("Unexpected answer of the service: {}", e))?;
        let list = v.get("data").or_else(|| v.get("models")).and_then(Value::as_array).ok_or_else(|| tr_fmt!("Unexpected answer of the service: {}", "data"))?;
        let mut names: Vec<String> = list.iter().filter_map(|m| m.get("id").or_else(|| m.get("name")).and_then(Value::as_str)).map(|n| n.trim_start_matches("models/").to_string()).collect();
        names.sort();
        names.dedup();
        Ok(names)
    }

    /// The streamed request for the next answer of the model.
    pub fn chat_request(&self, key: &str, request: &Request) -> HttpRequest {
        let wire = self.kind.wire();
        let (path, body) = match wire {
            Wire::Anthropic => ("messages", crate::anthropic::body(request)),
            Wire::OpenAi => ("chat/completions", crate::openai::body(request)),
        };
        let fallbacks = wire == Wire::Anthropic && crate::anthropic::falls_back(request.model);
        HttpRequest { method: Method::Post, url: self.endpoint(path), headers: headers(wire, key, fallbacks), body: serde_json::to_vec(&body).unwrap_or_default() }
    }

    /// The message of an answer with an error status.
    pub fn error_message(&self, status: u16, body: &[u8]) -> String {
        let v: Value = serde_json::from_slice(body).unwrap_or(Value::Null);
        // {"error": {"message": …}} (Anthropic, OpenAI), [{"error": …}] (Gemini).
        let v = v.as_array().and_then(|a| a.first()).cloned().unwrap_or(v);
        let message = v.pointer("/error/message").or_else(|| v.get("message")).or_else(|| v.get("error")).and_then(Value::as_str).map(str::to_string);
        let message = message.unwrap_or_else(|| String::from_utf8_lossy(body).chars().take(300).collect());
        match status {
            401 | 403 => tr_fmt!("The service refused the key ({}): {}", status, message),
            429 => tr_fmt!("The service is busy or the limit of the account is reached ({}): {}", status, message),
            _ => tr_fmt!("The service answered with an error ({}): {}", status, message),
        }
    }
}

fn headers(wire: Wire, key: &str, fallbacks: bool) -> Vec<(String, String)> {
    let mut h = vec![("content-type".to_string(), "application/json".to_string())];
    let key = key.trim();
    match wire {
        Wire::Anthropic => {
            h.push(("anthropic-version".into(), crate::anthropic::VERSION.into()));
            // The editor in the browser calls the API directly, with the key of its user.
            h.push(("anthropic-dangerous-direct-browser-access".into(), "true".into()));
            if fallbacks {
                h.push(("anthropic-beta".into(), crate::anthropic::FALLBACK_BETA.into()));
            }
            if !key.is_empty() {
                h.push(("x-api-key".into(), key.into()));
            }
        }
        Wire::OpenAi => {
            if !key.is_empty() {
                h.push(("authorization".into(), format!("Bearer {key}")));
            }
            h.push(("x-title".into(), "OpenECraft".into()));
        }
    }
    h
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Method {
    Get,
    Post,
}

/// A request for the front end to send.
#[derive(Clone, Debug, PartialEq)]
pub struct HttpRequest {
    pub method: Method,
    pub url: String,
    pub headers: Vec<(String, String)>,
    pub body: Vec<u8>,
}

/// What the model gets: the instructions, the tools and the conversation.
pub struct Request<'a> {
    pub model: &'a str,
    pub system: &'a str,
    pub tools: &'a [ToolInfo],
    pub messages: &'a [Message],
}

#[cfg(test)]
mod tests;
