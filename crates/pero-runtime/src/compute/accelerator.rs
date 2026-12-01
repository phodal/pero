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
                if cfg!(target_arch = "aarch64") && metal.memory_mib().is_none() {
                    let memory = Command::new("/usr/sbin/sysctl")
                        .args(["-n", "hw.memsize"])
                        .output()
                        .ok()
                        .filter(|output| output.status.success())
                        .and_then(|output| String::from_utf8(output.stdout).ok())
                        .and_then(|bytes| bytes.trim().parse::<u64>().ok());
                    return metal.with_unified_memory(memory.unwrap_or_default());
                }
                return metal;
            }
        }
    }
    nvidia.unwrap_or_else(AcceleratorObservation::unknown)
}

#[cfg(all(test, target_os = "macos", target_arch = "aarch64"))]
mod tests {
    use crate::compute::locked_script::{
        ScriptSource, admit, manifest_complete, output_manifest, stage,
    };
    use crate::compute::{LocalOwner, ProcessOwner};
    use crate::environments::{
        AcceleratorBackend, AcceleratorRequirement, ResourceRef, match_accelerator,
    };
    use serde_json::Value;
    use std::path::PathBuf;
    use std::time::{Duration, Instant};

    #[test]
    #[ignore = "requires Apple Silicon and the locked MLX environment in the uv cache"]
    fn metal_matmul_runs_on_the_admitted_gpu() {
        let observation = super::discover_local_accelerator();
        let requirement = AcceleratorRequirement::new(AcceleratorBackend::Metal, 4096).unwrap();
        match_accelerator(&requirement, &observation).unwrap();
        let uv = PathBuf::from(std::env::var_os("PERO_TEST_UV").expect("set PERO_TEST_UV to uv"));
        let directory = std::env::temp_dir().join(format!("pero-metal-{}", uuid::Uuid::new_v4()));
        let script = include_bytes!("../../../../scripts/science/metal-matmul/metal_matmul.py");
        let lock = include_bytes!("../../../../scripts/science/metal-matmul/metal_matmul.py.lock");
        let admitted = admit(ScriptSource {
            script,
            uv_lock: Some(lock),
            requirements: None,
            inputs: &[],
            output_names: &["result.json"],
        })
        .unwrap();
        let mut owner = LocalOwner::adopt(
            uv,
            ResourceRef {
                owner: "host".to_owned().try_into().unwrap(),
                kind: "process-space".to_owned().try_into().unwrap(),
                scope: "local".to_owned().try_into().unwrap(),
                id: "metal".to_owned().try_into().unwrap(),
            },
            "metal-test".to_owned().try_into().unwrap(),
        )
        .unwrap();
        let mut staged = stage(&directory, owner.program(), &admitted, script, lock, &[]).unwrap();
        std::fs::rename(directory.join("uv.lock"), directory.join("script.py.lock")).unwrap();
        staged.invocation.arguments = [
            "run",
            "--locked",
            "--offline",
            "--python",
            "3.12.11",
            "--script",
            "script.py",
        ]
        .into_iter()
        .map(str::to_owned)
        .collect();
        let mut handle = owner
            .launch(
                &"attempt".to_owned().try_into().unwrap(),
                &staged.invocation,
            )
            .unwrap();
        let deadline = Instant::now() + Duration::from_secs(60);
        loop {
            if let Some(status) = handle.process.try_wait().unwrap() {
                assert!(status.success(), "{status}; logs: {}", directory.display());
                break;
            }
            assert!(
                Instant::now() < deadline,
                "Metal matmul timed out; logs: {}",
                directory.display()
            );
            std::thread::sleep(Duration::from_millis(20));
        }
        let bytes = std::fs::read(directory.join("result.json")).unwrap();
        let manifest = output_manifest(&admitted, &[("result.json", Some(&bytes))]);
        assert!(manifest_complete(&manifest));
        let result: Value = serde_json::from_slice(&bytes).unwrap();
        assert_eq!(result["backend"], "metal");
        assert_eq!(result["size"], 1024);
        assert_eq!(result["sum"], 1_073_741_824.0);
        println!(
            "Metal {observation:?}: {result}; evidence {}",
            directory.display()
        );
    }
}
