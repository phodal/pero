//! Local accelerator probe. The environments package owns the observation and
//! the match; this shell only reads the tools and does not launch scientific work.
use crate::environments::{
    AcceleratorAvailability, AcceleratorObservation, observation_from_metal_displays,
    observation_from_nvidia_smi,
};
use std::process::Command;

/// Observe the machine's accelerator once. Callers retain the value with their
/// own timestamp. A missing tool is Unknown, not a claim that no GPU exists.
pub fn discover_local_accelerator() -> AcceleratorObservation {
    let nvidia = Command::new("nvidia-smi")
        .args([
            "--query-gpu=name,memory.total,driver_version",
            "--format=csv,noheader,nounits",
        ])
        .output()
        .ok()
        .map(|output| {
            observation_from_nvidia_smi(
                output.status.success(),
                &String::from_utf8_lossy(&output.stdout),
                &String::from_utf8_lossy(&output.stderr),
            )
        });
    if let Some(observation) = &nvidia {
        if observation.availability() == AcceleratorAvailability::Present {
            return observation.clone();
        }
    }
    if cfg!(target_os = "macos") {
        if let Ok(output) = Command::new("system_profiler")
            .args(["SPDisplaysDataType", "-json"])
            .output()
        {
            let metal = observation_from_metal_displays(
                output.status.success(),
                &String::from_utf8_lossy(&output.stdout),
            );
            if metal.availability() == AcceleratorAvailability::Present || nvidia.is_none() {
                return metal;
            }
        }
    }
    nvidia.unwrap_or_else(AcceleratorObservation::unknown)
}
