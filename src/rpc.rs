
use crate::node::TangibleNode;
use crate::TangibleError;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RpcRequest {
    GetNodeInfo,
    GetMempoolInfo,
    GetPeerInfo,
    Ping,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RpcResponse {
    NodeInfo {
        protocol_version: u32,
        node_id: [u8; 32],
    },
    MempoolInfo {
        transaction_count: usize,
    },
    PeerInfo {
        total_peers: usize,
        connected_peers: usize,
    },
    Pong,
}

pub fn handle_rpc(
    node: &TangibleNode,
    request: RpcRequest,
) -> Result<RpcResponse, TangibleError> {
    match request {
        RpcRequest::GetNodeInfo => Ok(RpcResponse::NodeInfo {
            protocol_version: node.protocol_version,
            node_id: node.node_id,
        }),

        RpcRequest::GetMempoolInfo => Ok(RpcResponse::MempoolInfo {
            transaction_count: node.mempool.len(),
        }),

        RpcRequest::GetPeerInfo => Ok(RpcResponse::PeerInfo {
            total_peers: node.peers.len(),
            connected_peers: node.peers.connected_peers().len(),
        }),

        RpcRequest::Ping => Ok(RpcResponse::Pong),
    }
}
