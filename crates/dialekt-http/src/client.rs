//! Asks a testbed once over HTTP, and takes only a JSON object for an answer.

use std::io::{Read, Write};
use std::net::TcpStream;

use serde_json::Value as Json;

/// Sends one request on a connection of its own. An error is told with the testbed's own text.
pub fn ask(address: &str, method: &str, path: &str, body: Option<&Json>) -> Result<Json, String> {
    let body = body.map_or(String::new(), Json::to_string);
    // In HTTP/1.0 there is one answer for each connection, and it never comes in chunks.
    let request = format!(
        "{method} {path} HTTP/1.0\r\nHost: {address}\r\nContent-Type: application/json\r\nContent-Length: {}\r\n\r\n{body}",
        body.len()
    );
    let raw = exchange(address, &request).map_err(|e| format!("the testbed doesn't answer: {e}"))?;
    let raw = String::from_utf8(raw).map_err(|_| "the testbed's answer isn't text")?;
    read(&raw)
}

fn exchange(address: &str, request: &str) -> std::io::Result<Vec<u8>> {
    let mut stream = TcpStream::connect(address)?;
    // In one piece: a testbed that answers before it has read everything can cut the connection, and its answer is lost.
    stream.write_all(request.as_bytes())?;
    let mut raw = Vec::new();
    stream.read_to_end(&mut raw)?;
    Ok(raw)
}

fn read(raw: &str) -> Result<Json, String> {
    let (head, body) = raw.split_once("\r\n\r\n").ok_or("the testbed broke off")?;
    let length = head
        .lines()
        .filter_map(|line| line.split_once(':'))
        .find(|(name, _)| name.eq_ignore_ascii_case("content-length"));
    if let Some((_, length)) = length
        && length.trim() != body.len().to_string()
    {
        return Err("the testbed broke off".to_string());
    }
    let status = head.split(' ').nth(1).unwrap_or_default();
    let answer: Result<Json, _> = serde_json::from_str(body);
    match answer {
        Ok(answer) if status == "200" || answer.get("error").is_some() => without_error(answer),
        Err(why) if status == "200" => Err(format!("the testbed's answer can't be read: {why}")),
        _ => Err(format!("the testbed says {status}: {}", body.trim())),
    }
}

/// An answer is an object, and one with an error in it is that error.
pub fn without_error(answer: Json) -> Result<Json, String> {
    match answer.get("error") {
        Some(Json::String(why)) if !why.is_empty() => Err(why.clone()),
        Some(_) => Err(format!("the testbed says {answer}")),
        None if answer.is_object() => Ok(answer),
        None => Err(format!("the testbed's answer isn't an object: {answer}")),
    }
}
