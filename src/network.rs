
use std::io::{Read, Write};
use std::net::TcpStream;

use crate::protocol::{NetworkMessage, MAX_MESSAGE_SIZE};
use crate::TangibleError;

const MESSAGE_HEADER_SIZE: usize = 9;

pub fn send_message(
    stream: &mut TcpStream,
    message: &NetworkMessage,
) -> Result<(), TangibleError> {
    let encoded = message.encode()?;

    stream.write_all(&encoded).map_err(|error| {
        TangibleError::Network(format!(
            "Could not send network message: {}",
            error
        ))
    })?;

    Ok(())
}

pub fn receive_message(
    stream: &mut TcpStream,
) -> Result<NetworkMessage, TangibleError> {
    let mut header = [0u8; MESSAGE_HEADER_SIZE];

    stream.read_exact(&mut header).map_err(|error| {
        TangibleError::Network(format!(
            "Could not read network message header: {}",
            error
        ))
    })?;

    let payload_length =
        u32::from_le_bytes(header[5..9].try_into().unwrap()) as usize;

    if payload_length > MAX_MESSAGE_SIZE {
        return Err(TangibleError::Network(
            "Incoming message exceeds maximum size".to_string(),
        ));
    }

    let mut encoded = Vec::with_capacity(MESSAGE_HEADER_SIZE + payload_length);
    encoded.extend_from_slice(&header);

    let mut payload = vec![0u8; payload_length];

    stream.read_exact(&mut payload).map_err(|error| {
        TangibleError::Network(format!(
            "Could not read network message payload: {}",
            error
        ))
    })?;

    encoded.extend_from_slice(&payload);

    NetworkMessage::decode(&encoded)
}
