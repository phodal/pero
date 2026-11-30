use pero_runtime::local_worker::WorkerOrigin;
use ring::rand::SecureRandom;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use std::{fs, path::Path};

#[derive(Clone, Serialize, Deserialize)]
struct DeviceFile {
    device_id: String,
    request_id: String,
    enrollment_secret: String,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct EnrollmentSpec {
    name: String,
    projects: Vec<String>,
    capabilities: Vec<PairCapability>,
}

#[derive(Serialize, Deserialize)]
struct PairCapability {
    project_id: String,
    workspace_key: String,
    agent_id: String,
}

pub fn run() -> Result<(), String> {
    if std::env::var("PERO_OPERATOR_TOKEN")
        .ok()
        .is_some_and(|value| !value.is_empty())
    {
        return Err("Operator token cannot confirm machine pairing".into());
    }
    let spec = parse_spec(
        &fs::read(required("PERO_PAIRING_SPEC")?)
            .map_err(|_| "Pairing enrollment is unavailable")?,
    )?;
    let device = load_or_create_device(Path::new(&required("PERO_WORKER_DEVICE")?))?;
    let body = pairing_body("", &required("PERO_PAIRING_CODE")?, true, &device, &spec)?;
    let receipt = post_pairing(&required("PERO_CLOUD_URL")?, &body)?;
    serde_json::to_writer(std::io::stdout().lock(), &receipt)
        .map_err(|_| "Unable to write pairing receipt")?;
    println!();
    Ok(())
}

fn required(name: &str) -> Result<String, String> {
    std::env::var(name)
        .ok()
        .filter(|value| !value.trim().is_empty())
        .ok_or_else(|| format!("Set {name}"))
}

fn parse_spec(bytes: &[u8]) -> Result<EnrollmentSpec, String> {
    serde_json::from_slice(bytes).map_err(|_| "Invalid pairing enrollment".into())
}

fn pairing_body(
    operator_token: &str,
    code: &str,
    confirmed: bool,
    device: &DeviceFile,
    spec: &EnrollmentSpec,
) -> Result<Value, String> {
    if !operator_token.is_empty() {
        return Err("Operator token cannot confirm machine pairing".into());
    }
    if !confirmed || code.is_empty() {
        return Err("Machine pairing requires confirmation".into());
    }
    Ok(json!({
        "code": code,
        "confirmed": true,
        "device_id": device.device_id,
        "request_id": device.request_id,
        "name": spec.name,
        "projects": spec.projects,
        "capabilities": spec.capabilities,
        "enrollment_secret": device.enrollment_secret,
    }))
}

fn load_or_create_device(path: &Path) -> Result<DeviceFile, String> {
    if path.exists() {
        let device: DeviceFile =
            serde_json::from_slice(&fs::read(path).map_err(|_| "Device identity is unavailable")?)
                .map_err(|_| "Device identity is invalid")?;
        if device.device_id.is_empty()
            || device.request_id.is_empty()
            || device.enrollment_secret.len() != 64
        {
            return Err("Device identity is invalid".into());
        }
        return Ok(device);
    }
    let device = DeviceFile {
        device_id: uuid::Uuid::new_v4().to_string(),
        request_id: uuid::Uuid::new_v4().to_string(),
        enrollment_secret: random_hex(32)?,
    };
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).map_err(|_| "Device identity could not be saved")?;
    }
    let encoded = serde_json::to_vec(&device).map_err(|_| "Device identity could not be saved")?;
    let temporary = path.with_extension("tmp");
    fs::write(&temporary, encoded).map_err(|_| "Device identity could not be saved")?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        fs::set_permissions(&temporary, fs::Permissions::from_mode(0o600))
            .map_err(|_| "Device identity could not be saved")?;
    }
    fs::rename(&temporary, path).map_err(|_| "Device identity could not be saved")?;
    Ok(device)
}

fn random_hex(bytes: usize) -> Result<String, String> {
    let mut buf = vec![0u8; bytes];
    ring::rand::SystemRandom::new()
        .fill(&mut buf)
        .map_err(|_| "Unable to create pairing secret")?;
    Ok(buf.iter().map(|byte| format!("{byte:02x}")).collect())
}

fn post_pairing(origin: &str, body: &Value) -> Result<Value, String> {
    let url = WorkerOrigin::parse(origin)?
        .into_url()
        .join("/api/pair/v1/workers")
        .map_err(|_| "Invalid pairing route")?;
    let client = reqwest::blocking::Client::builder()
        .timeout(std::time::Duration::from_secs(10))
        .redirect(reqwest::redirect::Policy::none())
        .build()
        .map_err(|_| "Cloud connection failed")?;
    let response = client
        .post(url)
        .json(body)
        .send()
        .map_err(|_| "Cloud connection failed".to_string())?;
    let status = response.status();
    if !status.is_success() {
        return Err(format!(
            "Machine pairing was rejected ({})",
            status.as_u16()
        ));
    }
    response
        .json()
        .map_err(|_| "Invalid pairing receipt".into())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn device() -> DeviceFile {
        DeviceFile {
            device_id: "device-1".into(),
            request_id: "request-1".into(),
            enrollment_secret: "ab".repeat(32),
        }
    }

    fn spec() -> EnrollmentSpec {
        parse_spec(br#"{"name":"Lab machine","projects":["lab"],"capabilities":[{"project_id":"lab","workspace_key":"repo","agent_id":"fixture"}]}"#).unwrap()
    }

    #[test]
    fn operator_token_cannot_confirm_pairing() {
        let error = pairing_body("operator-secret", "code", true, &device(), &spec()).unwrap_err();
        assert!(error.contains("Operator token"));
    }

    #[test]
    fn unconfirmed_pairing_is_refused() {
        assert!(pairing_body("", "code", false, &device(), &spec()).is_err());
    }

    #[test]
    fn confirmation_keeps_the_device_and_omits_the_operator_token() {
        let body = pairing_body("", "code", true, &device(), &spec()).unwrap();
        assert_eq!(body["confirmed"], true);
        assert_eq!(body["device_id"], "device-1");
        assert!(body.get("operator_token").is_none());
        assert!(!body.to_string().contains("operator"));
    }

    #[test]
    fn enrollment_spec_rejects_an_operator_token() {
        assert!(parse_spec(
            br#"{"name":"Lab machine","projects":["lab"],"capabilities":[],"operator_token":"x"}"#
        )
        .is_err());
    }

    #[test]
    fn device_file_keeps_one_identity() {
        let dir = std::env::temp_dir().join(format!("pero-pair-{}", uuid::Uuid::new_v4()));
        fs::create_dir(&dir).unwrap();
        let path = dir.join("device.json");
        let first = load_or_create_device(&path).unwrap();
        let second = load_or_create_device(&path).unwrap();
        assert_eq!(first.device_id, second.device_id);
        assert_eq!(first.request_id, second.request_id);
        assert_eq!(first.enrollment_secret, second.enrollment_secret);
        let _ = fs::remove_dir_all(&dir);
    }
}
