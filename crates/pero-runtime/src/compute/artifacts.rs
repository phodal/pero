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
}
