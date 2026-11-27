use std::sync::Arc;
codetether_session_schema::declare_session!(
    pub struct Session;
);
#[test]
fn clones_share_commands_but_other_conversations_and_deserialization_do_not() {
    let session = Session::default();
    let snapshot = session.clone();
    let other = Session::default();
    assert!(Arc::ptr_eq(&session.commands, &snapshot.commands));
    assert!(!Arc::ptr_eq(&session.commands, &other.commands));
    let json = serde_json::to_value(&session).unwrap();
    assert!(json.get("commands").is_none());
    let restored: Session = serde_json::from_value(json).unwrap();
    assert!(!Arc::ptr_eq(&session.commands, &restored.commands));
    assert!(restored.commands.pending().is_empty());
}
