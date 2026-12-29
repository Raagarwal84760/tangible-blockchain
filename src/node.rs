
use crate::mempool::Mempool;
use crate::peer::PeerManager;
use crate::protocol::{NetworkMessage, PROTOCOL_VERSION};
use crate::TangibleError;

#[derive(Debug)]
pub struct TangibleNode {
    pub node_id: [u8; 32],
    pub protocol_version: u32,
    pub mempool: Mempool,
    pub peers: PeerManager,
}

impl TangibleNode {
    pub fn new(node_id: [u8; 32]) -> Self {
        Self {
            node_id,
            protocol_version: PROTOCOL_VERSION,
            mempool: Mempool::new(),
            peers: PeerManager::new(),
        }
    }

    pub fn add_peer(&mut self, address: String) -> Result<(), TangibleError> {
        self.peers.add_peer(address)
    }

    pub fn version_message(&self) -> NetworkMessage {
        NetworkMessage::Version {
            protocol_version: self.protocol_version,
            node_id: self.node_id,
        }
    }

    pub fn handle_message(
        &mut self,
        message: NetworkMessage,
    ) -> Result<Option<NetworkMessage>, TangibleError> {
        match message {
            NetworkMessage::Version {
                protocol_version,
                ..
            } => {
                if protocol_version != PROTOCOL_VERSION {
                    return Err(TangibleError::Network(
                        "Incompatible peer protocol version".to_string(),
                    ));
                }

                Ok(None)
            }
            NetworkMessage::Ping { nonce } => {
                Ok(Some(NetworkMessage::Pong { nonce }))
            }
            NetworkMessage::Pong { .. } => Ok(None),
            NetworkMessage::GetHeaders { .. } => Ok(None),
            NetworkMessage::Headers { .. } => Ok(None),
            NetworkMessage::Transaction { .. } => Ok(None),
            NetworkMessage::Block { .. } => Ok(None),
        }
    }
}
