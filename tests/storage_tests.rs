
use std::fs;
use tangible_blockchain::storage::BlockStore;

fn test_directory(name: &str) -> std::path::PathBuf {
    std::env::temp_dir().join(format!(
        "tangible_{}_{}",
        name,
        std::process::id()
    ))
}

#[test]
fn save_and_load_block() {
    let directory = test_directory("save_load");
    let _ = fs::remove_dir_all(&directory);

    let store = BlockStore::new(&directory).unwrap();

    let hash = [1u8; 32];
    let block_data = b"Tangible test block";

    store.save_block(&hash, block_data).unwrap();

    let loaded = store.load_block(&hash).unwrap();

    assert_eq!(loaded, Some(block_data.to_vec()));

    fs::remove_dir_all(directory).unwrap();
}

#[test]
fn missing_block_returns_none() {
    let directory = test_directory("missing");
    let _ = fs::remove_dir_all(&directory);

    let store = BlockStore::new(&directory).unwrap();

    assert_eq!(store.load_block(&[2u8; 32]).unwrap(), None);

    fs::remove_dir_all(directory).unwrap();
}

#[test]
fn delete_block_successfully() {
    let directory = test_directory("delete");
    let _ = fs::remove_dir_all(&directory);

    let store = BlockStore::new(&directory).unwrap();
    let hash = [3u8; 32];

    store.save_block(&hash, b"Test block").unwrap();

    assert!(store.delete_block(&hash).unwrap());
    assert_eq!(store.load_block(&hash).unwrap(), None);

    fs::remove_dir_all(directory).unwrap();
}

#[test]
fn reject_empty_block_data() {
    let directory = test_directory("empty");
    let _ = fs::remove_dir_all(&directory);

    let store = BlockStore::new(&directory).unwrap();

    assert!(store.save_block(&[4u8; 32], b"").is_err());

    fs::remove_dir_all(directory).unwrap();
}
