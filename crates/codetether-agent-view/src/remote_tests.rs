#[test]
fn undiscovered_peer_is_labelled_offline() {
    let parent = "remote-view-offline-parent";
    let name = "remote-view-offline-peer";
    drop(codetether_peer_agent::observation::begin(
        name,
        Some(parent),
        "ping",
    ));

    let rows = super::remote(Some(parent));
    let row = rows.iter().find(|row| row.name == name).unwrap();
    assert!(row.instructions.contains("offline"), "{}", row.instructions);
    assert_eq!(super::mission(true), "Authenticated A2A LAN peer");
}
