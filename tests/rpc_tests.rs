
use tangible_blockchain::node::TangibleNode;
use tangible_blockchain::rpc::{handle_rpc, RpcRequest, RpcResponse};

#[test]
fn get_node_info() {
    let node = TangibleNode::new([7u8; 32]);

    let response = handle_rpc(&node, RpcRequest::GetNodeInfo).unwrap();

    assert_eq!(
        response,
        RpcResponse::NodeInfo {
            protocol_version: 1,
            node_id: [7u8; 32],
        }
    );
}

#[test]
fn get_empty_mempool_info() {
    let node = TangibleNode::new([1u8; 32]);

    let response = handle_rpc(&node, RpcRequest::GetMempoolInfo).unwrap();

    assert_eq!(
        response,
        RpcResponse::MempoolInfo {
            transaction_count: 0,
        }
    );
}

#[test]
fn get_peer_info() {
    let mut node = TangibleNode::new([2u8; 32]);

    node.add_peer("127.0.0.1:8333".to_string()).unwrap();

    let response = handle_rpc(&node, RpcRequest::GetPeerInfo).unwrap();

    assert_eq!(
        response,
        RpcResponse::PeerInfo {
            total_peers: 1,
            connected_peers: 0,
        }
    );
}

#[test]
fn rpc_ping_returns_pong() {
    let node = TangibleNode::new([3u8; 32]);

    let response = handle_rpc(&node, RpcRequest::Ping).unwrap();

    assert_eq!(response, RpcResponse::Pong);
}
