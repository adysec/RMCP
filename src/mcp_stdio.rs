use anyhow::Result;
use serde_json::json;
use tokio::io::{AsyncRead, AsyncReadExt, AsyncWrite, AsyncWriteExt};
use crate::tools::ToolsRegistry;

/// Read bytes until the delimiter sequence is found and return the buffer including the delimiter
async fn read_until_double_crlf<R: AsyncRead + Unpin>(reader: &mut R) -> Result<Vec<u8>> {
    let mut buf = Vec::new();
    let mut window = [0u8; 4];
    loop {
        let mut byte = [0u8];
        let n = reader.read(&mut byte).await?;
        if n == 0 {
            return Err(anyhow::anyhow!("EOF while reading headers"));
        }
        buf.push(byte[0]);
        let l = buf.len();
        if l >= 4 {
            window.copy_from_slice(&buf[l-4..l]);
            if window == [13,10,13,10] { // \r\n\r\n
                break;
            }
        }
    }
    Ok(buf)
}

async fn read_content_length(headers: &[u8], reader: &mut (impl AsyncRead + Unpin)) -> Result<Vec<u8>> {
    // parse headers as UTF-8
    let s = String::from_utf8_lossy(headers);
    for line in s.lines() {
        let line = line.trim();
        if line.to_ascii_lowercase().starts_with("content-length:") {
            let parts: Vec<&str> = line.splitn(2, ':').collect();
            if parts.len() == 2 {
                let len: usize = parts[1].trim().parse()?;
                let mut buf = vec![0u8; len];
                reader.read_exact(&mut buf).await?;
                return Ok(buf);
            }
        }
    }
    Err(anyhow::anyhow!("Content-Length header not found"))
}

fn build_response(id: serde_json::Value, result: serde_json::Value) -> Vec<u8> {
    let body = json!({"jsonrpc":"2.0","id":id,"result":result}).to_string();
    let msg = format!("Content-Length: {}\r\n\r\n{}", body.len(), body);
    msg.into_bytes()
}

/// Serve MCP over provided reader/writer (stdio-like framing using Content-Length headers)
pub async fn serve_stdio<R, W>(mut reader: R, mut writer: W, registry: ToolsRegistry) -> Result<()>
where
    R: AsyncRead + Unpin,
    W: AsyncWrite + Unpin,
{
    loop {
        let headers = read_until_double_crlf(&mut reader).await?;
        let content = read_content_length(&headers, &mut reader).await?;
        let v: serde_json::Value = serde_json::from_slice(&content)?;
        // handle JSON-RPC request
        let method = v.get("method").and_then(|m| m.as_str()).unwrap_or("");
        let id = v.get("id").cloned().unwrap_or_else(|| serde_json::Value::Null);
        match method {
            "initialize" => {
                let result = json!({"server":"rmcp","version":env!("CARGO_PKG_VERSION")});
                let resp = build_response(id, result);
                writer.write_all(&resp).await?;
                writer.flush().await?;
            }
            "list_tools" => {
                let list = registry.list();
                let result = json!({"tools": list});
                let resp = build_response(id, result);
                writer.write_all(&resp).await?;
                writer.flush().await?;
            }
            "shutdown" => {
                let result = json!({});
                let resp = build_response(id, result);
                writer.write_all(&resp).await?;
                writer.flush().await?;
                break;
            }
            _ => {
                // unknown method -> respond with error
                let body = json!({"jsonrpc":"2.0","id":id,"error":{"code":-32601,"message":"Method not found"}}).to_string();
                let msg = format!("Content-Length: {}\r\n\r\n{}", body.len(), body);
                writer.write_all(msg.as_bytes()).await?;
                writer.flush().await?;
            }
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tools::{ToolsRegistry, core};
    use tokio::io::duplex;
    use tokio::io::{AsyncReadExt, AsyncWriteExt};

    #[tokio::test]
    async fn test_serve_initialize_and_list_tools() {
        let mut registry = ToolsRegistry::new();
        core::register_core_tools(&mut registry);

        // create a full-duplex in-memory pipe
        let (client_half, server_half) = duplex(4096);
        let (server_r, server_w) = tokio::io::split(server_half);
        let (mut client_r, mut client_w) = tokio::io::split(client_half);

        let reg_clone = registry.clone();
        let server_task = tokio::spawn(async move {
            serve_stdio(server_r, server_w, reg_clone).await.expect("serve");
        });

        // helper to send a request (borrows writer)
        async fn send_request(w: &mut (impl AsyncWriteExt + Unpin), method: &str, id: u64) {
            let body = json!({"jsonrpc":"2.0","id":id,"method":method,"params":{}}).to_string();
            let msg = format!("Content-Length: {}\r\n\r\n{}", body.len(), body);
            w.write_all(msg.as_bytes()).await.expect("write");
            w.flush().await.expect("flush");
        }

        // helper to read response (borrows reader)
        async fn read_response(r: &mut (impl AsyncReadExt + Unpin)) -> serde_json::Value {
            // read headers
            let mut headers = Vec::new();
            let mut buf = [0u8;1];
            loop {
                let n = r.read(&mut buf).await.expect("read");
                assert!(n>0);
                headers.push(buf[0]);
                let l = headers.len();
                if l>=4 && &headers[l-4..l] == b"\r\n\r\n" { break; }
            }
            let sstr = String::from_utf8_lossy(&headers);
            let mut content_len = 0usize;
            for line in sstr.lines() { if line.to_ascii_lowercase().starts_with("content-length:") { content_len = line.splitn(2,':').nth(1).unwrap().trim().parse().unwrap(); } }
            let mut body = vec![0u8; content_len];
            r.read_exact(&mut body).await.expect("read body");
            serde_json::from_slice(&body).expect("parse json")
        }

        // send initialize
        send_request(&mut client_w, "initialize", 1).await;
        let resp: serde_json::Value = read_response(&mut client_r).await;
        assert_eq!(resp.get("result").and_then(|r: &serde_json::Value| r.get("server")).and_then(|s| s.as_str()).unwrap(), "rmcp");

        // send list_tools
        send_request(&mut client_w, "list_tools", 2).await;
        let resp2: serde_json::Value = read_response(&mut client_r).await;
        let tools = resp2.get("result").and_then(|r: &serde_json::Value| r.get("tools")).and_then(|t| t.as_array()).unwrap();
        let names: Vec<String> = tools.iter().filter_map(|v| v.as_str().map(|s| s.to_string())).collect();
        assert!(names.contains(&"list_projects".to_string()));

        // shutdown
        send_request(&mut client_w, "shutdown", 3).await;
        let _ = read_response(&mut client_r).await;

        server_task.await.expect("server join");
    }
}
