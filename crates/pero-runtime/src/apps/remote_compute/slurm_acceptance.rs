use super::*;
use crate::apps::{definition::AppDefinition, process::AppProcess, python::AppPython};
use base64::Engine;
use serde_json::{Value, json};
use std::time::{Duration, Instant};

// The opt-in SSH wrapper logs each successful sbatch reply to REPLIES. When
// DROP exists it discards the reply; when HOLD exists it submits with --hold.
#[test]
#[ignore = "requires an opted-in OpenFOAM Slurm site and disposable SSH wrapper"]
fn app_remote_slurm_reconciles_and_collects_openfoam() {
    let required = |name| std::env::var(format!("PERO_TEST_SLURM_{name}")).unwrap();
    let ssh = PathBuf::from(std::env::var("PERO_COMPUTE_SSH").unwrap());
    let host = required("HOST");
    let workdir = PathBuf::from(required("DIRECTORY"));
    let account = required("ACCOUNT");
    let partition = required("PARTITION");
    let replies = PathBuf::from(required("REPLIES"));
    let data = workdir.join(format!("app-{}", uuid::Uuid::new_v4().simple()));
    fs::create_dir_all(&data).unwrap();
    let app_root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../apps/compute");
    let definition = AppDefinition::parse(&fs::read(app_root.join("app.json")).unwrap()).unwrap();
    let start = || AppProcess::start(&definition, &app_root, &data, &AppPython::Default).unwrap();
    let mut app = start();
    let client = reqwest::blocking::Client::builder()
        .timeout(Duration::from_secs(90))
        .build()
        .unwrap();
    let post = |app: &mut AppProcess, path: &str, value: Value| {
        let access = app.access().unwrap();
        let response = client
            .post(format!("{}{path}", access.url))
            .header("X-Pero-App-Token", access.token)
            .header("Content-Type", "application/json")
            .body(value.to_string())
            .send()
            .unwrap();
        let status = response.status().as_u16();
        let body = serde_json::from_str::<Value>(&response.text().unwrap()).unwrap();
        (status, body)
    };
    let remote = |app: &mut AppProcess, value| {
        let (status, result) = post(app, "/api/remote", value);
        assert_eq!(status, 200, "{result}");
        result
    };
    let original = |state: Value, id: &Value| {
        state["attempts"]
            .as_array()
            .unwrap()
            .iter()
            .find(|a| a["id"] == *id)
            .unwrap()
            .clone()
    };
    let (status, clusters) = post(
        &mut app,
        "/api/clusters",
        json!({
            "name":"Opt-in validation site", "host":host, "scheduler":"slurm", "workdir":workdir,
            "partition":partition, "account":account,
        }),
    );
    assert_eq!(status, 200, "{clusters}");
    let cluster = clusters["selectedClusterId"].clone();
    let probe = remote(&mut app, json!({"operation":"probe", "clusterId":cluster}));
    assert_eq!(probe["gateway"], "ready", "{probe}");
    assert_eq!(probe["probe"]["openfoam"], "OpenFOAM v1912");
    let prepare = |app: &mut AppProcess| {
        let prepared = remote(
            app,
            json!({"operation":"prepare", "clusterId":cluster, "method":HPC_BUNDLE}),
        );
        let attempt = prepared["attempts"]
            .as_array()
            .unwrap()
            .iter()
            .find(|a| a["state"] == "prepared")
            .unwrap();
        assert_eq!(attempt["useState"], "NotAcquired");
        assert_eq!(attempt["resources"]["tasks"], 4);
        assert!(attempt["jobId"].is_null());
        (attempt["id"].clone(), attempt["digest"].clone())
    };
    let before = fs::read_to_string(&replies)
        .unwrap_or_default()
        .lines()
        .count();
    let (id, digest) = prepare(&mut app);
    fs::write(required("DROP"), "").unwrap();
    let submit = json!({"operation":"submit", "id":id, "digest":digest});
    let (status, response) = post(&mut app, "/api/remote", submit.clone());
    assert_eq!(status, 502, "{response}");
    let reply = fs::read_to_string(&replies).unwrap();
    assert_eq!(reply.lines().count(), before + 1);
    let job_id: u64 = reply
        .lines()
        .last()
        .unwrap()
        .split(';')
        .next()
        .unwrap()
        .parse()
        .unwrap();
    drop(app);

    // Wait for the controller to forget the completed job, so recovery has to
    // use the real accounting row. The App never receives the dropped ID.
    let transport = SshTransport::new(ssh, host).unwrap();
    let deadline = Instant::now() + Duration::from_secs(180);
    loop {
        let queue = transport
            .run(
                Path::new("squeue"),
                &[
                    "--noheader".into(),
                    "--states=all".into(),
                    format!("--jobs={job_id}"),
                ],
            )
            .unwrap();
        if queue.stdout.is_empty() {
            break;
        }
        assert!(
            Instant::now() < deadline,
            "original job still in queue {job_id}"
        );
        std::thread::sleep(Duration::from_millis(500));
    }
    let mut app = start();
    assert_eq!(post(&mut app, "/api/remote", submit).0, 502);
    let observed = original(
        remote(&mut app, json!({"operation":"observe", "id":id})),
        &id,
    );
    assert_eq!(observed["jobId"], job_id, "{observed}");
    assert_eq!(observed["state"], "completed", "{observed}");
    assert_eq!(observed["exitCode"], 0, "{observed}");
    assert_eq!(observed["useState"], "Released");
    let collected = original(
        remote(&mut app, json!({"operation":"collect", "id":id})),
        &id,
    );
    assert_eq!(collected["collectionComplete"], true, "{collected}");
    let bundle = data.join("independent-evidence");
    fs::create_dir(&bundle).unwrap();
    for output in collected["outputs"].as_array().unwrap() {
        let artifact = remote(
            &mut app,
            json!({"operation":"artifact", "id":id, "digest":output["sha256"]}),
        );
        let bytes = base64::engine::general_purpose::STANDARD
            .decode(artifact["base64"].as_str().unwrap())
            .unwrap();
        assert_eq!(
            digest_bytes(&bytes).as_str(),
            output["sha256"].as_str().unwrap()
        );
        fs::write(bundle.join(artifact["filename"].as_str().unwrap()), bytes).unwrap();
    }
    let verification = std::process::Command::new("python3")
        .arg("-I")
        .arg(bundle.join("verify.py"))
        .arg(&bundle)
        .output()
        .unwrap();
    let verification_json = serde_json::from_slice::<Value>(&verification.stdout).unwrap();
    assert!(verification.status.success(), "{verification_json}");
    assert_eq!(verification_json["jobId"], job_id.to_string());
    assert_eq!(verification_json["metrics"]["mpiRankCount"], 4);
    fs::write(bundle.join("verification.json"), &verification.stdout).unwrap();

    let (cancel_id, cancel_digest) = prepare(&mut app);
    fs::write(required("HOLD"), "").unwrap();
    let queued = original(
        remote(
            &mut app,
            json!({
                "operation":"submit", "id":cancel_id, "digest":cancel_digest,
            }),
        ),
        &cancel_id,
    );
    assert_eq!(queued["state"], "queued", "{queued}");
    let cancellation = json!({"operation":"cancel", "id":cancel_id});
    let mut cancelled = original(remote(&mut app, cancellation), &cancel_id);
    let deadline = Instant::now() + Duration::from_secs(45);
    while cancelled["state"] != "stopped" {
        assert!(Instant::now() < deadline, "{cancelled}");
        cancelled = original(
            remote(&mut app, json!({"operation":"observe", "id":cancel_id})),
            &cancel_id,
        );
        std::thread::sleep(Duration::from_millis(250));
    }
    assert_eq!(cancelled["jobId"], queued["jobId"]);
    assert_eq!(cancelled["useState"], "Released");
    assert!(cancelled["allocatedNodes"].is_null());
    assert_eq!(
        fs::read_to_string(&replies).unwrap().lines().count(),
        before + 2
    );
    for (name, record) in [("completed", collected), ("cancelled", cancelled)] {
        fs::write(
            data.join(format!("{name}.json")),
            serde_json::to_vec_pretty(&record).unwrap(),
        )
        .unwrap();
    }
    println!(
        "Slurm completion/cancellation and numerically verified evidence: {}",
        data.display()
    );
}
