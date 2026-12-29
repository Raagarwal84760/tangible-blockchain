
use std::fs;
use tangible_blockchain::database::{ChainDatabase, ChainMetadata};

fn test_directory() -> std::path::PathBuf {
    std::env::temp_dir().join(format!(
        "tangible_database_test_{}",
        std::process::id()
    ))
}

#[test]
fn save_and_load_metadata() {
    let directory = test_directory();
    let _ = fs::remove_dir_all(&directory);

    let database = ChainDatabase::open(&directory).unwrap();

    let metadata = ChainMetadata {
        height: 100,
        tip_hash: [7u8; 32],
        total_issued: 1_000_000,
    };

    database.save_metadata(&metadata).unwrap();

    let loaded = database.load_metadata().unwrap();

    assert_eq!(loaded, Some(metadata));

    fs::remove_dir_all(directory).unwrap();
}

#[test]
fn missing_metadata_returns_none() {
    let directory = test_directory();
    let _ = fs::remove_dir_all(&directory);

    let database = ChainDatabase::open(&directory).unwrap();

    assert_eq!(database.load_metadata().unwrap(), None);

    fs::remove_dir_all(directory).unwrap();
}

#[test]
fn metadata_can_be_updated() {
    let directory = test_directory();
    let _ = fs::remove_dir_all(&directory);

    let database = ChainDatabase::open(&directory).unwrap();

    let first = ChainMetadata {
        height: 10,
        tip_hash: [1u8; 32],
        total_issued: 100,
    };

    let second = ChainMetadata {
        height: 20,
        tip_hash: [2u8; 32],
        total_issued: 200,
    };

    database.save_metadata(&first).unwrap();
    database.save_metadata(&second).unwrap();

    assert_eq!(database.load_metadata().unwrap(), Some(second));

    fs::remove_dir_all(directory).unwrap();
}
