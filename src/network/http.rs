use std::env;
use url::Url;
use std::net::{ToSocketAddrs, TcpStream};
use std::collections::HashMap;
use std::io::{self, Read};

struct Request<'a> {
    path: &'a str,
    host: &'a str,
}

enum Method {
    Post,
    Get,
}

#[derive(Debug)]
struct HttpResponse<'a> {
    version: &'a str,
    status_code: u16,
    reason: &'a str,
    headers: HashMap<&'a str, &'a str>,
    body: &'a str,
}


fn main() {
    let args: Vec<String> = env::args().collect();

    if args.len() != 3 {
        eprintln!("Usage: {} <METHOD> <HTTP URL>", args[0])
    }

    let method: Method = match args[2].as_str() {
        "GET" => {Method::Get},
        "POST" => {Method::Post},
        other => {
            eprintln!("Invalid Method: {}", other);
            return
        }
    };

    //for now assume format is www.example.com:<port>/path
    let url: &str = &args[2];
    let parsed_url = Url::parse(url).unwrap();
    let hostname = parsed_url.host_str().unwrap();
    let port = parsed_url.port().unwrap();
    let path = parsed_url.path();

    let Ok(addresses) = (hostname, port).to_socket_addrs() else {
        eprintln!("Failed to resolve hostname: {hostname}");
        return;
    };

    let mut stream: Option<TcpStream> = None;

    for addr in addresses {
        if let Ok(s) = TcpStream::connect(addr) {
            //connected
            stream = Some(s);
            break;
        }
    }

    let Some(stream) = stream else {
        eprintln!("Failed to connect to any address");
        return;
    };

    let req = Request { path: path, host: hostname };

    let resp: String = match method {
        Method::Get => get(&stream, req),
        Method::Post => post(&stream, req),
    };

}

fn get(stream: &TcpStream, req: Request) -> String {
    let req_text = format!(
        "GET {} HTTP/1.1\r\n\
        Host: {}\r\n\
        Connection: close\r\n\r\n",
        req.path, req.host
    );

    let resp : HttpResponse = parse_response("TODO: Make TCP request and get response")?;

    String::from("TODO: generate return")
}

fn post(stream: &TcpStream, req: Request) -> String {
    todo!()
}

fn parse_response<'a>(raw: &'a str) -> Result<HttpResponse<'a>, &'static str> {
    let (head, body) = raw.split_once("\r\n\r\n").ok_or("Missing header/body separator")?;

    let mut lines = head.split("\r\n");

    let status_line = lines.next().ok_or("Empty response")?;
    let mut status_parts = status_line.splitn(3, ' ');

    let version = status_parts.next().ok_or("Missing HTTP version")?;
    let status_code = status_parts
        .next()
        .ok_or("Missing reponse code")?
        .parse::<u16>()
        .map_err(|_| "Invalid status code")?;
    let reason = status_parts.next().unwrap_or("");

    let mut headers = HashMap::new();
    for line in lines {
        if let Some((k, v)) = line.split_once(':') {
            headers.insert(k.trim(), v.trim());
        }
    }

    Ok(HttpResponse {
        version,
        status_code,
        reason,
        headers,
        body,
    })
}

pub fn get_bytes(stream: &mut TcpStream) -> io::Result<Vec<u8>> {
    let mut read_buffer = [0u8; 4096];
    let mut accumulation_buffer: Vec<u8> = Vec::new();
    let mut found_header = false;

    loop {
        let read_result = stream.read(&mut read_buffer);
        let mut read_size: usize = 0;

        match read_result {
            Ok(0) => return Ok(accumulation_buffer),
            Ok(n )=> {
                accumulation_buffer.extend_from_slice(&read_buffer[..n]);
                read_size = n;
            },
            Err(ref e) if e.kind() == io::ErrorKind::Interrupted => continue,
            Err(ref e) if e.kind() == io::ErrorKind::WouldBlock => continue,
            Err(e) => return Err(e)
        };

        let start = accumulation_buffer.len().saturating_sub(read_size + 3);
        todo!("implement reading from buffer and ifnding header");
    }
}