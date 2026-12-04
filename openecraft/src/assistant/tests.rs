use super::*;
use openecraft_assistant::chat::Role;

#[test]
fn providers_are_added_and_removed_with_ids_of_their_own() {
    let mut s = Settings::default();
    assert!(s.provider().is_none());
    let a = s.add(Kind::Anthropic);
    let o = s.add(Kind::Ollama);
    assert_ne!(a, o);
    assert_eq!(s.provider().unwrap().id, o, "the new provider is used");
    s.remove(&o);
    assert_eq!(s.provider().unwrap().id, a);
    let kept: Settings = serde_json::from_str(&serde_json::to_string(&s).unwrap()).unwrap();
    assert_eq!(kept, s);
    assert!(!serde_json::to_string(&s).unwrap().contains("key"), "no keys in the settings");
}

#[test]
fn chats_are_kept_with_the_request_as_title() {
    let mut a = Assistant::new(Settings::default());
    a.keep_chat();
    assert!(a.chats.is_empty(), "an empty chat is not kept");
    a.agent.ask(None, "Draw a motor starter".into());
    a.keep_chat();
    assert_eq!((a.chats.len(), a.chats[0].title.as_str()), (1, "Draw a motor starter"));
    let id = a.chat.unwrap();
    a.keep_chat();
    assert_eq!(a.chats.len(), 1, "the same chat is updated");
    a.new_chat();
    assert!(a.agent.messages.is_empty());
    a.open_chat(id);
    assert_eq!(a.agent.messages[0].role, Role::User);
    a.delete_chat(id);
    assert!(a.chats.is_empty() && a.agent.messages.is_empty());
}

#[test]
fn an_error_answer_ends_the_request_with_its_message() {
    let mut a = Assistant::new(Settings::default());
    a.settings.add(Kind::Anthropic);
    a.agent.ask(None, "Hi".into());
    let p = a.settings.provider().unwrap().clone();
    a.agent.request(&p, "k", "", &[]).unwrap();
    let gen = a.generation.fetch_add(1, Ordering::SeqCst) + 1;
    a.inbox.lock().unwrap().extend([Event::Status(gen, 401), Event::Chunk(gen, br#"{"error":{"message":"invalid x-api-key"}}"#.to_vec()), Event::End(gen)]);
    a.poll();
    assert!(!a.agent.busy());
    assert!(a.agent.notice.as_deref().unwrap().contains("invalid x-api-key"));
}

#[test]
fn a_chat_keeps_the_session_of_its_program() {
    let mut a = Assistant::new(Settings::default());
    a.agent.ask(None, "List the pages".into());
    a.agent.session = Some(Session { kind: Kind::ClaudeCode, id: "s1".into() });
    a.keep_chat();
    let id = a.chat.unwrap();
    a.new_chat();
    assert_eq!(a.agent.session, None);
    a.open_chat(id);
    assert_eq!(a.agent.session, Some(Session { kind: Kind::ClaudeCode, id: "s1".into() }));
    // Chats kept before programs existed have no session.
    let old: Chat = serde_json::from_str(r#"{"id":1,"title":"t","when":"w","messages":[]}"#).unwrap();
    assert_eq!(old.session, None);
}

#[test]
fn a_program_that_is_missing_ends_the_request_with_a_message() {
    let mut a = Assistant::new(Settings::default());
    let id = a.settings.add(Kind::Codex);
    a.settings.providers[0].program = "/nowhere/codex-missing".into();
    let p = a.settings.providers.iter().find(|p| p.id == id).unwrap().clone();
    a.agent.ask(None, "Hi".into());
    let (input, session) = a.agent.program_request(p.kind, "Rules.").unwrap();
    a.start_program(&egui::Context::default(), &p, input, session);
    assert!(!a.agent.busy());
    assert!(a.agent.notice.as_deref().is_some_and(|n| n.contains("/nowhere/codex-missing")));
    a.stop();
}
