use std::{env, path::PathBuf, process::Command};

fn main() {
    if env::var("CARGO_CFG_TARGET_OS").unwrap() != "macos"
        || env::var_os("CARGO_FEATURE_NATIVE").is_none()
    {
        return;
    }
    println!("cargo:rustc-link-lib=framework=Speech");
    println!("cargo:rustc-link-lib=framework=AVFoundation");
    let out = PathBuf::from(env::var_os("OUT_DIR").unwrap());
    let arch = if env::var("CARGO_CFG_TARGET_ARCH").unwrap() == "aarch64" {
        "arm64"
    } else {
        "x86_64"
    };
    for source in ["pick_overlay", "quick_dictation"] {
        println!("cargo:rerun-if-changed=src/{source}.m");
        assert!(
            Command::new("xcrun")
                .args([
                    "clang",
                    "-arch",
                    arch,
                    "-fobjc-arc",
                    "-fblocks",
                    if env::var_os("CARGO_FEATURE_NATIVE_PROBE").is_some() {
                        "-DPERO_PICK_PROBE=1"
                    } else {
                        "-DPERO_PICK_PROBE=0"
                    },
                    "-mmacosx-version-min=13.0",
                    "-Werror",
                    "-c",
                    &format!("src/{source}.m"),
                    "-o"
                ])
                .arg(out.join(format!("{source}.o")))
                .status()
                .unwrap()
                .success()
        );
    }
    let archive = out.join("libpick_overlay.a");
    if archive.exists() {
        std::fs::remove_file(&archive).unwrap();
    }
    assert!(
        Command::new("ar")
            .arg("crs")
            .arg(archive)
            .arg(out.join("pick_overlay.o"))
            .arg(out.join("quick_dictation.o"))
            .status()
            .unwrap()
            .success()
    );
    println!("cargo:rustc-link-search=native={}", out.display());
    println!("cargo:rustc-link-lib=static=pick_overlay");
}
