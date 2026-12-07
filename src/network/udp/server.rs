use std::net::{ToSocketAddrs, UdpSocket, SocketAddr};
use std::io::{self, ErrorKind};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;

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

    pub fn shutdown_handle(&self) -> ShutdownHandle {
        ShutdownHandle { 
            shutdown: Arc::clone(&self.shutdown),
        }
    }

    pub fn run(self) -> io::Result<()> {
        self.socket.set_read_timeout(Some(Duration::from_millis(500)))?;

        let mut buf = [0u8; 1500];

        while !self.shutdown.load(Ordering::Acquire) {
            match self.socket.recv_from(&mut buf) {
                Ok((amt, src_addr)) => {
                    let packet = &buf[..amt];
                    self.socket.send_to(packet, src_addr)?;
                }
                Err(e) if e.kind() == ErrorKind::WouldBlock || e.kind() == ErrorKind::TimedOut => {
                    continue;
                } 
                Err(e) => return Err(e),
            }
        }

        Ok(())
    }
}

#[derive(Debug, Clone)]
pub struct ShutdownHandle {
    shutdown: Arc<AtomicBool>
}

impl ShutdownHandle {
    pub fn shutdown(&self) {
        self.shutdown.store(true, Ordering::Release);
    }
}
