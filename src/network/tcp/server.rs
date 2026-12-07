use std::net::{TcpListener, TcpStream, ToSocketAddrs, SocketAddr};
use std::io;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::io::{Read, Write};

pub struct Server{
    listener: TcpListener,
    shutdown: Arc<AtomicBool>,
}

impl Server {
    pub fn new(addr: impl ToSocketAddrs) -> io::Result<Self> {
        Ok(Self { 
            listener: TcpListener::bind(addr)?,
            shutdown: Arc::new(AtomicBool::new(false)),
        })
    }

    pub fn shutdown_handle(&self) -> ShutdownHandle {
        let mut addr = self.listener.local_addr().unwrap();
        if addr.ip().is_unspecified() {
            if addr.is_ipv4() {
                addr.set_ip(std::net::Ipv4Addr::LOCALHOST.into());
            } else {
                addr.set_ip(std::net::Ipv6Addr::LOCALHOST.into());
            }
        }
        ShutdownHandle { 
            addr: addr,
            shutdown: Arc::clone(&self.shutdown),
        }
    }

    pub fn run(self) -> io::Result<()> {
        for stream in self.listener.incoming() {
            if self.shutdown.load(Ordering::Acquire) {
                break;
            }
            let stream = stream?;
            
            std::thread::spawn(move || {
                if let Err(e) = Self::connection_handle(stream) {
                    eprintln!("Connection error: {}", e);
                }
            });
        }
        Ok(())
    }
    
    fn connection_handle(mut stream: TcpStream) -> io::Result<()> {
        let mut buffer = [0u8; 1024];

        loop {
            let bytes_read = stream.read(&mut buffer)?;

            if bytes_read == 0 {
                break;
            }

            stream.write_all(&buffer[..bytes_read])?;
        }

        Ok(())
    }
}

#[derive(Debug, Clone)]
pub struct ShutdownHandle {
    addr: SocketAddr,
    shutdown: Arc<AtomicBool>,
}

impl ShutdownHandle {
    pub fn shutdown(&self) {
        self.shutdown.store(true, Ordering::Release);
        let _ = TcpStream::connect(self.addr);
    }
}
