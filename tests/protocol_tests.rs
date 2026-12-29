
use tangible_blockchain::protocol::NetworkMessage;

#[test]
fn ping_message_round_trip() {
    let original = NetworkMessage::Ping {
        nonce: 123456789,
    };

    let encoded = original.encode().expect("Encoding should succeed");
    let decoded =
        NetworkMessage::decode(&encoded).expect("Decoding should succeed");

    assert_eq!(decoded, original);
}

#[test]
fn pong_message_round_trip() {
    let original = NetworkMessage::Pong {
        nonce: 987654321,
    };

    let encoded = original.encode().expect("Encoding should succeed");
    let decoded =
        NetworkMessage::decode(&encoded).expect("Decoding should succeed");

    assert_eq!(decoded, original);
}

#[test]
fn version_message_round_trip() {
    let original = NetworkMessage::Version {
        protocol_version: 1,
        node_id: [7u8; 32],
    };

    let encoded = original.encode().expect("Encoding should succeed");
    let decoded =
        NetworkMessage::decode(&encoded).expect("Decoding should succeed");

    assert_eq!(decoded, original);
}

#[test]
fn invalid_magic_is_rejected() {
    let mut encoded = NetworkMessage::Ping { nonce: 42 }
        .encode()
        .expect("Encoding should succeed");

    encoded[0] = b'X';

    assert!(NetworkMessage::decode(&encoded).is_err());
}

#[test]
fn truncated_message_is_rejected() {
    let encoded = NetworkMessage::Ping { nonce: 42 }
        .encode()
        .expect("Encoding should succeed");

    assert!(NetworkMessage::decode(&encoded[..5]).is_err());
}
