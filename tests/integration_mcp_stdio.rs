use assert_cmd::prelude::*; // Add methods on commands
use std::io::{Read, Write};
use std::process::{Command, Stdio};
use std::time::Duration;
use serde_json::Value;

fn send_msg(w: &mut impl Write, method: &str, id: u64) -> std::io::Result<()> {
    let body = serde_json::json!({"jsonrpc":"2.0","id":id,"method":method,"params":{}}).to_string();
    let msg = format!("Content-Length: {}\r\n\r\n{}", body.len(), body);
    w.write_all(msg.as_bytes())?;
    w.flush()?;
    Ok(())
}

fn read_response(r: &mut impl Read) -> std::io::Result<Value> {
    // read headers byte-by-byte until \r\n\r\n
    let mut headers = Vec::new();
    let mut buf = [0u8;1];
    loop {
        r.read_exact(&mut buf)?;
        headers.push(buf[0]);
        let l = headers.len();
        if l >= 4 && &headers[l-4..l] == b"\r\n\r\n" { break; }
    }
    let s = String::from_utf8_lossy(&headers);
    let mut content_len = 0usize;
    for line in s.lines() {
        if line.to_ascii_lowercase().starts_with("content-length:") {
            content_len = line.splitn(2,':').nth(1).unwrap().trim().parse().unwrap();
        }
    }
    let mut body = vec![0u8; content_len];
    r.read_exact(&mut body)?;
    Ok(serde_json::from_slice(&body).unwrap())
}

#[test]
fn integration_stdio_initialize_list_tools_shutdown() -> Result<(), Box<dyn std::error::Error>> {
    // spawn the binary
    let mut cmd = Command::cargo_bin("rmcp")?;
    let mut child = cmd.arg("serve").arg("test").stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::null()).spawn()?;

    // Give server a moment to start
    std::thread::sleep(Duration::from_millis(200));

    let mut stdin = child.stdin.take().expect("child stdin");
    let mut stdout = child.stdout.take().expect("child stdout");

    send_msg(&mut stdin, "initialize", 1)?;
    let resp = read_response(&mut stdout)?;
    assert_eq!(resp.get("result").and_then(|r| r.get("server")).and_then(|s| s.as_str()).unwrap(), "rmcp");

    send_msg(&mut stdin, "list_tools", 2)?;
    let resp2 = read_response(&mut stdout)?;
    let tools = resp2.get("result").and_then(|r| r.get("tools")).and_then(|t| t.as_array()).unwrap();
    let names: Vec<String> = tools.iter().filter_map(|v| v.as_str().map(|s| s.to_string())).collect();
    assert!(names.contains(&"list_projects".to_string()));

    send_msg(&mut stdin, "shutdown", 3)?;
    let _ = read_response(&mut stdout)?;

    // wait for child to exit
    let status = child.wait()?;
    assert!(status.success());

    Ok(())
}
