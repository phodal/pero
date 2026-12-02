//! Fixed Slurm benchmark admitted by the Compute Host.
use super::{HPC_BUNDLE, SshTransport, StagedFile, Version, digest_bytes};
use std::path::Path;

const ENTRY: &str = include_str!("../../../../../apps/hpc/benchmarks/poiseuille/entry.py");
const BENCHMARK: &str =
    include_str!("../../../../../apps/hpc/benchmarks/poiseuille/benchmark.json");
const VERIFY: &str = include_str!("../../../../../apps/hpc/benchmarks/poiseuille/verify.py");

pub(super) fn probe(transport: &SshTransport) -> Result<Version, String> {
    let output = transport.run(
        Path::new("python3"),
        &["-c".into(), ENTRY.into(), "--probe".into()],
    )?;
    if !output.status.success() {
        return Err(format!(
            "OpenFOAM environment unavailable: {}",
            String::from_utf8_lossy(&output.stderr).trim()
        ));
    }
    String::from_utf8_lossy(&output.stdout)
        .trim()
        .to_owned()
        .try_into()
        .map_err(|_| "OpenFOAM probe did not return a valid version".into())
}

pub(super) fn staged_files() -> Vec<StagedFile> {
    let mut files = [
        ("entry.py", ENTRY),
        ("benchmark.json", BENCHMARK),
        ("verify.py", VERIFY),
    ]
    .into_iter()
    .map(|(name, body)| StagedFile {
        name: name.into(),
        bytes: body.as_bytes().to_vec(),
        executable: false,
    })
    .collect::<Vec<_>>();
    let mut script = String::from("#!/bin/sh\nset -eu\n");
    for file in &files {
        script.push_str(&format!(
            "printf '%s  %s\\n' {} {} | sha256sum --check --status\n",
            digest_bytes(&file.bytes).as_str(),
            file.name
        ));
    }
    script.push_str("exec python3 entry.py\n");
    files.push(StagedFile {
        name: HPC_BUNDLE.into(),
        bytes: script.into_bytes(),
        executable: true,
    });
    files
}

pub(super) const RESULTS: [&str; 5] = [
    "pressure.csv",
    "environment.txt",
    "nodes.txt",
    "ranks.txt",
    "solver.log",
];
