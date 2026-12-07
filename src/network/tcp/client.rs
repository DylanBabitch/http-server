use std::net::{TcpStream, ToSocketAddrs};
use std::io::{self, Write};

pub struct Client {
    stream: TcpStream
}

impl Client {
    pub fn connect(addr: impl ToSocketAddrs) -> io::Result<Self> {
        Ok(Self { stream: TcpStream::connect(addr)? })
    }

    pub fn send(&mut self, buf: &[u8]) ->io::Result<()> {
        Ok(self.stream.write_all(buf)?)
    }
}