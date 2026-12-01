//! Observed accelerator hardware. A failed or missing probe is Unknown, never a
//! fabricated absence and never eligibility.
use super::EnvironmentError;
use serde::{Deserialize, Serialize};
use serde_json::Value;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum AcceleratorAvailability {
    Present,
    Absent,
    Unknown,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum AcceleratorBackend {
    Cuda,
    Metal,
    Rocm,
    None,
    Unknown,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AcceleratorObservation {
    availability: AcceleratorAvailability,
    backend: AcceleratorBackend,
    model: Option<String>,
    memory_mib: Option<u32>,
    driver: Option<String>,
}

impl AcceleratorObservation {
    pub fn unknown() -> Self {
        Self {
            availability: AcceleratorAvailability::Unknown,
            backend: AcceleratorBackend::Unknown,
            model: None,
            memory_mib: None,
            driver: None,
        }
    }
    pub fn absent() -> Self {
        Self {
            availability: AcceleratorAvailability::Absent,
            backend: AcceleratorBackend::None,
            model: None,
            memory_mib: None,
            driver: None,
        }
    }
    pub fn present(
        backend: AcceleratorBackend,
        model: &str,
        memory_mib: Option<u32>,
        driver: Option<&str>,
    ) -> Result<Self, EnvironmentError> {
        if matches!(
            backend,
            AcceleratorBackend::None | AcceleratorBackend::Unknown
        ) {
            return Err(EnvironmentError::Invalid("accelerator backend"));
        }
        if memory_mib == Some(0) {
            return Err(EnvironmentError::Invalid("accelerator memory"));
        }
        Ok(Self {
            availability: AcceleratorAvailability::Present,
            backend,
            model: Some(label(model)?),
            memory_mib,
            driver: driver.map(label).transpose()?,
        })
    }
    pub fn availability(&self) -> AcceleratorAvailability {
        self.availability
    }
    pub fn backend(&self) -> AcceleratorBackend {
        self.backend
    }
    pub fn model(&self) -> Option<&str> {
        self.model.as_deref()
    }
    pub fn memory_mib(&self) -> Option<u32> {
        self.memory_mib
    }
    /// Apple Silicon reports shared memory. Retain the measured capacity when
    /// the display report has no dedicated memory value.
    pub fn with_unified_memory(mut self, system_bytes: u64) -> Self {
        if self.backend == AcceleratorBackend::Metal && self.memory_mib.is_none() {
            self.memory_mib = u32::try_from(system_bytes / (1024 * 1024))
                .ok()
                .filter(|mib| *mib > 0);
        }
        self
    }
    pub fn driver(&self) -> Option<&str> {
        self.driver.as_deref()
    }
}

fn label(value: &str) -> Result<String, EnvironmentError> {
    let value = value.trim();
    if value.is_empty() || value.len() > 128 || value.chars().any(|c| c.is_control()) {
        return Err(EnvironmentError::Invalid("accelerator label"));
    }
    Ok(value.to_owned())
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AcceleratorRequirement {
    backend: AcceleratorBackend,
    min_memory_mib: u32,
}

impl AcceleratorRequirement {
    pub fn new(backend: AcceleratorBackend, min_memory_mib: u32) -> Result<Self, EnvironmentError> {
        if min_memory_mib == 0
            || matches!(
                backend,
                AcceleratorBackend::None | AcceleratorBackend::Unknown
            )
        {
            return Err(EnvironmentError::Invalid("accelerator requirement"));
        }
        Ok(Self {
            backend,
            min_memory_mib,
        })
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum AcceleratorMismatch {
    UnknownAvailability,
    Absent,
    Backend {
        found: AcceleratorBackend,
    },
    MemoryUnknown,
    MemoryInsufficient {
        observed_mib: u32,
        required_mib: u32,
    },
}

/// Match one frozen requirement against one observation. Unknown memory is not
/// zero, and an unknown probe does not satisfy a GPU method.
pub fn match_accelerator(
    requirement: &AcceleratorRequirement,
    observation: &AcceleratorObservation,
) -> Result<(), AcceleratorMismatch> {
    match observation.availability {
        AcceleratorAvailability::Unknown => Err(AcceleratorMismatch::UnknownAvailability),
        AcceleratorAvailability::Absent => Err(AcceleratorMismatch::Absent),
        AcceleratorAvailability::Present if observation.backend != requirement.backend => {
            Err(AcceleratorMismatch::Backend {
                found: observation.backend,
            })
        }
        AcceleratorAvailability::Present => match observation.memory_mib {
            None => Err(AcceleratorMismatch::MemoryUnknown),
            Some(observed) if observed < requirement.min_memory_mib => {
                Err(AcceleratorMismatch::MemoryInsufficient {
                    observed_mib: observed,
                    required_mib: requirement.min_memory_mib,
                })
            }
            Some(_) => Ok(()),
        },
    }
}

/// CPU work stays eligible when the probe is unknown. A GPU requirement uses
/// the same match as `match_accelerator` and is not eligible when that match fails.
pub enum DispatchClass {
    Cpu,
    Accelerator(AcceleratorRequirement),
}

pub fn admit_dispatch(
    class: &DispatchClass,
    observation: &AcceleratorObservation,
) -> Result<(), AcceleratorMismatch> {
    match class {
        DispatchClass::Cpu => Ok(()),
        DispatchClass::Accelerator(requirement) => match_accelerator(requirement, observation),
    }
}

/// `nvidia-smi --query-gpu=name,memory.total,driver_version --format=csv,noheader,nounits`.
/// A command that did not run stays Unknown. An explicit empty device list is Absent.
pub fn observation_from_nvidia_smi(
    exit_ok: bool,
    stdout: &str,
    stderr: &str,
) -> AcceleratorObservation {
    let combined = format!("{stdout}\n{stderr}").to_ascii_lowercase();
    if combined.contains("no devices were found") {
        return AcceleratorObservation::absent();
    }
    if !exit_ok {
        return AcceleratorObservation::unknown();
    }
    let mut best: Option<(String, u32, String)> = None;
    for line in stdout.lines() {
        let line = line.trim();
        if line.is_empty() || line.to_ascii_lowercase().starts_with("name,") {
            continue;
        }
        let Some((model, memory, driver)) = parse_nvidia_line(line) else {
            continue;
        };
        if best.as_ref().is_none_or(|(_, seen, _)| memory > *seen) {
            best = Some((model, memory, driver));
        }
    }
    match best {
        Some((model, memory, driver)) => AcceleratorObservation::present(
            AcceleratorBackend::Cuda,
            &model,
            Some(memory),
            Some(&driver),
        )
        .unwrap_or_else(|_| AcceleratorObservation::unknown()),
        None => AcceleratorObservation::absent(),
    }
}

fn parse_nvidia_line(line: &str) -> Option<(String, u32, String)> {
    let parts: Vec<_> = line.split(',').map(str::trim).collect();
    if parts.len() < 3 || parts[0].is_empty() {
        return None;
    }
    let memory = parts[1]
        .trim_end_matches("MiB")
        .trim()
        .parse::<u32>()
        .ok()?;
    if memory == 0 || parts[2].is_empty() {
        return None;
    }
    Some((parts[0].to_owned(), memory, parts[2].to_owned()))
}

/// `system_profiler SPDisplaysDataType -json`. Shared or missing VRAM stays
/// Present with unknown memory so a later match cannot treat it as zero.
pub fn observation_from_metal_displays(exit_ok: bool, stdout: &str) -> AcceleratorObservation {
    if !exit_ok {
        return AcceleratorObservation::unknown();
    }
    let Ok(value) = serde_json::from_str::<Value>(stdout) else {
        return AcceleratorObservation::unknown();
    };
    let Some(displays) = value.get("SPDisplaysDataType").and_then(Value::as_array) else {
        return AcceleratorObservation::unknown();
    };
    if displays.is_empty() {
        return AcceleratorObservation::absent();
    }
    let mut selected: Option<(String, Option<u32>)> = None;
    for display in displays {
        let Some(model) = display.get("sppci_model").and_then(Value::as_str) else {
            continue;
        };
        if model.trim().is_empty() {
            continue;
        }
        let memory = display
            .get("_spdisplays_vram")
            .or_else(|| display.get("spdisplays_vram"))
            .and_then(Value::as_str)
            .and_then(parse_vram_mib);
        let replace = match &selected {
            None => true,
            Some((_, None)) => memory.is_some(),
            Some((_, Some(seen))) => memory.is_some_and(|value| value > *seen),
        };
        if replace {
            selected = Some((model.to_owned(), memory));
        }
    }
    match selected {
        Some((model, memory)) => {
            AcceleratorObservation::present(AcceleratorBackend::Metal, &model, memory, None)
                .unwrap_or_else(|_| AcceleratorObservation::unknown())
        }
        None => AcceleratorObservation::unknown(),
    }
}

fn parse_vram_mib(value: &str) -> Option<u32> {
    let mut parts = value.split_whitespace();
    let amount: u32 = parts.next()?.parse().ok()?;
    let unit = parts.next()?.to_ascii_lowercase();
    match unit.as_str() {
        "gb" if amount <= u32::MAX / 1024 => Some(amount * 1024),
        "mb" | "mib" => Some(amount),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn cuda(memory: u32) -> AcceleratorObservation {
        AcceleratorObservation::present(
            AcceleratorBackend::Cuda,
            "NVIDIA A10",
            Some(memory),
            Some("550.54.15"),
        )
        .unwrap()
    }

    #[test]
    fn accelerator_match_keeps_unknown_distinct_from_absent_and_short_memory() {
        let requirement = AcceleratorRequirement::new(AcceleratorBackend::Cuda, 16 * 1024).unwrap();
        let cases = [
            (
                "unknown probe",
                AcceleratorObservation::unknown(),
                Err(AcceleratorMismatch::UnknownAvailability),
            ),
            (
                "explicit absence",
                AcceleratorObservation::absent(),
                Err(AcceleratorMismatch::Absent),
            ),
            (
                "metal is not cuda",
                AcceleratorObservation::present(
                    AcceleratorBackend::Metal,
                    "Apple M4",
                    Some(24576),
                    None,
                )
                .unwrap(),
                Err(AcceleratorMismatch::Backend {
                    found: AcceleratorBackend::Metal,
                }),
            ),
            (
                "present without memory",
                AcceleratorObservation::present(AcceleratorBackend::Cuda, "NVIDIA A10", None, None)
                    .unwrap(),
                Err(AcceleratorMismatch::MemoryUnknown),
            ),
            (
                "short memory",
                cuda(8192),
                Err(AcceleratorMismatch::MemoryInsufficient {
                    observed_mib: 8192,
                    required_mib: 16384,
                }),
            ),
            ("enough memory", cuda(23028), Ok(())),
        ];
        for (name, observation, expected) in cases {
            assert_eq!(
                match_accelerator(&requirement, &observation),
                expected,
                "{name}"
            );
        }
        assert!(admit_dispatch(&DispatchClass::Cpu, &AcceleratorObservation::unknown()).is_ok());
        assert_eq!(
            admit_dispatch(
                &DispatchClass::Accelerator(requirement.clone()),
                &AcceleratorObservation::unknown()
            ),
            Err(AcceleratorMismatch::UnknownAvailability)
        );
        assert!(AcceleratorRequirement::new(AcceleratorBackend::Unknown, 1).is_err());
        assert!(
            AcceleratorObservation::present(AcceleratorBackend::Cuda, " ", Some(1), None).is_err()
        );
    }

    #[test]
    fn nvidia_and_metal_probes_do_not_invent_hardware() {
        let cases = [
            (
                "cuda row",
                observation_from_nvidia_smi(true, "NVIDIA A10, 23028, 550.54.15\n", ""),
                AcceleratorAvailability::Present,
                Some(23028),
            ),
            (
                "largest of two",
                observation_from_nvidia_smi(
                    true,
                    "NVIDIA T4, 15109, 550.54.15\nNVIDIA A10, 23028, 550.54.15\n",
                    "",
                ),
                AcceleratorAvailability::Present,
                Some(23028),
            ),
            (
                "tool reported none",
                observation_from_nvidia_smi(false, "", "No devices were found\n"),
                AcceleratorAvailability::Absent,
                None,
            ),
            (
                "tool failed",
                observation_from_nvidia_smi(false, "", "command not found\n"),
                AcceleratorAvailability::Unknown,
                None,
            ),
            (
                "successful empty query",
                observation_from_nvidia_smi(true, "", ""),
                AcceleratorAvailability::Absent,
                None,
            ),
            (
                "metal shared memory stays unknown",
                observation_from_metal_displays(
                    true,
                    r#"{"SPDisplaysDataType":[{"sppci_model":"Apple M4","_spdisplays_vram":"shared"}]}"#,
                ),
                AcceleratorAvailability::Present,
                None,
            ),
            (
                "metal gigabytes",
                observation_from_metal_displays(
                    true,
                    r#"{"SPDisplaysDataType":[{"sppci_model":"Apple M4","_spdisplays_vram":"24 GB"}]}"#,
                ),
                AcceleratorAvailability::Present,
                Some(24576),
            ),
            (
                "metal command failed",
                observation_from_metal_displays(false, ""),
                AcceleratorAvailability::Unknown,
                None,
            ),
            (
                "metal listed no display",
                observation_from_metal_displays(true, r#"{"SPDisplaysDataType":[]}"#),
                AcceleratorAvailability::Absent,
                None,
            ),
        ];
        for (name, observation, availability, memory) in cases {
            assert_eq!(observation.availability(), availability, "{name}");
            assert_eq!(observation.memory_mib(), memory, "{name}");
        }
        let largest = observation_from_nvidia_smi(
            true,
            "NVIDIA T4, 15109, 550.54.15\nNVIDIA A10, 23028, 550.54.15\n",
            "",
        );
        assert_eq!(largest.model(), Some("NVIDIA A10"));
        assert_eq!(
            match_accelerator(
                &AcceleratorRequirement::new(AcceleratorBackend::Cuda, 16384).unwrap(),
                &observation_from_nvidia_smi(true, "NVIDIA A10, 23028, 550.54.15\n", ""),
            ),
            Ok(())
        );
    }
}
