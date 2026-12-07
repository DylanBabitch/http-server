use std::net::{ToSocketAddrs, UdpSocket};
use std::io;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

pub struct Server {
    socket: UdpSocket,
    shutdown: Arc<AtomicBool>,
}

impl Server {
    pub fn bind(addr: impl ToSocketAddrs) -> io::Result<Self> {
        Ok(Server { 
            socket: UdpSocket::bind(addr)?,
            shutdown: Arc::new(AtomicBool::new(false)), 
        })
    }

    pub fn run(self) -> io::Result<()> {
        let mut buf = [0u8; 1024];

        while !self.shutdown.load(Ordering::Relaxed) {
            
            let (amt, src_addr) = self.socket.recv_from(&mut buf)?;
            

            let packet = &buf[..amt];

            self.socket.send_to(packet, src_addr)?;
        }
    }
}