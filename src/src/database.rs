
use std::fs::{self, File};
use std::io::{Read, Write};
use std::path::{Path, PathBuf};

use crate::TangibleError;

const DATABASE_MAGIC: &[u8; 8] = b"TANGDB01";

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ChainMetadata {
    pub height: u64,
    pub tip_hash: [u8; 32],
    pub total_issued: u64,
}

#[derive(Debug, Clone)]
pub struct ChainDatabase {
    directory: PathBuf,
}

impl ChainDatabase {
    pub fn open<P: AsRef<Path>>(directory: P) -> Result<Self, TangibleError> {
        let directory = directory.as_ref().to_path_buf();

        fs::create_dir_all(&directory).map_err(|error| {
            TangibleError::Storage(format!(
                "Could not create database directory: {}",
                error
            ))
        })?;

        Ok(Self { directory })
    }

    pub fn save_metadata(
        &self,
        metadata: &ChainMetadata,
    ) -> Result<(), TangibleError> {
        let mut data = Vec::with_capacity(56);

        data.extend_from_slice(DATABASE_MAGIC);
        data.extend_from_slice(&metadata.height.to_le_bytes());
        data.extend_from_slice(&metadata.tip_hash);
        data.extend_from_slice(&metadata.total_issued.to_le_bytes());

        let temporary_path = self.directory.join("chain_metadata.tmp");
        let final_path = self.directory.join("chain_metadata.dat");

        let result = (|| -> std::io::Result<()> {
            let mut file = File::create(&temporary_path)?;
            file.write_all(&data)?;
            file.sync_all()?;
            fs::rename(&temporary_path, &final_path)?;
            Ok(())
        })();

        if let Err(error) = result {
            let _ = fs::remove_file(&temporary_path);

            return Err(TangibleError::Storage(format!(
                "Could not save chain metadata: {}",
                error
            )));
        }

        Ok(())
    }

    pub fn load_metadata(&self) -> Result<Option<ChainMetadata>, TangibleError> {
        let path = self.directory.join("chain_metadata.dat");

        if !path.exists() {
            return Ok(None);
        }

        let mut file = File::open(path).map_err(|error| {
            TangibleError::Storage(format!(
                "Could not open chain metadata: {}",
                error
            ))
        })?;

        let mut data = Vec::new();

        file.read_to_end(&mut data).map_err(|error| {
            TangibleError::Storage(format!(
                "Could not read chain metadata: {}",
                error
            ))
        })?;

        if data.len() != 56 || &data[0..8] != DATABASE_MAGIC {
            return Err(TangibleError::Storage(
                "Invalid chain metadata file".to_string(),
            ));
        }

        let height = u64::from_le_bytes(data[8..16].try_into().unwrap());

        let mut tip_hash = [0u8; 32];
        tip_hash.copy_from_slice(&data[16..48]);

        let total_issued =
            u64::from_le_bytes(data[48..56].try_into().unwrap());

        Ok(Some(ChainMetadata {
            height,
            tip_hash,
            total_issued,
        }))
    }

    pub fn directory(&self) -> &Path {
        &self.directory
    }
}
