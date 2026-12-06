pub mod tcp;
pub mod udp;

#[derive(Debug, Clone)]
pub struct Packet {
    pub id: u32,
    pub payload: Vec<u8>,
}

#[derive(Debug)]
pub enum NetworkError {
    ConnectionFailed(String),
    Timeout,
}

pub trait Transport {
    fn send(&mut self, packet: Packet) -> Result<(), NetworkError>;
    fn receive(&mut self) -> Result<Packet, NetworkError>;
}