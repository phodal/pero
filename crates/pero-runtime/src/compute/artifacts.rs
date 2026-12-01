//! Large outputs and project dataset versions stay references. Bytes are copied
//! only when the transport already returned them.
use super::CollectedFile;
use crate::environments::{ContentDigest, Identity};
use sha2::{Digest, Sha256};

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CollectedReceipt {
    pub path: String,
    pub sha256: ContentDigest,
    pub reference: String,
    pub copied: bool,
    pub bytes: Vec<u8>,
}

pub fn receive_output(attempt: &str, file: &CollectedFile) -> Result<CollectedReceipt, String> {
    let reference = format!("compute:{attempt}:{}", file.sha256.as_str());
    if file.retained_remote {
        if !file.bytes.is_empty() {
            return Err("A large output reference included bytes; it was not stored".into());
        }
        return Ok(CollectedReceipt {
            path: file.name.clone(),
            sha256: file.sha256.clone(),
            reference,
            copied: false,
            bytes: Vec::new(),
        });
    }
    if format!("{:x}", Sha256::digest(&file.bytes)) != file.sha256.as_str() {
        return Err("Collected output digest does not match its bytes".into());
    }
    Ok(CollectedReceipt {
        path: file.name.clone(),
        sha256: file.sha256.clone(),
        reference,
        copied: true,
        bytes: file.bytes.clone(),
    })
}

/// A dataset version remains at the authorized location. The reference names
/// the version and does not carry the location or the bytes.
pub fn dataset_reference(
    project: &Identity,
    version: &Identity,
    location: &str,
) -> Result<String, String> {
    if location.is_empty() || location.contains('\0') || location.len() > 4096 {
        return Err("Dataset location is unknown; it was not copied".into());
    }
    let reference = format!("dataset:{}:{}", project.as_str(), version.as_str());
    if reference.contains(location) {
        return Err("Dataset reference must not embed the authorized location".into());
    }
    Ok(reference)
}

/// Bytes above this size stay at the data location unless that location is the worker.
pub const INPUT_STAGE_LIMIT: u64 = 1024 * 1024;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct StageInput {
    pub name: String,
    pub sha256: ContentDigest,
    pub size: u64,
    pub bytes: Vec<u8>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct StagedBytes {
    pub name: String,
    pub sha256: ContentDigest,
    pub reference: String,
    pub moved: bool,
    pub bytes: Vec<u8>,
}

/// A large input stays remote unless the worker is the data location.
/// Selective staging copies only the named inputs that are within the limit.
/// Every other input stays a reference and must not carry bytes.
pub fn stage_selection(
    worker: &str,
    data_location: Option<&str>,
    inputs: &[StageInput],
    selected: &[&str],
) -> Result<Vec<StagedBytes>, String> {
    if worker.is_empty() || worker.contains('\0') || worker.len() > 256 {
        return Err("Authorized worker is required".into());
    }
    if data_location.is_some_and(|location| {
        location.is_empty() || location.contains('\0') || location.len() > 256
    }) {
        return Err("Invalid authorized data location".into());
    }
    if inputs.iter().any(|input| {
        inputs
            .iter()
            .filter(|other| other.name == input.name)
            .count()
            != 1
    }) {
        return Err("Input names must be unique".into());
    }
    if selected
        .iter()
        .any(|name| !inputs.iter().any(|input| input.name == *name))
    {
        return Err("Selective staging names an unknown input".into());
    }
    let local = Some(worker) == data_location;
    inputs
        .iter()
        .map(|input| {
            let chosen = selected.contains(&input.name.as_str());
            let reference = format!(
                "{}:{}",
                if local { "local" } else { "remote" },
                input.sha256.as_str()
            );
            if local || !chosen || input.size > INPUT_STAGE_LIMIT {
                if !input.bytes.is_empty() {
                    return Err(
                        "An input that stays in place included bytes; it was not copied".into(),
                    );
                }
                return Ok(StagedBytes {
                    name: input.name.clone(),
                    sha256: input.sha256.clone(),
                    reference,
                    moved: false,
                    bytes: Vec::new(),
                });
            }
            if input.bytes.len() as u64 != input.size
                || format!("{:x}", Sha256::digest(&input.bytes)) != input.sha256.as_str()
            {
                return Err("Selected input digest does not match its bytes".into());
            }
            Ok(StagedBytes {
                name: input.name.clone(),
                sha256: input.sha256.clone(),
                reference: format!("staged:{}", input.sha256.as_str()),
                moved: true,
                bytes: input.bytes.clone(),
            })
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn digest(bytes: &[u8]) -> ContentDigest {
        format!("{:x}", Sha256::digest(bytes)).try_into().unwrap()
    }
    fn id(value: &str) -> Identity {
        value.to_owned().try_into().unwrap()
    }

    #[test]
    fn large_outputs_and_dataset_versions_stay_references() {
        let sha = digest(b"remote-bytes");
        let reference = receive_output(
            "attempt",
            &CollectedFile {
                name: "trace.bin".into(),
                bytes: Vec::new(),
                sha256: sha.clone(),
                retained_remote: true,
            },
        )
        .unwrap();
        assert!(!reference.copied);
        assert!(reference.bytes.is_empty());
        assert_eq!(
            reference.reference,
            format!("compute:attempt:{}", sha.as_str())
        );
        assert!(
            receive_output(
                "attempt",
                &CollectedFile {
                    name: "trace.bin".into(),
                    bytes: b"remote-bytes".to_vec(),
                    sha256: sha.clone(),
                    retained_remote: true,
                },
            )
            .is_err(),
            "a reference must not also carry a copy"
        );
        let small = receive_output(
            "attempt",
            &CollectedFile {
                name: "result.json".into(),
                bytes: b"remote-bytes".to_vec(),
                sha256: sha,
                retained_remote: false,
            },
        )
        .unwrap();
        assert!(small.copied);
        assert_eq!(small.bytes, b"remote-bytes");
        let location = "/labs/battery/datasets/v3";
        let stayed = dataset_reference(&id("lab"), &id("version-3"), location).unwrap();
        assert_eq!(stayed, "dataset:lab:version-3");
        assert!(!stayed.contains(location));
        assert!(dataset_reference(&id("lab"), &id("version-3"), "").is_err());
    }

    #[test]
    fn selective_staging_moves_only_named_bytes() {
        let note = b"public-note";
        let note_sha = digest(note);
        let large_sha = digest(b"large-identity");
        let other_sha = digest(b"other-identity");
        let inputs = [
            StageInput {
                name: "trace.bin".into(),
                sha256: large_sha.clone(),
                size: INPUT_STAGE_LIMIT + 1,
                bytes: Vec::new(),
            },
            StageInput {
                name: "note.txt".into(),
                sha256: note_sha.clone(),
                size: note.len() as u64,
                bytes: note.to_vec(),
            },
            StageInput {
                name: "other.txt".into(),
                sha256: other_sha.clone(),
                size: 4,
                bytes: Vec::new(),
            },
        ];
        let staged = stage_selection(
            "worker-a",
            Some("lab-node"),
            &inputs,
            &["trace.bin", "note.txt"],
        )
        .unwrap();
        assert!(!staged[0].moved);
        assert!(staged[0].bytes.is_empty());
        assert_eq!(
            staged[0].reference,
            format!("remote:{}", large_sha.as_str())
        );
        assert!(staged[1].moved);
        assert_eq!(staged[1].bytes, note);
        assert_eq!(staged[1].reference, format!("staged:{}", note_sha.as_str()));
        assert!(!staged[2].moved);
        assert!(staged[2].bytes.is_empty());
        assert!(staged.iter().all(
            |item| !item.reference.contains("lab-node") && !item.reference.contains("worker-a")
        ));
        let mut local_inputs = inputs.clone();
        for input in &mut local_inputs {
            input.bytes.clear();
        }
        let local =
            stage_selection("lab-node", Some("lab-node"), &local_inputs, &["note.txt"]).unwrap();
        assert!(local.iter().all(|item| !item.moved
            && item.bytes.is_empty()
            && item.reference.starts_with("local:")));
        assert!(stage_selection("lab-node", Some("lab-node"), &inputs, &["note.txt"]).is_err());
        assert!(stage_selection("worker-a", Some("lab-node"), &inputs, &["missing"]).is_err());
    }
}
