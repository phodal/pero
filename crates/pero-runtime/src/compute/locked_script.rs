//! Authorized Python execution for one frozen script. There is no command
//! field: the host supplies bytes, and the invocation is always `python -I`.
use super::MethodInvocation;
use crate::environments::ContentDigest;
use sha2::{Digest, Sha256};
use std::path::Path;

const MAX_SCRIPT_BYTES: usize = 1024 * 1024;
const MAX_INPUTS: usize = 32;
const MAX_OUTPUTS: usize = 32;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ImmutableInput {
    name: String,
    digest: ContentDigest,
}

impl ImmutableInput {
    pub fn name(&self) -> &str {
        &self.name
    }
    pub fn digest(&self) -> &ContentDigest {
        &self.digest
    }
}

/// A uv.lock digest. requirements.txt alone is not a locked environment.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LockedEnvironment {
    lock_digest: ContentDigest,
}

impl LockedEnvironment {
    pub fn lock_digest(&self) -> &ContentDigest {
        &self.lock_digest
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AuthorizedScript {
    script_digest: ContentDigest,
    environment: LockedEnvironment,
    inputs: Vec<ImmutableInput>,
    outputs: Vec<String>,
}

impl AuthorizedScript {
    pub fn script_digest(&self) -> &ContentDigest {
        &self.script_digest
    }
    pub fn environment(&self) -> &LockedEnvironment {
        &self.environment
    }
    pub fn inputs(&self) -> &[ImmutableInput] {
        &self.inputs
    }
    pub fn outputs(&self) -> &[String] {
        &self.outputs
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum OutputState {
    Present(ContentDigest),
    Missing,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ManifestEntry {
    name: String,
    state: OutputState,
}

impl ManifestEntry {
    pub fn name(&self) -> &str {
        &self.name
    }
    pub fn state(&self) -> &OutputState {
        &self.state
    }
}

pub struct ScriptSource<'a> {
    pub script: &'a [u8],
    pub uv_lock: Option<&'a [u8]>,
    pub requirements: Option<&'a [u8]>,
    pub inputs: &'a [(&'a str, &'a [u8])],
    pub output_names: &'a [&'a str],
}

fn sha256(bytes: &[u8]) -> ContentDigest {
    format!("{:x}", Sha256::digest(bytes)).try_into().unwrap()
}

fn file_name(name: &str) -> Result<String, String> {
    if name.is_empty()
        || name.len() > 128
        || matches!(name, "script.py" | "uv.lock")
        || !name
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b"-_.".contains(&b))
        || name.starts_with('.')
    {
        return Err(format!(
            "Output and input names must be relative file names: {name}"
        ));
    }
    Ok(name.to_owned())
}

/// Admit one frozen script. A requirements file is not used when a uv lock is
/// present, and it is refused when the lock is absent.
pub fn admit(source: ScriptSource<'_>) -> Result<AuthorizedScript, String> {
    if source.script.is_empty() || source.script.len() > MAX_SCRIPT_BYTES {
        return Err("Authorized script must be between 1 byte and 1 MiB".into());
    }
    if source.script.contains(&0) {
        return Err("Authorized script must be text".into());
    }
    let lock = match (source.uv_lock, source.requirements) {
        (Some(lock), _) if !lock.is_empty() => lock,
        (Some(_), _) => return Err("uv.lock is empty".into()),
        (None, Some(_)) => {
            return Err("uv.lock is required; requirements.txt is not a locked environment".into());
        }
        (None, None) => return Err("uv.lock is required".into()),
    };
    if source.output_names.is_empty()
        || source.inputs.len() > MAX_INPUTS
        || source.output_names.len() > MAX_OUTPUTS
    {
        return Err("A locked script declares 1 to 32 outputs and at most 32 inputs".into());
    }
    let mut inputs = Vec::with_capacity(source.inputs.len());
    let mut seen = Vec::new();
    for (name, bytes) in source.inputs {
        let name = file_name(name)?;
        if seen.iter().any(|existing: &String| existing == &name) {
            return Err(format!("Input {name} is repeated"));
        }
        seen.push(name.clone());
        inputs.push(ImmutableInput {
            name,
            digest: sha256(bytes),
        });
    }
    let mut outputs = Vec::with_capacity(source.output_names.len());
    for name in source.output_names {
        let name = file_name(name)?;
        if outputs.iter().any(|existing: &String| existing == &name)
            || seen.iter().any(|existing| existing == &name)
        {
            return Err(format!("Output {name} collides with another frozen name"));
        }
        outputs.push(name);
    }
    Ok(AuthorizedScript {
        script_digest: sha256(source.script),
        environment: LockedEnvironment {
            lock_digest: sha256(lock),
        },
        inputs,
        outputs,
    })
}

/// The worker launches this interpreter directly. Arguments are not a shell command.
pub fn invocation(python: &Path, directory: &Path) -> MethodInvocation {
    MethodInvocation {
        program: python.to_path_buf(),
        arguments: vec!["-I".into(), "-B".into(), "script.py".into()],
        directory: directory.to_path_buf(),
    }
}

/// Declared outputs only. A name without bytes stays missing and is not success.
pub fn output_manifest<'a>(
    script: &AuthorizedScript,
    observed: &[(&'a str, Option<&'a [u8]>)],
) -> Vec<ManifestEntry> {
    script
        .outputs
        .iter()
        .map(|name| {
            let state = observed
                .iter()
                .find(|(observed_name, _)| observed_name == name)
                .and_then(|(_, bytes)| bytes.map(sha256))
                .map(OutputState::Present)
                .unwrap_or(OutputState::Missing);
            ManifestEntry {
                name: name.clone(),
                state,
            }
        })
        .collect()
}

#[cfg_attr(not(test), allow(dead_code))]
pub fn manifest_complete(entries: &[ManifestEntry]) -> bool {
    !entries.is_empty()
        && entries
            .iter()
            .all(|entry| matches!(entry.state, OutputState::Present(_)))
}

pub struct StagedScript {
    pub invocation: MethodInvocation,
    pub expected: Vec<(String, ContentDigest)>,
}

/// Write the admitted bytes into an attempt directory and return the local invocation.
/// The caller passes the interpreter path; this does not search PATH or accept a command.
pub fn stage(
    directory: &Path,
    python: &Path,
    admitted: &AuthorizedScript,
    script: &[u8],
    uv_lock: &[u8],
    inputs: &[(&str, &[u8])],
) -> Result<StagedScript, String> {
    if sha256(script) != admitted.script_digest
        || sha256(uv_lock) != admitted.environment.lock_digest
    {
        return Err("Script or uv.lock bytes do not match the admitted digests".into());
    }
    if inputs.len() != admitted.inputs.len() {
        return Err("Staged inputs do not match the admitted set".into());
    }
    std::fs::create_dir_all(directory).map_err(|e| e.to_string())?;
    std::fs::write(directory.join("script.py"), script).map_err(|e| e.to_string())?;
    std::fs::write(directory.join("uv.lock"), uv_lock).map_err(|e| e.to_string())?;
    let mut expected = vec![
        ("script.py".into(), admitted.script_digest.clone()),
        ("uv.lock".into(), admitted.environment.lock_digest.clone()),
    ];
    for admitted_input in &admitted.inputs {
        let bytes = inputs
            .iter()
            .find(|(name, _)| *name == admitted_input.name)
            .map(|(_, bytes)| *bytes)
            .ok_or_else(|| format!("Missing admitted input {}", admitted_input.name))?;
        if sha256(bytes) != admitted_input.digest {
            return Err(format!(
                "Input {} does not match its admitted digest",
                admitted_input.name
            ));
        }
        std::fs::write(directory.join(&admitted_input.name), bytes).map_err(|e| e.to_string())?;
        expected.push((admitted_input.name.clone(), admitted_input.digest.clone()));
    }
    Ok(StagedScript {
        invocation: invocation(python, directory),
        expected,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn source<'a>(
        script: &'a [u8],
        lock: Option<&'a [u8]>,
        requirements: Option<&'a [u8]>,
    ) -> ScriptSource<'a> {
        ScriptSource {
            script,
            uv_lock: lock,
            requirements,
            inputs: &[("sample.txt", b"locked\n")],
            output_names: &["value.txt", "trace.txt"],
        }
    }

    #[test]
    fn locked_script_admission_prefers_uv_and_keeps_missing_outputs_missing() {
        let script = b"print('ok')\n";
        let lock = b"version = 1\n";
        let cases = [
            (
                "uv lock",
                source(script, Some(lock), Some(b"numpy\n")),
                true,
            ),
            (
                "requirements only",
                source(script, None, Some(b"numpy\n")),
                false,
            ),
            ("no environment", source(script, None, None), false),
            ("empty lock", source(script, Some(b""), None), false),
            ("empty script", source(b"", Some(lock), None), false),
        ];
        for (name, source, ok) in cases {
            assert_eq!(admit(source).is_ok(), ok, "{name}");
        }
        let admitted = admit(source(script, Some(lock), Some(b"numpy\n"))).unwrap();
        assert_eq!(admitted.environment.lock_digest(), &sha256(lock));
        assert_ne!(admitted.environment.lock_digest(), &sha256(b"numpy\n"));
        let launch = invocation(Path::new("/usr/bin/python3"), Path::new("/tmp/attempt"));
        assert_eq!(launch.arguments, ["-I", "-B", "script.py"]);
        assert!(
            !launch
                .arguments
                .iter()
                .any(|arg| arg.contains("sh") || arg == "-c")
        );
        let present = b"locked\n";
        let manifest = output_manifest(
            &admitted,
            &[
                ("value.txt", Some(present.as_slice())),
                ("trace.txt", None),
                ("extra.txt", Some(b"no")),
            ],
        );
        assert_eq!(manifest.len(), 2);
        assert_eq!(manifest[0].state(), &OutputState::Present(sha256(present)));
        assert_eq!(manifest[1].state(), &OutputState::Missing);
        assert!(!manifest_complete(&manifest));
        let complete = output_manifest(
            &admitted,
            &[
                ("value.txt", Some(present.as_slice())),
                ("trace.txt", Some(b"done")),
            ],
        );
        assert!(manifest_complete(&complete));
    }

    #[test]
    #[cfg(unix)]
    fn authorized_script_runs_through_the_local_process_owner() {
        use crate::compute::{LocalOwner, ProcessOwner};
        use crate::environments::*;
        use std::path::PathBuf;
        use std::time::{Duration, Instant};
        let python = std::process::Command::new("python3")
            .arg("-c")
            .arg("import sys; print(sys.executable)")
            .output()
            .ok()
            .filter(|output| output.status.success())
            .and_then(|output| String::from_utf8(output.stdout).ok())
            .map(|path| PathBuf::from(path.trim()));
        let Some(python) = python
            .filter(|path| path.is_file())
            .and_then(|path| path.canonicalize().ok())
        else {
            panic!("python3 is required to execute an admitted script");
        };
        let script = b"from pathlib import Path\nPath('value.txt').write_text(Path('sample.txt').read_text())\n";
        let lock = b"version = 1\nname = \"admitted\"\n";
        let admitted = admit(ScriptSource {
            script,
            uv_lock: Some(lock),
            requirements: None,
            inputs: &[("sample.txt", b"locked\n")],
            output_names: &["value.txt", "trace.txt"],
        })
        .unwrap();
        let root = std::env::temp_dir().join(format!("pero-locked-{}", uuid::Uuid::new_v4()));
        std::fs::create_dir(&root).unwrap();
        let staged = stage(
            &root,
            &python,
            &admitted,
            script,
            lock,
            &[("sample.txt", b"locked\n")],
        )
        .unwrap();
        assert!(
            stage(
                &root,
                &python,
                &admitted,
                b"print(1)\n",
                lock,
                &[("sample.txt", b"locked\n")]
            )
            .is_err()
        );
        let mut owner = LocalOwner::adopt(
            python,
            ResourceRef {
                owner: "host".to_owned().try_into().unwrap(),
                kind: "process-space".to_owned().try_into().unwrap(),
                scope: "local".to_owned().try_into().unwrap(),
                id: "workspace".to_owned().try_into().unwrap(),
            },
            "test-boot".to_owned().try_into().unwrap(),
        )
        .unwrap();
        let mut execution = owner
            .launch(
                &"attempt".to_owned().try_into().unwrap(),
                &staged.invocation,
            )
            .unwrap();
        let deadline = Instant::now() + Duration::from_secs(30);
        loop {
            if let Some(status) = execution.process.try_wait().unwrap() {
                assert!(status.success(), "{status}");
                break;
            }
            assert!(Instant::now() < deadline, "admitted script did not finish");
            std::thread::sleep(Duration::from_millis(20));
        }
        let value = std::fs::read(root.join("value.txt")).unwrap();
        let manifest = output_manifest(
            &admitted,
            &[("value.txt", Some(value.as_slice())), ("trace.txt", None)],
        );
        assert_eq!(
            manifest[0].state(),
            &OutputState::Present(sha256(b"locked\n"))
        );
        assert_eq!(manifest[1].state(), &OutputState::Missing);
        assert!(!manifest_complete(&manifest));
        drop(execution);
        std::fs::remove_dir_all(root).unwrap();
    }
}
