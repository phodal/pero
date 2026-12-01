//! Convert bundled React previews into IR and open or inspect the native scene.

mod assets;
mod clock_scan;
mod css;
mod facts;
mod js;
#[cfg(feature = "gpui-preview")]
mod native;
mod preview;
mod program;
mod session;
mod structure;

use std::fs;
use std::path::{Path, PathBuf};

use facts::JsFile;

fn main() {
    let mut args = std::env::args().skip(1);
    let mut root: Option<PathBuf> = None;
    let mut out_dir = default_out();
    let mut all = false;
    let mut open = None;
    let mut snapshot = false;
    let mut look = None;
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--root" => root = Some(PathBuf::from(args.next().expect("--root needs a path"))),
            "--out" => out_dir = PathBuf::from(args.next().expect("--out needs a path")),
            "--all" => all = true,
            "--preview" | "--snapshot" => {
                snapshot = arg == "--snapshot";
                open = Some(PathBuf::from(args.next().expect("expected an IR path")));
            }
            "--look" => look = Some(args.next().expect("--look needs a theme name")),
            "--help" | "-h" => {
                print_help();
                return;
            }
            other => {
                eprintln!("unknown argument {other}");
                std::process::exit(2);
            }
        }
    }
    if let Some(path) = open {
        let data = fs::read(&path).unwrap_or_else(|err| fail(format!("{}: {err}", path.display())));
        let input: program::ViewInput = serde_json::from_slice(&data)
            .unwrap_or_else(|err| fail(format!("{}: {err}", path.display())));
        if snapshot {
            let mut preview =
                session::Session::new(&input, look.as_deref()).unwrap_or_else(|err| fail(err));
            let scene = preview
                .snapshot(
                    0.0,
                    session::Layout {
                        width: 1000.0,
                        height: 750.0,
                        bounds: &Default::default(),
                        computed: &Default::default(),
                        dark: false,
                        reduced_motion: false,
                    },
                )
                .unwrap_or_else(|err| fail(err));
            #[cfg(feature = "gpui-preview")]
            {
                let mut output = serde_json::to_value(&scene).expect("serialize scene");
                output["computed_styles"] =
                    serde_json::to_value(native::computed_styles(&input, &preview.look, &scene))
                        .expect("serialize computed styles");
                println!("{output}");
            }
            #[cfg(not(feature = "gpui-preview"))]
            println!(
                "{}",
                serde_json::to_string(&scene).expect("serialize scene")
            );
        } else {
            #[cfg(feature = "gpui-preview")]
            native::open(input, look.as_deref()).unwrap_or_else(|err| fail(err));
            #[cfg(not(feature = "gpui-preview"))]
            fail("enable the gpui-preview Cargo feature to open a preview".to_owned());
        }
        return;
    }
    match (root, all) {
        (Some(root), false) => run_one(&root, &out_dir),
        (root, _) => run_all(&root.unwrap_or_else(default_components), &out_dir),
    }
}

fn fail(message: String) -> ! {
    eprintln!("{message}");
    std::process::exit(1);
}

fn print_help() {
    println!(
        "affect-convert [--root <preview dir>] [--out <dir>]
affect-convert --all [--root <components dir>] [--out <dir>]
affect-convert --snapshot <ir.json> [--look <look>]
affect-convert --preview <ir.json> [--look <look>]"
    );

    println!("Without --root, converts all captured previews. Conversion writes <slug>.ir.json.");
}

fn run_one(root: &Path, out_dir: &Path) {
    let slug = slug_name(root)
        .unwrap_or_else(|| fail(format!("invalid preview directory: {}", root.display())));
    let scan = scan_modules(root);
    if let Some(reason) = preview::miss_reason(&scan.files, scan.stubs) {
        fail(format!("{slug}: {reason}"));
    }
    let sheets = load_css(&scan.files, root);
    let mut ir = preview::assemble(&slug, &scan.files, &sheets);
    assets::load_shared(root, &mut ir.program);
    fs::create_dir_all(out_dir).unwrap_or_else(|err| fail(format!("{}: {err}", out_dir.display())));
    write_ir(out_dir, &ir);
    println!(
        "wrote {}",
        out_dir.join(format!("{slug}.ir.json")).display()
    );
}

fn write_ir(out_dir: &Path, ir: &preview::PreviewIr) {
    let path = out_dir.join(format!("{}.ir.json", ir.slug));
    fs::write(&path, preview::to_json(ir))
        .unwrap_or_else(|err| fail(format!("{}: {err}", path.display())));
}

fn run_all(root: &Path, out_dir: &Path) {
    if !root.is_dir() {
        eprintln!("no components directory at {}", root.display());
        std::process::exit(1);
    }
    let mut slugs: Vec<PathBuf> = match fs::read_dir(root) {
        Ok(entries) => entries
            .flatten()
            .map(|entry| entry.path())
            .filter(|path| path.is_dir())
            .collect(),
        Err(err) => {
            eprintln!("read {}: {err}", root.display());
            std::process::exit(1);
        }
    };
    slugs.sort();
    if !slugs
        .iter()
        .any(|path| path.join("clean").is_dir() || path.join("default").is_dir())
    {
        eprintln!(
            "--all expects a directory of preview slugs; each child should contain clean/ or default/"
        );
        eprintln!("got {}", root.display());
        std::process::exit(2);
    }
    fs::create_dir_all(out_dir).unwrap_or_else(|err| panic!("create {}: {err}", out_dir.display()));

    let mut ir_count = 0;
    let mut stub_only = 0;
    let mut parse_failed = 0;
    let mut no_module = 0;
    let mut stub_files = 0;
    for slug_dir in &slugs {
        let Some(slug) = slug_name(slug_dir) else {
            continue;
        };
        let scan = scan_modules(slug_dir);
        stub_files += scan.stubs;
        let ir = if let Some(error) = preview::miss_reason(&scan.files, scan.stubs) {
            match error {
                "stub only" => stub_only += 1,
                "javascript parse failed" => parse_failed += 1,
                _ => no_module += 1,
            }
            println!("miss {slug} {error}");
            preview::missing(&slug, error)
        } else {
            ir_count += 1;
            let sheets = load_css(&scan.files, slug_dir);
            let mut built = preview::assemble(&slug, &scan.files, &sheets);
            assets::load_shared(slug_dir, &mut built.program);
            println!(
                "ir {slug} strings={} classes={} colors={} keyframes={} {}",
                built.strings.len(),
                built.class_names.len(),
                built.colors.len(),
                built.keyframes.len(),
                clock_brief(&built.clock),
            );
            built
        };
        write_ir(out_dir, &ir);
    }
    println!(
        "batch slugs={} ir={ir_count} stub_only={stub_only} parse_failed={parse_failed} no_module={no_module} stub_files={stub_files}",
        slugs.len()
    );
}

fn clock_brief(clock: &preview::ClockIr) -> String {
    let mut parts = Vec::new();
    if let Some(value) = clock.minute_ms {
        parts.push(format!("minute={value}"));
    }
    if let Some(value) = clock.speed {
        parts.push(format!("speed={value}"));
    }
    if let Some(value) = clock.span_ms {
        parts.push(format!("span={value}"));
    }
    if let Some(value) = clock.interval_ms {
        parts.push(format!("interval={value}"));
    }
    if let Some(value) = clock.layout_duration_ms {
        parts.push(format!("layout={value}"));
    }
    if !clock.gates.is_empty() {
        parts.push(format!("gates={}", clock.gates.len()));
    }
    if !clock.series.is_empty() {
        parts.push(format!("series={}", clock.series.len()));
    }
    if parts.is_empty() {
        "clock none".to_string()
    } else {
        format!("clock {}", parts.join(" "))
    }
}

fn slug_name(path: &Path) -> Option<String> {
    let name = path.file_name()?.to_str()?;
    if !name.is_empty()
        && name
            .chars()
            .all(|ch| ch.is_ascii_alphanumeric() || ch == '-' || ch == '_')
    {
        Some(name.to_string())
    } else {
        None
    }
}

fn default_components() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../../tmp/affectui-agents/components")
}

fn default_out() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("out")
}

struct ModuleScan {
    files: Vec<JsFile>,
    stubs: usize,
}

fn scan_modules(root: &Path) -> ModuleScan {
    let mut files = Vec::new();
    let mut stubs = 0;
    for look in ["clean", "default"] {
        let dir = root.join(look);
        let Ok(entries) = fs::read_dir(&dir) else {
            continue;
        };
        let mut paths: Vec<PathBuf> = entries.flatten().map(|entry| entry.path()).collect();
        paths.sort();
        for path in paths {
            let Some(name) = path.file_name().and_then(|n| n.to_str()) else {
                continue;
            };
            if !name.ends_with(".js")
                || !(name.starts_with("demo") || name.starts_with("component"))
            {
                continue;
            }
            let Ok(source) = fs::read_to_string(&path) else {
                continue;
            };
            if source.trim() == "var e=``;export{e as default};" {
                stubs += 1;
                continue;
            }
            let role = if name.starts_with("demo") {
                "demo"
            } else {
                "component"
            };
            files.push(js::parse_module(
                &format!("{look}/{name}"),
                look,
                role,
                &source,
            ));
        }
    }
    ModuleScan { files, stubs }
}

fn load_css(files: &[JsFile], root: &Path) -> Vec<facts::CssSheet> {
    let mut sheets = Vec::new();
    for look in ["clean", "default"] {
        let look_dir = root.join(look);
        let mut asset_paths: Vec<_> = fs::read_dir(&look_dir)
            .into_iter()
            .flatten()
            .filter_map(Result::ok)
            .map(|entry| entry.path())
            .filter(|path| path.extension().is_some_and(|ext| ext == "css"))
            .filter(|path| {
                !path
                    .file_name()
                    .is_some_and(|name| name.to_string_lossy().contains(".js.extracted"))
            })
            .collect();
        asset_paths.sort();

        for file in files.iter().filter(|file| file.stat.look == look) {
            for template in &file.css_templates {
                let path = format!("{}#{}", file.stat.path, template.start);
                let mut sheet = css::parse_stylesheet(look, "template", &path, &template.css);
                sheet.substitutions.clone_from(&template.substitutions);
                if sheet.style_rules > 0 || !sheet.keyframes.is_empty() {
                    add_stylesheet(&mut sheets, sheet);
                }
            }
            for import in &file.css_imports {
                let path = Path::new(import);
                if import.starts_with("./")
                    && !path
                        .components()
                        .any(|part| part == std::path::Component::ParentDir)
                {
                    let path = look_dir.join(path);
                    if !asset_paths.contains(&path) {
                        asset_paths.push(path);
                    }
                }
            }
        }

        for path in asset_paths {
            let Ok(source) = fs::read_to_string(&path) else {
                continue;
            };
            let text = source.trim();
            // Some captures of the Tool Call Card stored source code in styles.css.
            if !text.starts_with("\"use client\"") && !text.starts_with("'use client'") {
                let origin = if path.file_name().is_some_and(|name| name == "styles.css") {
                    "styles.css"
                } else {
                    "import"
                };
                let relative = path.strip_prefix(root).unwrap_or(&path).to_string_lossy();
                add_stylesheet(
                    &mut sheets,
                    css::parse_stylesheet(look, origin, &relative, text),
                );
            }
        }
    }
    sheets
}

fn add_stylesheet(sheets: &mut Vec<facts::CssSheet>, sheet: facts::CssSheet) {
    if let Some(existing) = sheets.iter_mut().find(|existing| {
        existing.look == sheet.look
            && existing.rules == sheet.rules
            && existing.keyframes == sheet.keyframes
            && existing.errors.is_empty()
            && sheet.errors.is_empty()
            && existing.warning_count == 0
            && sheet.warning_count == 0
    }) {
        if existing.path != sheet.path && !existing.equivalent_paths.contains(&sheet.path) {
            existing.equivalent_paths.push(sheet.path);
        }
    } else {
        sheets.push(sheet);
    }
}
