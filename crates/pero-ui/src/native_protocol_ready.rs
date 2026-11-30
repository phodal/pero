//! Opt-in local harness for protocol-ready window evidence.
//! Compiled only with `--features protocol-ready-harness` (not release/native alone).
//! Disabled unless `PERO_PROTOCOL_READY_NATIVE=1`, an absolute addr file, and a
//! ≥32-hex `PERO_PROTOCOL_READY_TOKEN` are set. Binds `127.0.0.1:0` only and
//! routes POSTs into the same `NativeApps.serve` the GPUI window holds.
//! Origin is fixed to `pero-app://paper-agent` (caller Origin ignored).

use crate::native_apps::NativeApps;
use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;
use wry::http::Request;

const APP_ORIGIN: &str = "pero-app://paper-agent";
const STREAM_TIMEOUT: Duration = Duration::from_secs(5);
static STARTED: AtomicBool = AtomicBool::new(false);

/// Start the loopback bridge when the opt-in env gate is set. No-op otherwise.
pub fn maybe_start(apps: NativeApps) {
    if std::env::var_os("PERO_PROTOCOL_READY_NATIVE").as_deref() != Some(std::ffi::OsStr::new("1")) {
        return;
    }
    let Ok(addr_file) = std::env::var("PERO_PROTOCOL_READY_ADDR_FILE") else {
        eprintln!("PERO_PROTOCOL_READY_NATIVE=1 requires PERO_PROTOCOL_READY_ADDR_FILE");
        return;
    };
    let addr_path = PathBuf::from(&addr_file);
    if !addr_path.is_absolute() {
        eprintln!("PERO_PROTOCOL_READY_ADDR_FILE must be absolute");
        return;
    }
    let Ok(token) = std::env::var("PERO_PROTOCOL_READY_TOKEN") else {
        eprintln!("PERO_PROTOCOL_READY_NATIVE=1 requires PERO_PROTOCOL_READY_TOKEN (≥32 hex)");
        return;
    };
    if !token_ok(&token) {
        eprintln!("PERO_PROTOCOL_READY_TOKEN must be ≥32 hexadecimal characters");
        return;
    }
    start(apps, addr_path, token);
}

fn token_ok(token: &str) -> bool {
    token.len() >= 32 && token.bytes().all(|b| b.is_ascii_hexdigit())
}

fn constant_time_eq(a: &[u8], b: &[u8]) -> bool {
    if a.len() != b.len() {
        return false;
    }
    let mut diff = 0_u8;
    for (left, right) in a.iter().zip(b.iter()) {
        diff |= left ^ right;
    }
    diff == 0
}

fn start(apps: NativeApps, addr_path: PathBuf, token: String) {
    if STARTED.swap(true, Ordering::SeqCst) {
        return;
    }
    spawn_bridge(apps, addr_path, token);
}

fn spawn_bridge(apps: NativeApps, addr_path: PathBuf, token: String) {
    std::thread::spawn(move || {
        if let Err(error) = serve_loop(apps, addr_path, token) {
            eprintln!("protocol-ready native bridge: {error:#}");
        }
    });
}

fn serve_loop(apps: NativeApps, addr_path: PathBuf, token: String) -> anyhow::Result<()> {
    let listener = TcpListener::bind("127.0.0.1:0")?;
    let addr = listener.local_addr()?;
    if let Some(parent) = addr_path.parent() {
        std::fs::create_dir_all(parent)?;
    }
    // Token stays in the process env only — never written to the addr file.
    let payload = serde_json::json!({
        "pid": std::process::id(),
        "addr": addr.to_string(),
        "adapter": "NativeApps.serve",
        "mode": "gpui-window-loopback",
        "path": "harness-loopback-not-wry-pero-app-scheme",
    });
    atomic_write_private(&addr_path, serde_json::to_vec_pretty(&payload)?)?;
    for stream in listener.incoming() {
        let mut stream = match stream {
            Ok(stream) => stream,
            Err(_) => continue,
        };
        let _ = stream.set_read_timeout(Some(STREAM_TIMEOUT));
        let _ = stream.set_write_timeout(Some(STREAM_TIMEOUT));
        if let Err(error) = handle_client(&apps, &mut stream, &token) {
            let status = if error.to_string().contains("unauthorized") {
                401
            } else {
                500
            };
            let body = error.to_string();
            let _ = write_http(&mut stream, status, "text/plain; charset=utf-8", body.as_bytes());
            // A refused request may still have unread body bytes. Closing with
            // them queued resets the connection and the caller loses the
            // status, so half-close and drain (bounded by the read timeout).
            let _ = stream.shutdown(std::net::Shutdown::Write);
            drain(&mut stream);
        }
    }
    Ok(())
}

fn drain(stream: &mut TcpStream) {
    let mut chunk = [0_u8; 4096];
    let mut total = 0_usize;
    while total <= 300_000 {
        match stream.read(&mut chunk) {
            Ok(0) | Err(_) => break,
            Ok(n) => total += n,
        }
    }
}

fn handle_client(apps: &NativeApps, stream: &mut TcpStream, token: &str) -> anyhow::Result<()> {
    let peer = stream.peer_addr()?;
    anyhow::ensure!(peer.ip().is_loopback(), "refused non-loopback peer");
    let mut buffer = Vec::new();
    let mut chunk = [0_u8; 4096];
    loop {
        let n = stream.read(&mut chunk)?;
        if n == 0 {
            break;
        }
        buffer.extend_from_slice(&chunk[..n]);
        if buffer.windows(4).any(|w| w == b"\r\n\r\n") {
            break;
        }
        anyhow::ensure!(buffer.len() <= 300_000, "request too large");
    }
    let (header_bytes, rest) = split_headers(&buffer)?;
    let header = std::str::from_utf8(header_bytes)?;
    let mut lines = header.split("\r\n");
    let request_line = lines
        .next()
        .ok_or_else(|| anyhow::anyhow!("missing request line"))?;
    let mut parts = request_line.split_whitespace();
    let method = parts.next().unwrap_or("");
    let path = parts.next().unwrap_or("");
    anyhow::ensure!(method == "POST", "method refused");
    anyhow::ensure!(path == "/host/capability", "path refused");
    let mut content_length = 0_usize;
    let mut authorization = None;
    for line in lines {
        let Some((name, value)) = line.split_once(':') else {
            continue;
        };
        let name = name.trim().to_ascii_lowercase();
        let value = value.trim();
        match name.as_str() {
            "content-length" => content_length = value.parse().unwrap_or(0),
            "authorization" => authorization = Some(value.to_owned()),
            // Caller Origin is ignored; serve always uses APP_ORIGIN.
            "origin" => {}
            _ => {}
        }
    }
    let expected = format!("Bearer {token}");
    let authorized = authorization
        .as_deref()
        .map(|value| constant_time_eq(value.as_bytes(), expected.as_bytes()))
        .unwrap_or(false);
    anyhow::ensure!(authorized, "unauthorized");
    anyhow::ensure!(content_length <= 256_000, "body too large");
    let mut body = rest.to_vec();
    while body.len() < content_length {
        let n = stream.read(&mut chunk)?;
        if n == 0 {
            break;
        }
        body.extend_from_slice(&chunk[..n]);
        anyhow::ensure!(body.len() <= 300_000, "body too large");
    }
    body.truncate(content_length);
    let request = Request::builder()
        .method("POST")
        .uri("pero-app://paper-agent/host/capability")
        .header("Origin", APP_ORIGIN)
        .header("Content-Type", "application/json")
        .body(body)?;
    let response = apps.serve("paper-agent", request);
    write_http(
        stream,
        response.status().as_u16(),
        response
            .headers()
            .get("Content-Type")
            .and_then(|value| value.to_str().ok())
            .unwrap_or("application/json"),
        response.body(),
    )
}

fn split_headers(buffer: &[u8]) -> anyhow::Result<(&[u8], &[u8])> {
    for i in 0..buffer.len().saturating_sub(3) {
        if &buffer[i..i + 4] == b"\r\n\r\n" {
            return Ok((&buffer[..i], &buffer[i + 4..]));
        }
    }
    Err(anyhow::anyhow!("incomplete headers"))
}

fn write_http(
    stream: &mut TcpStream,
    status: u16,
    content_type: &str,
    body: &[u8],
) -> anyhow::Result<()> {
    let reason = match status {
        200 => "OK",
        401 => "Unauthorized",
        403 => "Forbidden",
        404 => "Not Found",
        405 => "Method Not Allowed",
        _ => "Error",
    };
    let header = format!(
        "HTTP/1.1 {status} {reason}\r\nContent-Type: {content_type}\r\nContent-Length: {}\r\nCache-Control: no-store\r\nConnection: close\r\n\r\n",
        body.len()
    );
    stream.write_all(header.as_bytes())?;
    stream.write_all(body)?;
    stream.flush()?;
    Ok(())
}

fn atomic_write_private(path: &Path, bytes: Vec<u8>) -> anyhow::Result<()> {
    let tmp = path.with_extension("tmp");
    {
        use std::os::unix::fs::OpenOptionsExt;
        let mut file = std::fs::OpenOptions::new()
            .write(true)
            .create(true)
            .truncate(true)
            .mode(0o600)
            .open(&tmp)?;
        file.write_all(&bytes)?;
        file.sync_all()?;
    }
    std::fs::rename(&tmp, path)?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        std::fs::set_permissions(path, std::fs::Permissions::from_mode(0o600))?;
    }
    Ok(())
}

#[cfg(all(test, feature = "protocol-ready-harness"))]
mod tests {
    use super::*;
    use pero_contracts::HostEvent;
    use serde_json::{json, Value};
    use std::io::Write;
    use std::net::TcpStream;
    use std::sync::mpsc;
    use std::time::Duration;

    fn finish(apps: &NativeApps, requests: &mpsc::Receiver<String>, action: &str, forward: &Value) {
        let command: Value =
            serde_json::from_str(&requests.recv_timeout(Duration::from_secs(2)).unwrap()).unwrap();
        assert_eq!(command["action"], action);
        assert_eq!(command["request"], *forward);
        let mut reply = HostEvent::new(
            "apps_result",
            command["id"].as_str().map(str::to_owned),
            String::new(),
        );
        reply.data = json!({"ok":true,"value":{"state":"queued"}});
        assert!(apps.accept(&reply));
    }

    #[test]
    fn loopback_bridge_routes_corpus_into_native_apps_serve() {
        let dir = std::env::temp_dir().join(format!(
            "pero-protocol-ready-native-{}",
            std::process::id()
        ));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let addr_file = dir.join("addr.json");
        let token = "0123456789abcdef0123456789abcdef";

        let (host, requests) = mpsc::channel();
        let (events, _) = async_channel::unbounded();
        let apps = NativeApps::new(host, events, None);
        spawn_bridge(apps.clone(), addr_file.clone(), token.into());

        let addr = wait_addr(&addr_file);
        let written: Value = serde_json::from_slice(&std::fs::read(&addr_file).unwrap()).unwrap();
        assert!(written.get("token").is_none(), "token must not appear in addr file");
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let mode = std::fs::metadata(&addr_file).unwrap().permissions().mode() & 0o777;
            assert_eq!(mode, 0o600);
        }

        let corpus: Value = serde_json::from_str(include_str!(
            "../../../protocol/fixtures/protocol-ready/corpus.json"
        ))
        .unwrap();
        for case in corpus["dispatch"].as_array().unwrap() {
            let id = case["id"].as_str().unwrap();
            if id != "agent-status" && id != "agent-start-stays-local" {
                continue;
            }
            let body = serde_json::to_vec(&case["body"]).unwrap();
            let response_thread = std::thread::spawn({
                let addr = addr.clone();
                let token = token.to_owned();
                move || post_capability(&addr, &token, &body, Some("https://evil.example"))
            });
            finish(&apps, &requests, "agentrun", &case["forward"]);
            let (status, payload) = response_thread.join().unwrap();
            assert_eq!(status, 200, "{id}");
            assert_eq!(payload["state"], "queued", "{id}");
        }
        assert!(requests.try_recv().is_err());
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn wrong_token_is_refused() {
        let dir = std::env::temp_dir().join(format!(
            "pero-protocol-ready-native-deny-{}",
            std::process::id()
        ));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let addr_file = dir.join("addr.json");
        let token = "0123456789abcdef0123456789abcdef";
        let (host, requests) = mpsc::channel();
        let (events, _) = async_channel::unbounded();
        let apps = NativeApps::new(host, events, None);
        spawn_bridge(apps, addr_file.clone(), token.into());
        let addr = wait_addr(&addr_file);
        let (status, _) = post_capability(
            &addr,
            "ffffffffffffffffffffffffffffffff",
            br#"{"capability":"agent","operation":"status","input":{"runId":"run-1"}}"#,
            None,
        );
        assert_eq!(status, 401);
        assert!(requests.try_recv().is_err());
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn short_or_missing_token_does_not_start() {
        assert!(!token_ok("abc"));
        assert!(!token_ok("0123456789abcdef0123456789abcdeg"));
        assert!(token_ok("0123456789abcdef0123456789abcdef"));
        assert!(std::env::var_os("PERO_PROTOCOL_READY_NATIVE").is_none());
        let before = STARTED.load(Ordering::SeqCst);
        let (host, _) = mpsc::channel();
        let (events, _) = async_channel::unbounded();
        let apps = NativeApps::new(host, events, None);
        maybe_start(apps);
        assert_eq!(STARTED.load(Ordering::SeqCst), before);
    }

    #[test]
    fn bridge_stays_off_without_opt_in() {
        assert!(std::env::var_os("PERO_PROTOCOL_READY_NATIVE").is_none());
        let before = STARTED.load(Ordering::SeqCst);
        let (host, _) = mpsc::channel();
        let (events, _) = async_channel::unbounded();
        let apps = NativeApps::new(host, events, None);
        maybe_start(apps);
        assert_eq!(STARTED.load(Ordering::SeqCst), before);
    }

    fn wait_addr(path: &Path) -> String {
        let start = std::time::Instant::now();
        while start.elapsed() < Duration::from_secs(5) {
            if let Ok(bytes) = std::fs::read(path) {
                if let Ok(value) = serde_json::from_slice::<Value>(&bytes) {
                    if let Some(addr) = value["addr"].as_str() {
                        return addr.to_owned();
                    }
                }
            }
            std::thread::sleep(Duration::from_millis(20));
        }
        panic!("addr file was not written");
    }

    fn post_capability(
        addr: &str,
        token: &str,
        body: &[u8],
        origin: Option<&str>,
    ) -> (u16, Value) {
        let mut stream = TcpStream::connect(addr).unwrap();
        stream.set_read_timeout(Some(Duration::from_secs(5))).unwrap();
        let origin_header = origin
            .map(|value| format!("Origin: {value}\r\n"))
            .unwrap_or_default();
        let header = format!(
            "POST /host/capability HTTP/1.1\r\nHost: {addr}\r\n{origin_header}Authorization: Bearer {token}\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
            body.len()
        );
        stream.write_all(header.as_bytes()).unwrap();
        stream.write_all(body).unwrap();
        let mut response = Vec::new();
        stream.read_to_end(&mut response).unwrap();
        let text = String::from_utf8_lossy(&response);
        let status = text
            .lines()
            .next()
            .and_then(|line| line.split_whitespace().nth(1))
            .and_then(|code| code.parse().ok())
            .unwrap_or(0);
        let body = text.split("\r\n\r\n").nth(1).unwrap_or("{}");
        (status, serde_json::from_str(body).unwrap_or(json!({})))
    }
}
