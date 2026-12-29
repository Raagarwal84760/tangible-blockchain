
use tangible_blockchain::peer::PeerManager;

#[test]
fn add_peer_successfully() {
    let mut manager = PeerManager::new();

    assert!(manager.add_peer("127.0.0.1:8333".to_string()).is_ok());
    assert_eq!(manager.len(), 1);
}

#[test]
fn reject_empty_peer_address() {
    let mut manager = PeerManager::new();

    assert!(manager.add_peer("".to_string()).is_err());
    assert!(manager.is_empty());
}

#[test]
fn update_peer_connection() {
    let mut manager = PeerManager::new();
    let address = "127.0.0.1:8333";

    manager.add_peer(address.to_string()).unwrap();

    manager
        .update_peer(address, [5u8; 32], 1)
        .unwrap();

    let peer = manager.get_peer(address).unwrap();

    assert!(peer.connected);
    assert_eq!(peer.node_id, Some([5u8; 32]));
    assert_eq!(peer.protocol_version, Some(1));
}

#[test]
fn disconnect_peer() {
    let mut manager = PeerManager::new();
    let address = "127.0.0.1:8333";

    manager.add_peer(address.to_string()).unwrap();
    manager.update_peer(address, [5u8; 32], 1).unwrap();

    manager.mark_disconnected(address);

    assert!(!manager.get_peer(address).unwrap().connected);
    assert_eq!(manager.connected_peers().len(), 0);
}

#[test]
fn peer_scoring_works() {
    let mut manager = PeerManager::new();
    let address = "127.0.0.1:8333";

    manager.add_peer(address.to_string()).unwrap();

    manager.reward_peer(address, 10);
    manager.penalize_peer(address, 3);

    assert_eq!(manager.get_peer(address).unwrap().score, 7);
}

#[test]
fn remove_peer_successfully() {
    let mut manager = PeerManager::new();
    let address = "127.0.0.1:8333";

    manager.add_peer(address.to_string()).unwrap();

    assert!(manager.remove_peer(address).is_some());
    assert!(manager.is_empty());
}
