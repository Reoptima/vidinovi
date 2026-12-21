// Copyright © 2026 Reoptima. All rights reserved.
// An excerpt of the Vidinovi source, published for reading. No licence is granted.

use serde_json::{json, Value};
use std::io::{Read, Write};
use std::net::{TcpStream, ToSocketAddrs};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

const MAX_BODY: usize = 2 << 20;
const MAX_HEADER: usize = 16 << 10;
const REQUEST_TIMEOUT: Duration = Duration::from_secs(2);

fn unix_ms() -> u128 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_millis()
}

fn header(data: &[u8]) -> Result<(u16, usize), String> {
    let text = std::str::from_utf8(data).map_err(|_| "non-ASCII HTTP header")?;
    let mut lines = text.split("\r\n");
    let status = lines
        .next()
        .and_then(|line| line.split_whitespace().nth(1))
        .and_then(|value| value.parse::<u16>().ok())
        .ok_or("missing HTTP status")?;
    let mut length = None;
    for line in lines {
        let Some((name, value)) = line.split_once(':') else {
            continue;
        };
        if name.eq_ignore_ascii_case("transfer-encoding") {
            return Err("unsupported Transfer-Encoding; no response guessed".into());
        }
        if name.eq_ignore_ascii_case("content-length") {
            if length.is_some() {
                return Err("duplicate Content-Length".into());
            }
            let value = value
                .trim()
                .parse::<usize>()
                .map_err(|_| "bad Content-Length")?;
            if value > MAX_BODY {
                return Err("HTTP body exceeds 2 MiB".into());
            }
            length = Some(value);
        }
    }
    Ok((status, length.ok_or("missing Content-Length")?))
}

fn remaining(deadline: Instant) -> Result<Duration, String> {
    deadline
        .checked_duration_since(Instant::now())
        .filter(|v| !v.is_zero())
        .ok_or_else(|| "request deadline exceeded".into())
}

fn response(stream: &mut TcpStream, deadline: Instant) -> Result<(u16, Value), String> {
    let mut bytes = Vec::new();
    // Read the header without consuming body bytes; bounded by size and one whole-request deadline.
    while !bytes.ends_with(b"\r\n\r\n") {
        if bytes.len() >= MAX_HEADER {
            return Err("HTTP header exceeds 16 KiB".into());
        }
        stream
            .set_read_timeout(Some(remaining(deadline)?))
            .map_err(|e| e.to_string())?;
        let mut byte = [0];
        stream.read_exact(&mut byte).map_err(|e| e.to_string())?;
        bytes.push(byte[0]);
    }
    let (status, length) = header(&bytes)?;
    let mut body = vec![0; length];
    let mut at = 0;
    while at < length {
        stream
            .set_read_timeout(Some(remaining(deadline)?))
            .map_err(|e| e.to_string())?;
        let n = stream.read(&mut body[at..]).map_err(|e| e.to_string())?;
        if n == 0 {
            return Err("truncated HTTP body".into());
        }
        at += n;
    }
    if status != 200 {
        return Err(format!("HTTP {status}"));
    }
    let value = serde_json::from_slice(&body).map_err(|e| format!("JSON: {e}"))?;
    Ok((status, value))
}

pub(crate) fn get(address: &str, path: &str) -> Value {
    let started = Instant::now();
    let start_ms = unix_ms();
    let result = (|| {
        let mut addresses: Vec<_> = address
            .to_socket_addrs()
            .map_err(|e| e.to_string())?
            .collect();
        addresses.sort_by_key(|a| !a.is_ipv4());
        let deadline = started + REQUEST_TIMEOUT;
        let mut stream = None;
        let mut last_error = "no addresses".to_string();
        for target in addresses {
            match TcpStream::connect_timeout(
                &target,
                remaining(deadline)?.min(Duration::from_millis(500)),
            ) {
                Ok(connected) => {
                    stream = Some(connected);
                    break;
                }
                Err(e) => last_error = e.to_string(),
            }
        }
        let mut stream = stream.ok_or(last_error)?;
        stream
            .set_write_timeout(Some(remaining(deadline)?))
            .map_err(|e| e.to_string())?;
        write!(stream, "GET {path} HTTP/1.1\r\nHost: {address}\r\nConnection: close\r\nAccept: application/json\r\n\r\n")
            .map_err(|e| e.to_string())?;
        response(&mut stream, deadline)
    })();
    match result {
        Ok((status, data)) => json!({"path":path,"requestStartUnixMs":start_ms,
            "responseEndUnixMs":unix_ms(),"elapsedMs":started.elapsed().as_secs_f64()*1000.0,
            "httpStatus":status,"data":data}),
        Err(error) => json!({"path":path,"requestStartUnixMs":start_ms,
            "responseEndUnixMs":unix_ms(),"elapsedMs":started.elapsed().as_secs_f64()*1000.0,
            "error":error,"data":null}),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn http_body_has_a_bounded_unambiguous_length() {
        assert_eq!(
            header(b"HTTP/1.1 200 OK\r\nContent-Length: 17\r\n\r\n").unwrap(),
            (200, 17)
        );
        for fields in [
            "",
            "Content-Length: -1\r\n",
            "Content-Length: 2097153\r\n",
            "Content-Length: 17\r\nContent-Length: 17\r\n",
            "Content-Length: 17\r\nTransfer-Encoding: chunked\r\n",
        ] {
            assert!(header(format!("HTTP/1.1 200 OK\r\n{fields}\r\n").as_bytes()).is_err());
        }
    }

    #[test]
    fn http_content_length_does_not_wait_for_keepalive_eof() {
        let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let mut client = TcpStream::connect(listener.local_addr().unwrap()).unwrap();
        let (mut server, _) = listener.accept().unwrap();
        // The server socket remains open throughout response(): an EOF reader would time out.
        server
            .write_all(b"HTTP/1.1 200 OK\r\nContent-Length: 15\r\n\r\n{\"valid\":false}")
            .unwrap();
        let (status, value) =
            response(&mut client, Instant::now() + Duration::from_millis(100)).unwrap();
        assert_eq!(status, 200);
        assert_eq!(value, json!({"valid":false}));
    }

    #[test]
    fn truncated_http_body_is_not_a_snapshot() {
        let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let mut client = TcpStream::connect(listener.local_addr().unwrap()).unwrap();
        let (mut server, _) = listener.accept().unwrap();
        server
            .write_all(b"HTTP/1.1 200 OK\r\nContent-Length: 15\r\n\r\n{}")
            .unwrap();
        drop(server);
        assert!(
            response(&mut client, Instant::now() + Duration::from_millis(100))
                .unwrap_err()
                .contains("truncated")
        );
    }
}
