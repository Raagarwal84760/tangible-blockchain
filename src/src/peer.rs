
use std::collections::HashMap;
use std::time::{SystemTime, UNIX_EPOCH};

use crate::TangibleError;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Peer {
    pub address: String,
    pub node_id: Option<[u8; 32]>,
    pub protocol_version: Option<u32>,
    pub connected: bool,
    pub last_seen: u64,
    pub score: i32,
}

#[derive(Debug, Default)]
pub struct PeerManager {
    peers: HashMap<String, Peer>,
}

impl PeerManager {
    pub fn new() -> Self {
        Self {
            peers: HashMap::new(),
        }
    }

    pub fn add_peer(&mut self, address: String) -> Result<(), TangibleError> {
        if address.trim().is_empty() || address.len() > 256 {
            return Err(TangibleError::Network(
                "Invalid peer address".to_string(),
            ));
        }

        self.peers.entry(address.clone()).or_insert(Peer {
            address,
            node_id: None,
            protocol_version: None,
            connected: false,
            last_seen: current_timestamp(),
            score: 0,
        });

        Ok(())
    }

    pub fn update_peer(
        &mut self,
        address: &str,
        node_id: [u8; 32],
        protocol_version: u32,
    ) -> Result<(), TangibleError> {
        let peer = self.peers.get_mut(address).ok_or_else(|| {
            TangibleError::Network("Peer not found".to_string())
        })?;

        peer.node_id = Some(node_id);
        peer.protocol_version = Some(protocol_version);
        peer.connected = true;
        peer.last_seen = current_timestamp();

        Ok(())
    }

    pub fn mark_disconnected(&mut self, address: &str) {
        if let Some(peer) = self.peers.get_mut(address) {
            peer.connected = false;
            peer.last_seen = current_timestamp();
        }
    }

    pub fn reward_peer(&mut self, address: &str, points: i32) {
        if let Some(peer) = self.peers.get_mut(address) {
            peer.score = peer.score.saturating_add(points);
        }
    }

    pub fn penalize_peer(&mut self, address: &str, points: i32) {
        if let Some(peer) = self.peers.get_mut(address) {
            peer.score = peer.score.saturating_sub(points.abs());
        }
    }

    pub fn remove_peer(&mut self, address: &str) -> Option<Peer> {
        self.peers.remove(address)
    }

    pub fn get_peer(&self, address: &str) -> Option<&Peer> {
        self.peers.get(address)
    }

    pub fn connected_peers(&self) -> Vec<&Peer> {
        self.peers.values().filter(|peer| peer.connected).collect()
    }

    pub fn all_peers(&self) -> Vec<&Peer> {
        self.peers.values().collect()
    }

    pub fn len(&self) -> usize {
        self.peers.len()
    }

    pub fn is_empty(&self) -> bool {
        self.peers.is_empty()
    }
}

fn current_timestamp() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs()
}
