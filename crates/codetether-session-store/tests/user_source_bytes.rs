//! Canonical user evidence retains whitespace and multipart text hashes.
use codetether_session_store::{schema, user_source};
use rusqlite::Connection;

#[test]
fn multipart_text_preserves_exact_bytes_and_digest() {
    let root = tempfile::tempdir().unwrap();
    let path = root.path().join("s.json");
    let db = Connection::open(root.path().join("sessions.sqlite3")).unwrap();
    db.execute_batch(schema::SQL).unwrap();
    db.execute("INSERT INTO sessions VALUES ('s',1,'{}',1,0)", [])
        .unwrap();
    let body = serde_json::json!([
        {"role":"user", "content":[
            {"type":"text", "text":"  first \n"},
            {"type":"text", "text":"second\t \n"}
        ]}, "conversation"
    ])
    .to_string();
    db.execute("INSERT INTO records VALUES ('s',0,0,?1)", [body])
        .unwrap();
    drop(db);
    let source = user_source::read(&path, "s").unwrap().unwrap();
    assert_eq!(source.index, 0);
    assert_eq!(source.text, "  first \n\nsecond\t \n");
    assert_eq!(
        source.text_hash,
        "995977d82b69159ff0296349f556b9d78507593c631ecf2a1a6787f0864077f7"
    );
}
