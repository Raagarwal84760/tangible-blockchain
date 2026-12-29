use crate::TangibleError;

pub const PROTOCOL_VERSION: u32 = 1;
pub const MAX_MESSAGE_SIZE: usize = 2_000_000;

const MESSAGE_MAGIC: [u8; 4] = *b"TANG";

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum NetworkMessage {
    Version {
        protocol_version: u32,
        node_id: [u8; 32],
    },
    Ping {
        nonce: u64,
    },
    Pong {
        nonce: u64,
    },
    GetHeaders {
        locator: Vec<[u8; 32]>,
    },
    Headers {
        headers: Vec<Vec<u8>>,
    },
    Transaction {
        data: Vec<u8>,
    },
    Block {
        data: Vec<u8>,
    },
}

impl NetworkMessage {
    pub fn encode(&self) -> Result<Vec<u8>, TangibleError> {
        let mut payload = Vec::new();

        let message_type: u8 = match self {
            Self::Version {
                protocol_version,
                node_id,
            } => {
                payload.extend_from_slice(&protocol_version.to_le_bytes());
                payload.extend_from_slice(node_id);
                1
            }
            Self::Ping { nonce } => {
                payload.extend_from_slice(&nonce.to_le_bytes());
                2
            }
            Self::Pong { nonce } => {
                payload.extend_from_slice(&nonce.to_le_bytes());
                3
            }
            Self::GetHeaders { locator } => {
                if locator.len() > 101 {
                    return Err(TangibleError::Network(
                        "Too many block locator hashes".to_string(),
                    ));
                }

                payload.extend_from_slice(&(locator.len() as u32).to_le_bytes());

                for hash in locator {
                    payload.extend_from_slice(hash);
                }

                4
            }
            Self::Headers { headers } => {
                if headers.len() > 2000 {
                    return Err(TangibleError::Network(
                        "Too many block headers".to_string(),
                    ));
                }

                payload.extend_from_slice(&(headers.len() as u32).to_le_bytes());

                for header in headers {
                    if header.len() > 1024 {
                        return Err(TangibleError::Network(
                            "Header is too large".to_string(),
                        ));
                    }

                    payload.extend_from_slice(&(header.len() as u32).to_le_bytes());
                    payload.extend_from_slice(header);
                }

                5
            }
            Self::Transaction { data } => {
                payload.extend_from_slice(data);
                6
            }
            Self::Block { data } => {
                payload.extend_from_slice(data);
                7
            }
        };

        if payload.len() > MAX_MESSAGE_SIZE {
            return Err(TangibleError::Network(
                "Network message is too large".to_string(),
            ));
        }

        let mut output = Vec::new();
        output.extend_from_slice(&MESSAGE_MAGIC);
        output.push(message_type);
        output.extend_from_slice(&(payload.len() as u32).to_le_bytes());
        output.extend_from_slice(&payload);

        Ok(output)
    }

    pub fn decode(data: &[u8]) -> Result<Self, TangibleError> {
        if data.len() < 9 {
            return Err(TangibleError::Network(
                "Network message is too short".to_string(),
            ));
        }

        if data[0..4] != MESSAGE_MAGIC {
            return Err(TangibleError::Network(
                "Invalid Tangible network magic".to_string(),
            ));
        }

        let message_type = data[4];

        let payload_length =
            u32::from_le_bytes(data[5..9].try_into().unwrap()) as usize;

        if payload_length > MAX_MESSAGE_SIZE || data.len() != 9 + payload_length {
            return Err(TangibleError::Network(
                "Invalid network message length".to_string(),
            ));
        }

        let payload = &data[9..];

        match message_type {
            1 => {
                if payload.len() != 36 {
                    return Err(TangibleError::Network(
                        "Invalid version message".to_string(),
                    ));
                }

                let protocol_version =
                    u32::from_le_bytes(payload[0..4].try_into().unwrap());

                let mut node_id = [0u8; 32];
                node_id.copy_from_slice(&payload[4..36]);

                Ok(Self::Version {
                    protocol_version,
                    node_id,
                })
            }
            2 | 3 => {
                if payload.len() != 8 {
                    return Err(TangibleError::Network(
                        "Invalid ping or pong message".to_string(),
                    ));
                }

                let nonce = u64::from_le_bytes(payload.try_into().unwrap());

                if message_type == 2 {
                    Ok(Self::Ping { nonce })
                } else {
                    Ok(Self::Pong { nonce })
                }
            }
            4 => {
                if payload.len() < 4 {
                    return Err(TangibleError::Network(
                        "Invalid get-headers message".to_string(),
                    ));
                }

                let count =
                    u32::from_le_bytes(payload[0..4].try_into().unwrap()) as usize;

                if count > 101 || payload.len() != 4 + count * 32 {
                    return Err(TangibleError::Network(
                        "Invalid block locator".to_string(),
                    ));
                }

                let mut locator = Vec::with_capacity(count);

                for chunk in payload[4..].chunks_exact(32) {
                    let mut hash = [0u8; 32];
                    hash.copy_from_slice(chunk);
                    locator.push(hash);
                }

                Ok(Self::GetHeaders { locator })
            }
            5 => {
                if payload.len() < 4 {
                    return Err(TangibleError::Network(
                        "Invalid headers message".to_string(),
                    ));
                }

                let count =
                    u32::from_le_bytes(payload[0..4].try_into().unwrap()) as usize;

                if count > 2000 {
                    return Err(TangibleError::Network(
                        "Too many headers".to_string(),
                    ));
                }

                let mut position = 4;
                let mut headers = Vec::with_capacity(count);

                for _ in 0..count {
                    if position + 4 > payload.len() {
                        return Err(TangibleError::Network(
                            "Truncated header length".to_string(),
                        ));
                    }

                    let length = u32::from_le_bytes(
                        payload[position..position + 4].try_into().unwrap(),
                    ) as usize;

                    position += 4;

                    if length > 1024 || position + length > payload.len() {
                        return Err(TangibleError::Network(
                            "Invalid header data".to_string(),
                        ));
                    }

                    headers.push(payload[position..position + length].to_vec());
                    position += length;
                }

                if position != payload.len() {
                    return Err(TangibleError::Network(
                        "Unexpected trailing header data".to_string(),
                    ));
                }

                Ok(Self::Headers { headers })
            }
            6 => Ok(Self::Transaction {
                data: payload.to_vec(),
            }),
            7 => Ok(Self::Block {
                data: payload.to_vec(),
            }),
            _ => Err(TangibleError::Network(
                "Unknown network message type".to_string(),
            )),
        }
    }
}
