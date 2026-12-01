//! Bind the existing Environment Use to software observed on the selected connection.
use super::{ConnectionProbe, HPC_BUNDLE, identity};
use crate::environments::*;
use std::collections::BTreeMap;

pub(super) fn snapshot(
    probe: &ConnectionProbe,
    owner: &Identity,
    incarnation: &Identity,
    time: u64,
) -> Result<EnvironmentSnapshot, String> {
    let method = identity(
        if probe.cluster.is_some() {
            HPC_BUNDLE
        } else {
            "compute.quadrature-v1"
        }
        .into(),
    )?;
    let version: Version = probe
        .python
        .clone()
        .try_into()
        .map_err(|e: EnvironmentError| e.to_string())?;
    let mut software = BTreeMap::from([(
        identity("submission-python".into())?,
        SoftwareComponent::Native {
            program: NativeProgram {
                version: Some(version),
                sha256: None,
                status: NativeStatus::Observed,
            },
        },
    )]);
    if let Some(version) = &probe.openfoam {
        software.insert(
            identity("openfoam".into())?,
            SoftwareComponent::Native {
                program: NativeProgram {
                    version: Some(version.clone()),
                    sha256: None,
                    status: NativeStatus::Observed,
                },
            },
        );
    }
    let profile = SoftwareProfile::observed(
        ComponentObservation::new(
            method.clone(),
            identity(probe.system.clone())?,
            identity(probe.architecture.clone())?,
            software,
        )
        .map_err(|e| e.to_string())?,
    );
    let requirements = EnvironmentRequirements::new(
        method.clone(),
        vec![Requirement::Profile {
            digest: profile.id().clone(),
        }],
        vec![],
    )
    .map_err(|e| e.to_string())?;
    EnvironmentSnapshot::capture(
        EnvironmentTemplate::new(method, "1".to_owned().try_into().unwrap(), requirements),
        EnvironmentBinding {
            owner: owner.clone(),
            incarnation: incarnation.clone(),
            observed_at_ms: time,
            profile,
        },
        time,
        1,
    )
    .map_err(|e| e.to_string())
}
