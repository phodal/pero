//! Native App route and frame-transport tests.
use super::*;

mod docling_tests {
    use super::*;

    fn reply(apps: &NativeApps, request: &Value, value: Value) {
        let mut event = HostEvent::new("apps_result", request["id"].as_str().map(str::to_owned), String::new());
        event.data = json!({"ok":true,"value":value});
        assert!(apps.accept(&event));
    }

    #[test]
    fn sdk_context_preserves_catalog_and_existing_app_authority() {
        let (host, requests) = mpsc::channel();
        let (events, _) = async_channel::unbounded();
        let apps = NativeApps::new(host, events, None);
        for name in ["notebook", "demo"] {
            let serving = apps.clone();
            let response = std::thread::spawn(move || serving.serve(name,
                Request::builder().uri(format!("pero-app://{name}/host/sdk")).body(Vec::new()).unwrap()));
            let request: Value = serde_json::from_str(&requests.recv_timeout(Duration::from_secs(2)).unwrap()).unwrap();
            assert_eq!(request["action"], "sdkcontext");
            assert_eq!(request["name"], name);
            let mut context = json!({"name":name,"version":"1","permissions":{"api":["/api"],"events":[],"host":[]}});
            if name == "notebook" {
                context["appViews"] = json!([{"app":"demo","title":"Demo","version":"2","revision":"a".repeat(64),
                    "enabled":true,"panels":[{"id":"main","title":"Main"}],"actions":[{"name":"save","description":"Save a result"}]}]);
            }
            reply(&apps, &request, context.clone());
            let response = response.join().unwrap();
            assert_eq!(response.status(), 200);
            assert_eq!(response.headers()["Cache-Control"], "no-store");
            context["slots"] = json!([]);
            assert_eq!(serde_json::from_slice::<Value>(response.body()).unwrap(), context);
            assert!(requests.try_recv().is_err(), "Catalog reads must not resolve a backend");
        }
    }

    #[test]
    fn selected_page_layout_outlives_default_proxy_deadline_only_on_its_route() {
        use std::io::{Read, Write};
        for (name, method, path, extended) in [
            ("paper-agent", "POST", "/api/numeric/layout", true),
            ("paper-agent", "GET", "/api/numeric/layout", false),
            ("paper-agent", "POST", "/api/numeric/extract", false),
            ("other-app", "POST", "/api/numeric/layout", false),
        ] {
            let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
            let address = listener.local_addr().unwrap();
            let (received, incoming) = mpsc::channel();
            let (release, finish) = mpsc::channel();
            let backend = std::thread::spawn(move || {
                let (mut socket, _) = listener.accept().unwrap();
                socket.set_read_timeout(Some(Duration::from_secs(2))).unwrap();
                let mut bytes = [0; 4096];
                assert!(socket.read(&mut bytes).unwrap() > 0);
                received.send(()).unwrap();
                finish.recv_timeout(Duration::from_secs(2)).unwrap();
                // Ordinary routes may already have closed their timed-out socket.
                let _ = socket.write_all(b"HTTP/1.1 201 Created\r\nContent-Length: 2\r\nConnection: close\r\n\r\n{}");
            });
            let (host, requests) = mpsc::channel();
            let (events, _) = async_channel::unbounded();
            let mut apps = NativeApps::new(host, events, None);
            apps.client = reqwest::blocking::Client::builder().no_proxy()
                .timeout(Duration::from_millis(50)).build().unwrap();
            let worker = apps.clone();
            let (completed, outcome) = mpsc::channel();
            let request = std::thread::spawn(move || {
                let result = worker.serve(name, Request::builder().method(method)
                    .uri(format!("pero-app://{name}{path}")).body(b"{}".to_vec()).unwrap());
                completed.send(result.status()).unwrap();
            });
            let access: Value = serde_json::from_str(&requests.recv_timeout(Duration::from_secs(2)).unwrap()).unwrap();
            assert_eq!(access["action"], "apiaccess");
            reply(&apps, &access, json!({}));
            let resolve: Value = serde_json::from_str(&requests.recv_timeout(Duration::from_secs(2)).unwrap()).unwrap();
            reply(&apps, &resolve, json!({"root":"/unused","entry":"dist/index.html",
                "backend":{"url":format!("http://{address}"),"token":"test-token"}}));
            incoming.recv_timeout(Duration::from_secs(2)).unwrap();
            if extended {
                // Observe the request across the default deadline, without
                // relying on a sleep to arrange the server/client ordering.
                assert!(matches!(outcome.recv_timeout(Duration::from_millis(100)), Err(mpsc::RecvTimeoutError::Timeout)));
                release.send(()).unwrap();
                assert_eq!(outcome.recv_timeout(Duration::from_secs(2)).unwrap(), 201);
            } else {
                assert_eq!(outcome.recv_timeout(Duration::from_secs(2)).unwrap(), 503);
                release.send(()).unwrap();
            }
            request.join().unwrap();
            backend.join().unwrap();
        }
    }

    #[test]
    fn docling_route_admits_only_bounded_paper_intent() {
        let (host, requests) = mpsc::channel();
        let (events, _) = async_channel::unbounded();
        let apps = NativeApps::new(host, events, None);
        for (name, method, origin, body, status) in [
            ("other-app", "POST", Some("pero-app://other-app"), br#"{"operation":"status"}"#.to_vec(), 403),
            ("paper-agent", "POST", None, br#"{"operation":"status"}"#.to_vec(), 403),
            ("paper-agent", "POST", Some("null"), br#"{"operation":"status"}"#.to_vec(), 403),
            ("paper-agent", "GET", Some("pero-app://paper-agent"), b"{}".to_vec(), 405),
            ("paper-agent", "POST", Some("pero-app://paper-agent"), vec![b' '; 4097], 413),
            ("paper-agent", "POST", Some("pero-app://paper-agent"), br#"{"operation":"install","ticket":"forged"}"#.to_vec(), 400),
            ("paper-agent", "POST", Some("pero-app://paper-agent"), br#"{"operation":"request","component":"software","approved":true}"#.to_vec(), 400),
        ] {
            let mut request = Request::builder().method(method).uri(format!("pero-app://{name}/host/docling-runtime"));
            if let Some(origin) = origin { request = request.header("Origin", origin); }
            assert_eq!(apps.serve(name, request.body(body).unwrap()).status(), status);
            assert!(requests.try_recv().is_err());
        }
    }

    fn ipc_request(uri: &str, body: Value) -> Request<String> {
        Request::builder().uri(uri).body(json!({"type":"pero:docling:request","id":"request-1","body":body.to_string()}).to_string()).unwrap()
    }

    #[test]
    fn frame_transport_checks_native_owner_and_webkit_frame_not_body_claims() {
        let (host, requests) = mpsc::channel();
        let (events, _) = async_channel::unbounded();
        let apps = NativeApps::new(host, events, None);
        let live = AtomicBool::new(true);
        for (owner, uri, body, status) in [
            ("other-app", "pero-app://paper-agent/dist/index.html", json!({"operation":"status"}), 403),
            ("paper-agent", "https://arxiv.org/", json!({"operation":"status"}), 403),
            ("paper-agent", "about:blank", json!({"operation":"status"}), 403),
            ("paper-agent", "pero-app://other-app/index.html", json!({"operation":"status"}), 403),
            ("paper-agent", "pero-app://paper-agent.evil/index.html", json!({"operation":"status"}), 403),
            ("paper-agent", "pero-app://paper-agent/dist/index.html", json!({"operation":"install","ticket":"forged"}), 400),
            ("paper-agent", "pero-app://paper-agent/dist/index.html", json!({"operation":"request","component":"software","approved":true}), 400),
            ("paper-agent", "pero-app://paper-agent/dist/index.html", json!({"operation":"status","origin":"pero-app://paper-agent"}), 400),
        ] {
            assert_eq!(apps.docling_from_frame(owner, ipc_request(uri, body), || live.load(Ordering::Acquire), || {}).unwrap()["status"], status);
            assert!(requests.try_recv().is_err());
        }
        let mut forged = ipc_request("pero-app://paper-agent/dist/index.html", json!({"operation":"status"}));
        let mut envelope: Value = serde_json::from_str(forged.body()).unwrap();
        envelope["approved"] = json!(true);
        *forged.body_mut() = envelope.to_string();
        assert_eq!(apps.docling_from_frame("paper-agent", forged, || live.load(Ordering::Acquire), || {}).unwrap()["status"], 400);
        live.store(false, Ordering::Release);
        assert_eq!(apps.docling_from_frame("paper-agent", ipc_request("pero-app://paper-agent/dist/index.html", json!({"operation":"status"})), || live.load(Ordering::Acquire), || {}).unwrap()["status"], 410);
        assert!(requests.try_recv().is_err());
    }

    #[test]
    fn frame_cancel_invalidates_an_earlier_request_that_has_not_started_yet() {
        let (host, requests) = mpsc::channel();
        let (events, _) = async_channel::unbounded();
        let apps = NativeApps::new(host, events, None);
        let generation = Arc::new(AtomicU64::new(0));
        let received_before_cancel = generation.load(Ordering::Acquire);
        let serving = apps.clone();
        let cancelling = generation.clone();
        let response = std::thread::spawn(move || serving.docling_from_frame("paper-agent",
            ipc_request("pero-app://paper-agent/dist/index.html", json!({"operation":"cancel"})),
            || true, || { cancelling.fetch_add(1, Ordering::AcqRel); }).unwrap());
        let cancel: Value = serde_json::from_str(&requests.recv_timeout(Duration::from_secs(2)).unwrap()).unwrap();
        assert_eq!(cancel["request"], json!({"operation":"cancel"}));
        reply(&apps, &cancel, json!({"state":"cancelled"}));
        assert_eq!(response.join().unwrap()["status"], 200);
        let queued = apps.docling_from_frame("paper-agent",
            ipc_request("pero-app://paper-agent/dist/index.html", json!({"operation":"request","component":"software"})),
            || generation.load(Ordering::Acquire) == received_before_cancel, || {}).unwrap();
        assert_eq!(queued["status"], 410);
        assert!(requests.try_recv().is_err());
        assert!(!apps.docling.pending(1));
    }

    #[test]
    fn frame_transport_uses_native_consent_and_refuses_a_closed_owner_after_prepare() {
        for closed in [false, true] {
            let (host, requests) = mpsc::channel();
            let (events, prompts) = async_channel::unbounded();
            let apps = NativeApps::new(host, events, None);
            let serving = apps.clone();
            let live = Arc::new(AtomicBool::new(true));
            let request_live = live.clone();
            let response = std::thread::spawn(move || serving.docling_from_frame("paper-agent",
                ipc_request("pero-app://paper-agent/dist/index.html", json!({"operation":"request","component":"software"})), || request_live.load(Ordering::Acquire), || {}).unwrap());
            let prepare: Value = serde_json::from_str(&requests.recv_timeout(Duration::from_secs(2)).unwrap()).unwrap();
            assert_eq!(prepare["request"], json!({"operation":"prepare","component":"software"}));
            if closed { live.store(false, Ordering::Release); }
            reply(&apps, &prepare, json!({"state":"requires-approval","component":"software","ticket":"private-ticket","summary":"Fixed software download"}));
            if !closed {
                let prompt = prompts.recv_blocking().unwrap();
                assert_eq!(prompt.kind, "native_docling_confirmation");
                assert!(!prompt.data.to_string().contains("private-ticket"));
                apps.docling.answer(prompt.data["id"].as_u64().unwrap(), false);
            }
            let cancel: Value = serde_json::from_str(&requests.recv_timeout(Duration::from_secs(2)).unwrap()).unwrap();
            assert_eq!(cancel["request"], json!({"operation":"cancel"}));
            reply(&apps, &cancel, json!({"software":"missing","ticket":"private-ticket"}));
            let response = response.join().unwrap();
            assert_eq!(response["status"], 200);
            assert_eq!(serde_json::from_str::<Value>(response["body"].as_str().unwrap()).unwrap(), json!({"software":"missing"}));
            assert!(requests.try_recv().is_err());
            if closed { assert!(prompts.try_recv().is_ok_and(|event| event.kind == "native_docling_dismiss")); }
        }
    }

    #[test]
    fn private_native_confirmation_connects_the_app_route_to_host_install() {
        for component in ["software", "model"] {
            for allowed in [false, true] {
                let (host, requests) = mpsc::channel();
                let (events, prompts) = async_channel::unbounded();
                let apps = NativeApps::new(host, events, None);
                let serving = apps.clone();
                let response = std::thread::spawn(move || serving.serve("paper-agent", Request::builder()
                    .method("POST").uri("pero-app://paper-agent/host/docling-runtime")
                    .header("Origin", "pero-app://paper-agent")
                    .body(serde_json::to_vec(&json!({"operation":"request","component":component})).unwrap()).unwrap()));
                let prepare: Value = serde_json::from_str(&requests.recv_timeout(Duration::from_secs(2)).unwrap()).unwrap();
                assert_eq!(prepare["action"], "doclingruntime");
                assert_eq!(prepare["name"], "paper-agent");
                assert_eq!(prepare["request"], json!({"operation":"prepare","component":component}));
                reply(&apps, &prepare, json!({"state":"requires-approval","component":component,"summary":"Fixed software or model download","ticket":"private-host-ticket"}));
                let prompt = prompts.recv_blocking().unwrap();
                assert_eq!(prompt.kind, "native_docling_confirmation");
                assert!(!prompt.data.to_string().contains("private-host-ticket"));
                assert!(requests.try_recv().is_err());
                apps.docling.answer(prompt.data["id"].as_u64().unwrap(), allowed);
                let decision: Value = serde_json::from_str(&requests.recv_timeout(Duration::from_secs(2)).unwrap()).unwrap();
                assert_eq!(decision["request"], if allowed { json!({"operation":"install","ticket":"private-host-ticket"}) } else { json!({"operation":"cancel"}) });
                reply(&apps, &decision, json!({"state":"idle","softwareApproved":false,"ticket":"private-host-ticket","root":"private-path"}));
                let response = response.join().unwrap();
                assert_eq!(response.status(), 200);
                assert_eq!(response.headers()["Cache-Control"], "no-store");
                assert_eq!(serde_json::from_slice::<Value>(response.body()).unwrap(), json!({"state":"idle","softwareApproved":false}));
            }
        }
    }

    #[test]
    fn host_disconnect_releases_pending_confirmation_without_waiting_for_the_host_timeout() {
        let (host, requests) = mpsc::channel();
        let (events, _) = async_channel::unbounded();
        let apps = NativeApps::new(host, events, None);
        let serving = apps.clone();
        let response = std::thread::spawn(move || serving.serve("paper-agent", Request::builder()
            .method("POST").uri("pero-app://paper-agent/host/docling-runtime")
            .header("Origin", "pero-app://paper-agent")
            .body(br#"{"operation":"request","component":"software"}"#.to_vec()).unwrap()));
        let prepare: Value = serde_json::from_str(&requests.recv_timeout(Duration::from_secs(2)).unwrap()).unwrap();
        assert_eq!(prepare["request"]["operation"], "prepare");
        apps.disconnect();
        assert_eq!(response.join().unwrap().status(), 503);
        assert!(!apps.docling.pending(1));
        assert!(apps.request::<Value>("doclingruntime", json!({"name":"paper-agent","request":{"operation":"status"}})).is_err());
        assert!(requests.try_recv().is_err());
    }
}

mod research_assets_tests {
    use super::*;

    #[test]
    fn research_agent_route_is_denied_before_resolve_or_dispatch() {
        let (host, requests) = mpsc::channel();
        let (events, _) = async_channel::unbounded();
        let apps = NativeApps::new(host, events, None);
        for app in ["control-lab", "lab"] {
            for path in ["/api/agent-step", "/api/agent-step?ignored=1",
                "/api/extra/../agent-step", "/api/%61gent-step", "/api%2Fagent-step",
                "/api/extra/%2e%2e/agent-step"] {
                for method in ["GET", "POST"] {
                    let response = apps.serve(app, Request::builder()
                        .uri(format!("pero-app://{app}{path}"))
                        .method(method).header("Origin", format!("pero-app://{app}"))
                        .body(b"{}".to_vec()).unwrap());
                    assert_eq!(response.status(), 403, "{app} {method} {path}");
                    assert_eq!(response.body(), b"Agent route is reserved for the Host");
                    assert!(requests.try_recv().is_err());
                }
            }
        }
    }

    #[test]
    fn research_asset_route_forwards_only_the_origin_and_operation_to_host() {
        let (host, requests) = mpsc::channel();
        let (events, _) = async_channel::unbounded();
        let apps = NativeApps::new(host, events, None);
        for operation in ["start", "status", "cancel"] {
            let body = json!({"operation":operation,"bundleId":"a".repeat(64),"assetId":"b".repeat(64)});
            let expected = body.clone();
            let serving = apps.clone();
            let response = std::thread::spawn(move || serving.serve("paper-agent", Request::builder()
                .uri("pero-app://paper-agent/host/research-assets").method("POST")
                .header("Origin", "pero-app://paper-agent")
                .body(serde_json::to_vec(&body).unwrap()).unwrap()));
            let command: Value = serde_json::from_str(&requests.recv_timeout(Duration::from_secs(2)).unwrap()).unwrap();
            assert_eq!(command["method"], "apps");
            assert_eq!(command["action"], "research-assets");
            assert_eq!(command["name"], "paper-agent");
            assert_eq!(command["request"], expected);
            let mut reply = HostEvent::new("apps_result", command["id"].as_str().map(str::to_owned), String::new());
            reply.data = json!({"ok":true,"value":{"state":"queued"}});
            assert!(apps.accept(&reply));
            let response = response.join().unwrap();
            assert_eq!(response.status(), 200);
            assert_eq!(response.headers()["Cache-Control"], "no-store");
            assert_eq!(serde_json::from_slice::<Value>(response.body()).unwrap(), json!({"state":"queued"}));
        }
        for (method, origin, body, status) in [
            ("GET", "pero-app://paper-agent", vec![], 405),
            ("POST", "pero-app://paper-agent", vec![b' '; 64 * 1024 + 1], 413),
            ("POST", "pero-app://other-app", vec![], 503),
        ] {
            let response = apps.serve("paper-agent", Request::builder().uri("pero-app://paper-agent/host/research-assets")
                .method(method).header("Origin", origin).body(body).unwrap());
            assert_eq!(response.status(), status);
            assert!(requests.try_recv().is_err());
        }
    }
}

mod environment_tests {
    use super::*;

    #[test]
    fn environment_route_keeps_origin_and_method_in_the_host_request() {
        let (host, requests) = mpsc::channel();
        let (events, _) = async_channel::unbounded();
        let apps = NativeApps::new(host, events, None);
        let serving = apps.clone();
        let response = std::thread::spawn(move || serving.serve("control-lab", Request::builder()
            .uri("pero-app://control-lab/host/environment").method("POST")
            .header("Origin", "pero-app://control-lab")
            .body(br#"{"target":"control-lab.python-control"}"#.to_vec()).unwrap()));
        let command: Value = serde_json::from_str(&requests.recv_timeout(Duration::from_secs(2)).unwrap()).unwrap();
        assert_eq!(command["method"], "apps");
        assert_eq!(command["action"], "environment");
        assert_eq!(command["name"], "control-lab");
        assert_eq!(command["target"], "control-lab.python-control");
        let value = json!({"schema":"pero.environment.inspection.v1","evidence":"metadata_only"});
        let mut reply = HostEvent::new("apps_result", command["id"].as_str().map(str::to_owned), String::new());
        reply.data = json!({"ok":true,"value":value});
        assert!(apps.accept(&reply));
        let response = response.join().unwrap();
        assert_eq!(response.status(), 200);
        assert_eq!(response.headers()["Cache-Control"], "no-store");
        assert_eq!(serde_json::from_slice::<Value>(response.body()).unwrap(), value);

        let serving=apps.clone();
        let response=std::thread::spawn(move || serving.serve("environments",Request::builder()
            .uri("pero-app://environments/host/environment/profiles").method("POST")
            .header("Origin","pero-app://environments").body(br#"{"operation":"list"}"#.to_vec()).unwrap()));
        let command:Value=serde_json::from_str(&requests.recv_timeout(Duration::from_secs(2)).unwrap()).unwrap();
        assert_eq!(command["action"],"localenvironment");
        assert_eq!(command["name"],"environments");
        assert_eq!(command["request"],json!({"operation":"list"}));
        let mut reply=HostEvent::new("apps_result",command["id"].as_str().map(str::to_owned),String::new());
        reply.data=json!({"ok":true,"value":[]});assert!(apps.accept(&reply));
        assert_eq!(response.join().unwrap().status(),200);

        for (method, origin, body, status) in [
            ("GET", "pero-app://control-lab", vec![], 405),
            ("POST", "pero-app://control-lab", vec![b' '; 4097], 413),
            ("POST", "pero-app://control-lab", br#"{"target":"control-lab.ngspice","name":"environments"}"#.to_vec(), 400),
            ("POST", "pero-app://control-lab", b"not JSON".to_vec(), 400),
            ("POST", "pero-app://other-app", b"{}".to_vec(), 503),
        ] {
            let response = apps.serve("control-lab", Request::builder()
                .uri("pero-app://control-lab/host/environment").method(method).header("Origin", origin)
                .body(body).unwrap());
            assert_eq!(response.status(), status);
            assert!(requests.try_recv().is_err());
        }
    }
}
