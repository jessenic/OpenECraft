//! The AI assistant of OpenECraft, without UI and without input / output of its own:
//! the front end sends the requests this crate writes and feeds it the answers, so
//! the same code runs in the editor (desktop and browser) and in the tests.
//!
//! - [`provider`]: the services a user connects (Anthropic, OpenAI, Gemini, a local
//!   model, …) and the requests for them; [`anthropic`] and [`openai`] are the two
//!   wire formats, [`sse`] reads their streamed answers; [`program`] runs the agent
//!   program of a subscription (Claude Code, Codex, Gemini CLI) instead.
//! - [`chat`]: the conversation in a form of its own, written in either format;
//!   [`context`]: what the editor adds to a request (page, selection, check).
//! - [`agent`]: the loop of a request: the model asks for tools, the host runs them
//!   (changes only once the user allowed them), the results go back to the model.
//! - [`host`]: the tools of a project for AI agents and the meta tools that reach the
//!   ones not listed; [`mcp`] serves them to other agents (Model Context Protocol),
//!   [`endpoint`] over HTTP on this computer.

pub mod agent;
pub mod anthropic;
pub mod chat;
pub mod context;
pub mod endpoint;
pub mod host;
pub mod mcp;
pub mod openai;
pub mod program;
pub mod provider;
pub mod sse;
