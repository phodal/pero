use std::fs;
use std::path::Path;
use std::process::Command;

use serde_json::Value;

fn write(root: &Path, relative: &str, contents: &str) {
    let path = root.join(relative);
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(path, contents).unwrap();
}

#[test]
fn converts_preview_syntax_through_the_cli() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path().join("components");
    let out = dir.path().join("ir");
    write(
        &root,
        "card/clean/demo.js",
        r##"
            import {jsx as node} from "react/jsx-runtime";
            import "./theme.css";
            const count = 4, series = [count, count + 1], unrelated = 60_000;
            const title = "Hello from a binding";
            const seed = {duration: 8000, title};
            const scale = 30;
            function clock(scale = 2) {
                requestAnimationFrame(clock);
                setInterval(clock, scale);
                const now = Date.now() * scale;
                if (now >= 4) {}
            }
            const small = `.ui-small { --ui-small-bg: #123; }`;
            const large = `.ui-base { --ui-container-bg: #abc; padding: 10px; }`;
            const one = r["jsx"]("span", {children: title});
            export default function Preview({handle, rest, active, rows}) {
                return node("section", {
                    className: `ui-base ui-dynamic-${count}`,
                    ...rest,
                    children: [one, active && r.jsx("button", {
                        className: active ? "ui-primary" : "ui-secondary",
                        "data-kind": "keep",
                        onClickCapture: event => handle(event),
                        children: `Remaining: ${count}`,
                    }), rows.map((item) => {
                        return r.jsxDEV("li", {children: item.name}, item.id);
                    })],
                });
            }
        "##,
    );
    write(
        &root,
        "card/clean/theme.css",
        r#"
            @layer widgets {
                :is(.ui-primary, .ui-secondary)[data-kind="keep"] {
                    animation: pulse 420ms var(--ui-ease) 80ms both;
                    color: red !important;
                }
                .ui-primary[data-kind="ignore"] { color: white; }
                .ui-secondary {animation-name: fade; animation-duration: 300ms;}
                .ui-base { & > .ui-small { opacity: .5; } }
            }
            :where(.dark, [data-theme="dark"]) .ui-base { --ui-container-bg: transparent; }
            .ui-darkened { --ui-still-light: blue; }
            @keyframes pulse { from, 50% { opacity: .2; } to { opacity: 1; } }
            @keyframes fade { to { opacity: 0; } }
        "#,
    );
    write(
        &root,
        "card/default/styles.css",
        ".ui-base { color: black; }",
    );
    write(
        &root,
        "short/clean/demo.js",
        r#"export default r.jsx("span",{children:"Visible"});"#,
    );
    write(
        &root,
        "stub/clean/demo.js",
        "var e=``;export{e as default};\n",
    );
    write(
        &root,
        "broken/clean/demo.js",
        r#"r.jsx("span", {children: "Partial data"}); return 42;"#,
    );
    let run = Command::new(env!("CARGO_BIN_EXE_affect-convert"))
        .args(["--all", "--root"])
        .arg(&root)
        .arg("--out")
        .arg(&out)
        .output()
        .unwrap();
    assert!(
        run.status.success(),
        "{}",
        String::from_utf8_lossy(&run.stderr)
    );

    let read = |slug| {
        serde_json::from_slice::<Value>(&fs::read(out.join(format!("{slug}.ir.json"))).unwrap())
            .unwrap()
    };
    assert_eq!(read("short")["strings"][0]["text"], "Visible");
    assert_eq!(read("stub")["error"], "stub only");
    assert_eq!(read("broken")["error"], "javascript parse failed");

    let ir = read("card");
    let clock = &ir["clock"];
    assert!(clock["minute_ms"].is_null());
    assert!(clock["speed"].is_null());
    assert!(clock["interval_ms"].is_null());
    assert!(clock["layout_duration_ms"].is_null());
    assert_eq!(clock["gates"], serde_json::json!([4.0]));
    assert_eq!(clock["series"], serde_json::json!([[4.0, 5.0]]));
    assert!(
        ir["strings"]
            .as_array()
            .unwrap()
            .iter()
            .any(|entry| { entry["role"] == "jsx.template" && entry["text"] == "Remaining: {}" })
    );
    let colors = ir["colors"].as_array().unwrap();
    assert!(
        colors
            .iter()
            .any(|color| color["variable"] == "--ui-small-bg")
    );
    assert!(
        colors
            .iter()
            .any(|color| color["variable"] == "--ui-still-light" && color["theme"] == "light")
    );
    assert!(colors.iter().any(|color| {
        color["variable"] == "--ui-container-bg"
            && color["theme"] == "dark"
            && color["rgba"] == "0x00000000"
    }));
    let keyframes = ir["keyframes"].as_array().unwrap();
    assert!(keyframes.iter().any(|motion| {
        motion["name"] == "pulse" && motion["duration_ms"] == 420.0 && motion["delay_ms"] == 80.0
    }));
    assert!(
        keyframes
            .iter()
            .any(|motion| motion["name"] == "fade" && motion["duration_ms"] == 300.0)
    );

    let structure = &ir["structure"];
    let elements = structure["modules"][0]["elements"].as_array().unwrap();
    let section = elements.iter().find(|el| el["tag"] == "section").unwrap();
    let tags: Vec<_> = section["children"]
        .as_array()
        .unwrap()
        .iter()
        .map(|id| {
            &elements
                .iter()
                .find(|element| element["id"] == *id)
                .unwrap()["tag"]
        })
        .collect();
    assert_eq!(tags, ["span", "button", "li"]);
    assert_eq!(section["classes"][0], "ui-base");
    let props = section["props"].as_array().unwrap();
    assert!(
        props
            .iter()
            .any(|prop| prop["kind"] == "spread" && prop["expression"] == "rest")
    );
    assert!(props.iter().any(|prop| {
        prop["kind"] == "children"
            && prop["parts"]
                .as_array()
                .unwrap()
                .contains(&section["children"][1])
    }));
    let button = elements.iter().find(|el| el["tag"] == "button").unwrap();
    assert!(button["props"].as_array().unwrap().iter().any(|prop| {
        prop["kind"] == "event"
            && prop["name"] == "onClickCapture"
            && prop["expression"] == "event => handle(event)"
    }));

    let sheets = structure["stylesheets"].as_array().unwrap();
    let rules = button["style_candidates"]
        .as_array()
        .unwrap()
        .iter()
        .map(|link| {
            let sheet = &sheets[link["sheet"].as_u64().unwrap() as usize];
            assert_eq!(sheet["look"], "clean");
            &sheet["rules"][link["rule"].as_u64().unwrap() as usize]
        })
        .collect::<Vec<_>>();
    let pulse_rule = rules
        .iter()
        .find(|rule| rule["selector"].as_str().unwrap().contains("keep"))
        .unwrap();
    assert_eq!(pulse_rule["context"][0], "@layer widgets");
    assert!(
        pulse_rule["declarations"]
            .as_array()
            .unwrap()
            .iter()
            .any(|decl| { decl["property"] == "color" && decl["important"] == true })
    );
    assert!(
        rules
            .iter()
            .all(|rule| !rule["selector"].as_str().unwrap().contains("ignore"))
    );
    let imported = sheets
        .iter()
        .find(|sheet| sheet["origin"] == "import")
        .unwrap();
    let pulse = imported["keyframes"]
        .as_array()
        .unwrap()
        .iter()
        .find(|frame| frame["name"] == "pulse")
        .unwrap();
    assert_eq!(pulse["steps"][0]["declarations"][0]["property"], "opacity");
    assert_eq!(pulse["steps"][0]["declarations"][0]["value"], ".2");
}

#[test]
fn single_and_batch_use_the_same_program_for_unrelated_preview_names() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path().join("components");
    let batch = dir.path().join("batch");
    let single = dir.path().join("single");
    for (slug, label) in [("custom-composer", "Compose"), ("graph-preview", "Graph")] {
        write(
            &root,
            &format!("{slug}/clean/demo.js"),
            &format!(
                "import {{jsx}} from 'react/jsx-runtime'; export default () => jsx('button', {{children: '{label}'}});"
            ),
        );
        let output = Command::new(env!("CARGO_BIN_EXE_affect-convert"))
            .arg("--root")
            .arg(root.join(slug))
            .arg("--out")
            .arg(&single)
            .output()
            .unwrap();
        assert!(
            output.status.success(),
            "{}",
            String::from_utf8_lossy(&output.stderr)
        );
    }
    let output = Command::new(env!("CARGO_BIN_EXE_affect-convert"))
        .args(["--all", "--root"])
        .arg(&root)
        .arg("--out")
        .arg(&batch)
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    for (slug, label) in [("custom-composer", "Compose"), ("graph-preview", "Graph")] {
        let artifact = format!("{slug}.ir.json");
        assert_eq!(
            fs::read(batch.join(&artifact)).unwrap(),
            fs::read(single.join(&artifact)).unwrap()
        );
        let snapshot = Command::new(env!("CARGO_BIN_EXE_affect-convert"))
            .arg("--snapshot")
            .arg(batch.join(artifact))
            .output()
            .unwrap();
        assert!(
            snapshot.status.success(),
            "{}",
            String::from_utf8_lossy(&snapshot.stderr)
        );
        let scene: Value = serde_json::from_slice(&snapshot.stdout).unwrap();
        assert_eq!(scene["tree"][0]["tag"], "button");
        assert_eq!(scene["tree"][0]["children"][0]["text"], label);
    }
}
