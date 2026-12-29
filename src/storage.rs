
use std::fs::{self, File};
use std::io::{Read, Write};
use std::path::{Path, PathBuf};

use crate::TangibleError;

const MAX_STORED_BLOCK_SIZE: u64 = 2_000_000;

#[derive(Debug, Clone)]
pub struct BlockStore {
    directory: PathBuf,
}

impl BlockStore {
    pub fn new<P: AsRef<Path>>(directory: P) -> Result<Self, TangibleError> {
        let directory = directory.as_ref().to_path_buf();

        fs::create_dir_all(&directory).map_err(|error| {
            TangibleError::Storage(format!(
                "Could not create block storage directory: {}",
                error
            ))
        })?;

        Ok(Self { directory })
    }

    pub fn save_block(
        &self,
        block_hash: &[u8; 32],
        block_data: &[u8],
    ) -> Result<(), TangibleError> {
        if block_data.is_empty() || block_data.len() as u64 > MAX_STORED_BLOCK_SIZE {
            return Err(TangibleError::Storage(
                "Invalid block data size".to_string(),
            ));
        }

        let path = self.block_path(block_hash);
        let temporary_path = path.with_extension("tmp");

        let result = (|| -> std::io::Result<()> {
            let mut file = File::create(&temporary_path)?;
            file.write_all(block_data)?;
            file.sync_all()?;
            fs::rename(&temporary_path, &path)?;
            Ok(())
        })();

        if let Err(error) = result {
            let _ = fs::remove_file(&temporary_path);

            return Err(TangibleError::Storage(format!(
                "Could not save block: {}",
                error
            )));
        }

        Ok(())
    }

    pub fn load_block(
        &self,
        block_hash: &[u8; 32],
    ) -> Result<Option<Vec<u8>>, TangibleError> {
        let path = self.block_path(block_hash);

        if !path.exists() {
            return Ok(None);
        }

        let metadata = fs::metadata(&path).map_err(|error| {
            TangibleError::Storage(format!(
                "Could not read block metadata: {}",
                error
            ))
        })?;

        if metadata.len() == 0 || metadata.len() > MAX_STORED_BLOCK_SIZE {
            return Err(TangibleError::Storage(
                "Stored block has invalid size".to_string(),
            ));
        }

        let mut file = File::open(&path).map_err(|error| {
            TangibleError::Storage(format!(
                "Could not open stored block: {}",
                error
            ))
        })?;

        let mut data = Vec::with_capacity(metadata.len() as usize);

        file.read_to_end(&mut data).map_err(|error| {
            TangibleError::Storage(format!(
                "Could not read stored block: {}",
                error
            ))
        })?;

        Ok(Some(data))
    }

    pub fn delete_block(
        &self,
        block_hash: &[u8; 32],
    ) -> Result<bool, TangibleError> {
        let path = self.block_path(block_hash);

        if !path.exists() {
            return Ok(false);
        }

        fs::remove_file(path).map_err(|error| {
            TangibleError::Storage(format!(
                "Could not delete block: {}",
                error
            ))
        })?;

        Ok(true)
    }

    fn block_path(&self, block_hash: &[u8; 32]) -> PathBuf {
        self.directory.join(format!("{}.dat", to_hex(block_hash)))
    }
}

fn to_hex(bytes: &[u8]) -> String {
    const HEX: &[u8; 16] = b"0123456789abcdef";

    let mut output = String::with_capacity(bytes.len() * 2);

    for byte in bytes {
        output.push(HEX[(byte >> 4) as usize] as char);
        output.push(HEX[(byte & 0x0f) as usize] as char);
    }

    output
}
