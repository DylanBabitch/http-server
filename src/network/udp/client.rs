use std::net::{UdpSocket, ToSocketAddrs};
use std::io;

pub struct Client {
    socket: UdpSocket,
}

impl Client {
    pub fn connect(addr: impl ToSocketAddrs) -> io::Result<Self> {
        Ok(Self { socket: UdpSocket::bind(addr)? })
    }

    pub fn send(&mut self, buf: &[u8]) -> io::Result<()> {
        self.socket.send_to(buf, self.socket.local_addr()?)?;
        Ok(())
    }
}