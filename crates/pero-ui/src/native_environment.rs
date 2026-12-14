//! Read the configured PC-Gym interpreter. This call does not install or start it.
use anyhow::anyhow;
use wry::http::Request;

impl super::NativeApps {
    pub(crate) fn inspect_pcgym(&self) -> anyhow::Result<Vec<u8>> {
        let request = Request::builder()
            .method("POST")
            .uri("pero-app://paper-agent/host/environment")
            .header("Content-Type", "application/json")
            .header("Origin", "pero-app://paper-agent")
            .body(br#"{"target":"paper-agent.pcgym"}"#.to_vec())?;
        let response = self.serve("paper-agent", request);
        let status = response.status().as_u16();
        let bytes = response.into_body();
        if (200..300).contains(&status) {
            return Ok(bytes);
        }
        let message: String = String::from_utf8_lossy(&bytes).chars().take(600).collect();
        let message = message.trim();
        Err(anyhow!("{status} {}", if message.is_empty() { "Environment inspection failed" } else { message }))
    }
}
