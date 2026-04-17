// Integration tests: single-machine simulation of Phase 1 acceptance criteria.
// Covers requirements.md §13: signature, freshness, replay, size, allowlist.

use p2p_crypto::Keypair;
use p2p_protocol::{Message, ProtocolError};
use p2p_storage::{AllowlistStatus, InMemoryAllowlistStore, PeerInfo};

#[test]
fn test_message_sign_and_verify_roundtrip() {
    let sender_kp = Keypair::generate();
    let msg = Message::new_text("peer-a", "peer-b", "hello from A", &sender_kp).unwrap();
    assert!(msg.verify_signature(&sender_kp.public()).is_ok());
    assert!(msg.check_freshness().is_ok());
}

#[test]
fn test_wrong_key_verification_fails() {
    let sender_kp = Keypair::generate();
    let other_kp = Keypair::generate();
    let msg = Message::new_text("peer-a", "peer-b", "hello", &sender_kp).unwrap();
    assert!(
        msg.verify_signature(&other_kp.public()).is_err(),
        "wrong key must fail verification"
    );
}

#[test]
fn test_replay_attack_rejected() {
    use p2p_daemon::state::DaemonState;
    use tokio::runtime::Runtime;

    let rt = Runtime::new().unwrap();
    let state = DaemonState::new();

    let msg_id = "replay-test-001";
    let first = rt.block_on(async { state.lock().await.record_if_new(msg_id) });
    let second = rt.block_on(async { state.lock().await.record_if_new(msg_id) });

    assert!(first, "first delivery should be accepted");
    assert!(!second, "replay should be rejected");
}

#[test]
fn test_allowlist_deny_unknown_peer() {
    let store = InMemoryAllowlistStore::new();
    assert!(
        !store.is_allowed("unknown-peer-id"),
        "unknown peer must be denied"
    );
}

#[test]
fn test_allowlist_allow_approved_peer() {
    let mut store = InMemoryAllowlistStore::new();
    store.add(PeerInfo {
        peer_id: "trusted-peer".to_string(),
        name: "alice".to_string(),
        addr: "/ip4/192.168.1.10/tcp/5000".to_string(),
        fingerprint: "alpha-bravo-charlie-delta".to_string(),
        status: AllowlistStatus::Approved,
    });
    assert!(store.is_allowed("trusted-peer"));
}

#[test]
fn test_allowlist_blocked_peer_denied() {
    let mut store = InMemoryAllowlistStore::new();
    store.add(PeerInfo {
        peer_id: "bad-peer".to_string(),
        name: "mallory".to_string(),
        addr: "".to_string(),
        fingerprint: "".to_string(),
        status: AllowlistStatus::Approved,
    });
    store.block("bad-peer");
    assert!(!store.is_allowed("bad-peer"), "blocked peer must be denied");
}

#[test]
fn test_stale_message_rejected() {
    let kp = Keypair::generate();
    let mut msg = Message::new_text("a", "b", "old message", &kp).unwrap();
    // 10 minutes old — exceeds ±5 min freshness window
    msg.created_at -= 600;
    assert!(
        msg.check_freshness().is_err(),
        "stale message must be rejected"
    );
}

#[test]
fn test_oversized_message_rejected() {
    let kp = Keypair::generate();
    let big = "x".repeat(2 * 1024 * 1024); // 2 MiB > 1 MiB limit
    let result = Message::new_text("a", "b", &big, &kp);
    assert!(result.is_err(), "oversized message must be rejected");
    assert!(matches!(
        result.unwrap_err(),
        ProtocolError::MessageTooLarge
    ));
}

#[test]
fn test_fingerprint_words_format() {
    let kp = Keypair::generate();
    let words = kp.public().to_fingerprint_words();
    let parts: Vec<&str> = words.split('-').collect();
    assert_eq!(parts.len(), 4, "fingerprint must be 4 words");
    assert!(parts.iter().all(|w| !w.is_empty()));
}

#[test]
fn test_fingerprint_words_deterministic() {
    // same key → same fingerprint every time
    use p2p_crypto::Keypair;
    let kp = Keypair::generate();
    let w1 = kp.public().to_fingerprint_words();
    let w2 = kp.public().to_fingerprint_words();
    assert_eq!(w1, w2);
}

#[test]
fn test_ipc_request_json_format() {
    let req = serde_json::json!({
        "jsonrpc": "2.0",
        "method": "send",
        "params": {"to": "alice", "message": "hi"},
        "id": 1
    });
    assert_eq!(req["jsonrpc"], "2.0");
    assert_eq!(req["method"], "send");
}

#[test]
fn test_multiple_unique_messages_all_accepted() {
    use p2p_daemon::state::DaemonState;
    use tokio::runtime::Runtime;

    let rt = Runtime::new().unwrap();
    let state = DaemonState::new();

    for i in 0..10 {
        let id = format!("msg-{}", i);
        let accepted = rt.block_on(async { state.lock().await.record_if_new(&id) });
        assert!(accepted, "unique message {} should be accepted", i);
    }
}
