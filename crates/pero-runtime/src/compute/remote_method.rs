//! Fixed numerical method inputs. This is a bounded method, not a command API.
use super::{
    MethodInvocation, SshTransport, StageInput, StagedFile,
    locked_script::{AuthorizedScript, ScriptSource, admit, invocation},
};
use crate::environments::ContentDigest;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::path::Path;

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(try_from = "QuadratureInput")]
pub struct Quadrature {
    samples: u32,
    repetitions: u32,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct QuadratureInput {
    samples: u32,
    repetitions: u32,
}
impl TryFrom<QuadratureInput> for Quadrature {
    type Error = String;
    fn try_from(value: QuadratureInput) -> Result<Self, String> {
        if !(1_000..=10_000_000).contains(&value.samples)
            || !(1..=100_000).contains(&value.repetitions)
        {
            return Err(
                "Quadrature needs 1,000–10,000,000 samples and 1–100,000 repetitions".into(),
            );
        }
        Ok(Self {
            samples: value.samples,
            repetitions: value.repetitions,
        })
    }
}
impl Quadrature {
    pub fn samples(&self) -> u32 {
        self.samples
    }
    pub fn repetitions(&self) -> u32 {
        self.repetitions
    }
}
/// Bundled Host-owned entrypoint; the App cannot replace it or supply code.
pub const QUADRATURE: &str = include_str!("quadrature.py");

const QUADRATURE_LOCK: &[u8] = include_bytes!("quadrature/uv.lock");
const QUADRATURE_PROJECT: &[u8] = include_bytes!("quadrature/pyproject.toml");
const QUADRATURE_LICENSE: &[u8] = include_bytes!("quadrature/LICENSE");

pub struct LockedQuadrature {
    method: AuthorizedScript,
    input: StageInput,
}

impl LockedQuadrature {
    pub fn admit(input: &Quadrature, python_version: &str) -> Result<Self, String> {
        let mut version = python_version.split('.');
        let major = version.next().and_then(|part| part.parse::<u16>().ok());
        let minor = version.next().and_then(|part| part.parse::<u16>().ok());
        if !major.zip(minor).is_some_and(|observed| observed >= (3, 9)) {
            return Err("The quadrature lock requires Python 3.9 or later".into());
        }
        let bytes = serde_json::to_vec(input).map_err(|error| error.to_string())?;
        let method = admit(ScriptSource {
            script: QUADRATURE.as_bytes(),
            uv_lock: Some(QUADRATURE_LOCK),
            requirements: None,
            inputs: &[("input.json", &bytes)],
            output_names: &["result.json"],
        })?;
        let input = StageInput {
            name: method.inputs()[0].name().into(),
            sha256: method.inputs()[0].digest().clone(),
            size: bytes.len() as u64,
            bytes,
        };
        Ok(Self { method, input })
    }

    pub fn expected(&self) -> Vec<(String, ContentDigest)> {
        vec![
            ("script.py".into(), self.method.script_digest().clone()),
            (
                "uv.lock".into(),
                self.method.environment().lock_digest().clone(),
            ),
            (
                "pyproject.toml".into(),
                format!("{:x}", Sha256::digest(QUADRATURE_PROJECT))
                    .try_into()
                    .unwrap(),
            ),
            (
                "LICENSE".into(),
                format!("{:x}", Sha256::digest(QUADRATURE_LICENSE))
                    .try_into()
                    .unwrap(),
            ),
            (self.input.name.clone(), self.input.sha256.clone()),
        ]
    }

    pub fn stage(&self, transport: &SshTransport, directory: &Path) -> Result<(), String> {
        let method_files = [
            ("script.py", QUADRATURE.as_bytes()),
            ("uv.lock", QUADRATURE_LOCK),
            ("pyproject.toml", QUADRATURE_PROJECT),
            ("LICENSE", QUADRATURE_LICENSE),
        ]
        .into_iter()
        .map(|(name, bytes)| StagedFile {
            name: name.into(),
            bytes: bytes.to_owned(),
            executable: false,
        })
        .collect();
        transport.stage_selected(
            directory,
            method_files,
            None,
            std::slice::from_ref(&self.input),
            &["input.json"],
        )
    }

    pub fn invocation(directory: &Path) -> MethodInvocation {
        invocation(Path::new("python3"), directory)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn quadrature_freezes_the_license_with_its_project() {
        let input = Quadrature {
            samples: 1000,
            repetitions: 1,
        };
        let method = LockedQuadrature::admit(&input, "3.12.0").unwrap();
        let expected = method.expected();
        let license: ContentDigest = format!("{:x}", Sha256::digest(QUADRATURE_LICENSE))
            .try_into()
            .unwrap();
        assert!(expected.contains(&("LICENSE".into(), license)));
    }
}
