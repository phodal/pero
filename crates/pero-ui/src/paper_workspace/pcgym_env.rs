//! A PC-Gym environment observation names installed software. It is not a run.
use serde_json::Value;

pub(crate) const OBSERVATION_MAX_AGE_MS: u64 = 300_000;

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct PcgymSoftware {
    pub name: String,
    pub version: Option<String>,
    pub status: Option<&'static str>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct PcgymEnvironment {
    pub observed_at_ms: u64,
    pub matched: bool,
    pub python: String,
    pub platform: String,
    pub profile_id: String,
    pub software: Vec<PcgymSoftware>,
    pub missing: Vec<String>,
    pub required: Vec<String>,
}

pub(crate) fn environment_current(observed_at_ms: u64, now_ms: u64) -> bool {
    now_ms >= observed_at_ms && now_ms.saturating_sub(observed_at_ms) <= OBSERVATION_MAX_AGE_MS
}

pub(crate) fn parse_pcgym_environment(bytes: &[u8]) -> Result<PcgymEnvironment, &'static str> {
    if bytes.len() > 131_072 {
        return Err("paper.pcgym.env.invalid");
    }
    let value: Value = serde_json::from_slice(bytes).map_err(|_| "paper.pcgym.env.invalid")?;
    if value.get("schema").and_then(Value::as_str) != Some("pero.environment.inspection.v1")
        || value.get("method").and_then(Value::as_str) != Some("paper-agent.pcgym")
        || value.get("scope").and_then(Value::as_str) != Some("configured-interpreter")
        || value.get("evidence").and_then(Value::as_str) != Some("metadata_only")
    {
        return Err("paper.pcgym.env.invalid");
    }
    let observed_at_ms = value.get("observed_at_ms").and_then(Value::as_u64).ok_or("paper.pcgym.env.invalid")?;
    let matched = value.get("matched").and_then(Value::as_bool).ok_or("paper.pcgym.env.invalid")?;
    let missing = requirement_lines(value.get("missing"), 64)?;
    if matched != missing.is_empty() {
        return Err("paper.pcgym.env.invalid");
    }
    let profile = value.get("profile").ok_or("paper.pcgym.env.invalid")?;
    let profile_id = profile.get("id").and_then(Value::as_str).filter(|id| is_digest(id)).ok_or("paper.pcgym.env.invalid")?;
    let observed = profile.get("observation").ok_or("paper.pcgym.env.invalid")?;
    if observed.get("name").and_then(Value::as_str) != Some("paper-agent") {
        return Err("paper.pcgym.env.invalid");
    }
    let python = python_label(observed.get("python"))?;
    let system = bounded(observed.get("system"))?;
    let machine = bounded(observed.get("machine"))?;
    if !optional_digest(observed.get("interpreter_sha256")) {
        return Err("paper.pcgym.env.invalid");
    }
    let mut software = packages(observed.get("packages"))?;
    software.extend(native_programs(observed.get("native"))?);
    let requirements = value.get("requirements").ok_or("paper.pcgym.env.invalid")?;
    if requirements.get("method").and_then(Value::as_str) != Some("paper-agent.pcgym") {
        return Err("paper.pcgym.env.invalid");
    }
    let required = requirement_lines(requirements.get("required"), 64)?;
    if required.is_empty() {
        return Err("paper.pcgym.env.invalid");
    }
    let _preferred = requirement_lines(requirements.get("preferred"), 64)?;
    Ok(PcgymEnvironment {
        observed_at_ms,
        matched,
        python,
        platform: format!("{system} / {machine}"),
        profile_id: profile_id.to_string(),
        software,
        missing,
        required,
    })
}

fn packages(value: Option<&Value>) -> Result<Vec<PcgymSoftware>, &'static str> {
    let object = value.and_then(Value::as_object).ok_or("paper.pcgym.env.invalid")?;
    if object.len() > 128 {
        return Err("paper.pcgym.env.invalid");
    }
    let mut rows = Vec::new();
    for (name, version) in object {
        let name = bounded_text(name)?;
        let version = match version {
            Value::Null => None,
            Value::String(text) => Some(bounded_text(text)?),
            _ => return Err("paper.pcgym.env.invalid"),
        };
        rows.push(PcgymSoftware { name, version, status: None });
    }
    Ok(rows)
}

fn native_programs(value: Option<&Value>) -> Result<Vec<PcgymSoftware>, &'static str> {
    let object = value.and_then(Value::as_object).ok_or("paper.pcgym.env.invalid")?;
    if object.len() > 64 {
        return Err("paper.pcgym.env.invalid");
    }
    let mut rows = Vec::new();
    for (name, program) in object {
        let name = bounded_text(name)?;
        let status = program.get("status").and_then(Value::as_str).ok_or("paper.pcgym.env.invalid")?;
        let status = match status {
            "observed" => "observed",
            "missing" => "missing",
            "probe_failed" => "probe_failed",
            "unsupported" => "unsupported",
            _ => return Err("paper.pcgym.env.invalid"),
        };
        let version = match program.get("version") {
            Some(Value::Null) => None,
            Some(Value::String(text)) => Some(bounded_text(text)?),
            _ => return Err("paper.pcgym.env.invalid"),
        };
        if !optional_digest(program.get("sha256")) {
            return Err("paper.pcgym.env.invalid");
        }
        rows.push(PcgymSoftware { name, version, status: Some(status) });
    }
    Ok(rows)
}

fn requirement_lines(value: Option<&Value>, limit: usize) -> Result<Vec<String>, &'static str> {
    let items = value.and_then(Value::as_array).ok_or("paper.pcgym.env.invalid")?;
    if items.len() > limit {
        return Err("paper.pcgym.env.invalid");
    }
    items.iter().map(requirement_line).collect()
}

fn requirement_line(value: &Value) -> Result<String, &'static str> {
    match value.get("kind").and_then(Value::as_str) {
        Some("python") => {
            let major = value.get("major").and_then(Value::as_u64).ok_or("paper.pcgym.env.invalid")?;
            let minor = value.get("minor").and_then(Value::as_u64).ok_or("paper.pcgym.env.invalid")?;
            let patch = match value.get("patch") {
                Some(Value::Null) => None,
                Some(Value::Number(number)) => Some(number.as_u64().ok_or("paper.pcgym.env.invalid")?),
                _ => return Err("paper.pcgym.env.invalid"),
            };
            Ok(match patch {
                Some(patch) => format!("Python {major}.{minor}.{patch}"),
                None => format!("Python {major}.{minor}"),
            })
        }
        Some("package") => {
            let name = bounded(value.get("name"))?;
            match value.get("version") {
                Some(Value::Null) => Ok(name),
                Some(Value::String(version)) => Ok(format!("{name} == {}", bounded_text(version)?)),
                _ => Err("paper.pcgym.env.invalid"),
            }
        }
        Some("native") => {
            let name = bounded(value.get("name"))?;
            match value.get("sha256") {
                Some(Value::Null) => Ok(name),
                Some(Value::String(digest)) if is_digest(digest) => Ok(format!("{name} ({})", &digest[..12])),
                _ => Err("paper.pcgym.env.invalid"),
            }
        }
        Some("platform") => Ok(format!("{} / {}", bounded(value.get("system"))?, bounded(value.get("machine"))?)),
        Some("profile") => {
            let digest = value.get("digest").and_then(Value::as_str).filter(|digest| is_digest(digest)).ok_or("paper.pcgym.env.invalid")?;
            Ok(format!("Profile {}", &digest[..12]))
        }
        _ => Err("paper.pcgym.env.invalid"),
    }
}

fn python_label(value: Option<&Value>) -> Result<String, &'static str> {
    let value = value.ok_or("paper.pcgym.env.invalid")?;
    let major = value.get("major").and_then(Value::as_u64).ok_or("paper.pcgym.env.invalid")?;
    let minor = value.get("minor").and_then(Value::as_u64).ok_or("paper.pcgym.env.invalid")?;
    let patch = value.get("patch").and_then(Value::as_u64).ok_or("paper.pcgym.env.invalid")?;
    Ok(format!("{major}.{minor}.{patch}"))
}

fn bounded(value: Option<&Value>) -> Result<String, &'static str> {
    bounded_text(value.and_then(Value::as_str).ok_or("paper.pcgym.env.invalid")?)
}

fn bounded_text(value: &str) -> Result<String, &'static str> {
    if value.is_empty() || value.chars().count() > 4096 {
        Err("paper.pcgym.env.invalid")
    } else {
        Ok(value.to_string())
    }
}

fn optional_digest(value: Option<&Value>) -> bool {
    match value {
        Some(Value::Null) => true,
        Some(Value::String(text)) => is_digest(text),
        _ => false,
    }
}

fn is_digest(value: &str) -> bool {
    value.len() == 64 && value.bytes().all(|byte| byte.is_ascii_hexdigit() && !byte.is_ascii_uppercase())
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn report(matched: bool) -> String {
        let id = "ab".repeat(32);
        json!({
            "schema": "pero.environment.inspection.v1",
            "method": "paper-agent.pcgym",
            "scope": "configured-interpreter",
            "evidence": "metadata_only",
            "observed_at_ms": 1_000,
            "matched": matched,
            "missing": if matched { Vec::<Value>::new() } else { vec![json!({"kind":"package","name":"torch","version":null})] },
            "profile": {
                "id": id,
                "observation": {
                    "name": "paper-agent",
                    "python": {"major": 3, "minor": 12, "patch": 11},
                    "system": "Linux",
                    "machine": "x86_64",
                    "interpreter_sha256": null,
                    "packages": {"casadi": "3.6.0", "torch": null},
                    "native": {"solver": {"status": "probe_failed", "version": null, "sha256": null}}
                }
            },
            "requirements": {
                "method": "paper-agent.pcgym",
                "required": [
                    {"kind": "python", "major": 3, "minor": 12, "patch": null},
                    {"kind": "package", "name": "torch", "version": "2.0"}
                ],
                "preferred": []
            }
        })
        .to_string()
    }

    #[test]
    fn pcgym_environment_names_software_without_a_run() {
        let blocked = parse_pcgym_environment(report(false).as_bytes()).unwrap();
        assert!(!blocked.matched);
        assert_eq!(blocked.python, "3.12.11");
        assert_eq!(blocked.platform, "Linux / x86_64");
        assert_eq!(blocked.missing, vec!["torch".to_string()]);
        assert_eq!(blocked.required, vec!["Python 3.12".to_string(), "torch == 2.0".to_string()]);
        assert_eq!(blocked.software.len(), 3);
        assert!(blocked.software.iter().any(|item| item.name == "torch" && item.version.is_none()));
        assert!(blocked.software.iter().any(|item| item.status == Some("probe_failed")));
        assert!(environment_current(1_000, 1_000));
        assert!(!environment_current(1_000, 1_000 + OBSERVATION_MAX_AGE_MS + 1));
        assert!(!environment_current(5_000, 1_000));
        let ready = parse_pcgym_environment(report(true).as_bytes()).unwrap();
        assert!(ready.matched && ready.missing.is_empty());
        assert!(blocked.required.contains(&"Python 3.12".to_string()));
        assert!(blocked.required.contains(&"torch == 2.0".to_string()));
        assert!(parse_pcgym_environment(br#"{"schema":"pero.environment.inspection.v1","method":"control-lab.python-control"}"#).is_err());
        let mut empty = serde_json::from_str::<Value>(&report(false)).unwrap();
        empty["requirements"]["required"] = json!([]);
        assert!(parse_pcgym_environment(empty.to_string().as_bytes()).is_err());
        let mut components = serde_json::from_str::<Value>(&report(false)).unwrap();
        components["profile"]["observation"] = json!({"schema":"pero.software.components.v2","name":"paper-agent","system":"Linux","machine":"x86_64","components":{}});
        assert!(parse_pcgym_environment(components.to_string().as_bytes()).is_err());
        let mut changed: Value = serde_json::from_str(&report(false)).unwrap();
        changed["matched"] = json!(true);
        assert!(parse_pcgym_environment(changed.to_string().as_bytes()).is_err());
        changed = serde_json::from_str(&report(false)).unwrap();
        changed["evidence"] = json!("prepared");
        assert!(parse_pcgym_environment(changed.to_string().as_bytes()).is_err());
    }
}
