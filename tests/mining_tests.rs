
use tangible_blockchain::miner::mine;

#[test]
fn mining_finds_valid_nonce_with_easy_target() {
    let header_data = b"Tangible mining test";
    let difficulty_target = [0xffu8; 32];

    let result = mine(header_data, &difficulty_target, 100);

    assert!(result.is_some());

    let result = result.unwrap();
    assert_eq!(result.nonce, 0);
    assert_eq!(result.attempts, 1);
}

#[test]
fn mining_stops_after_maximum_attempts() {
    let header_data = b"Tangible limited mining test";
    let difficulty_target = [0u8; 32];

    let result = mine(header_data, &difficulty_target, 10);

    assert!(result.is_none());
}

#[test]
fn mining_with_zero_attempts_returns_none() {
    let result = mine(b"Tangible", &[0xffu8; 32], 0);

    assert!(result.is_none());
}
