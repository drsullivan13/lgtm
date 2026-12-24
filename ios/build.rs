//! Compiles the Blood engine for the target that Cargo is building and links it.
use std::{env, path::PathBuf, process::Command};

fn main() {
    let engine = PathBuf::from(env::var("CARGO_MANIFEST_DIR").unwrap()).join("../engine");
    for file in ["main.blood", "race.blood", "package.blood"] {
        println!("cargo:rerun-if-changed={}", engine.join(file).display());
    }
    println!("cargo:rerun-if-env-changed=BLOOD");

    let blood = env::var("BLOOD")
        .unwrap_or_else(|_| format!("{}/.blood/bin/blood", env::var("HOME").unwrap()));
    let out = PathBuf::from(env::var("OUT_DIR").unwrap());
    let mut build = Command::new(&blood);
    build.current_dir(&engine).args(["build", "engine.root", "--emit", "staticlib", "-o"]);
    build.arg(out.join("libfl_engine.a"));
    match env::var("TARGET").unwrap().as_str() {
        "aarch64-apple-ios" => {
            build.args(["--target", "ios-arm64"]);
        }
        "aarch64-apple-ios-sim" => {
            build.args(["--target", "ios-sim-arm64"]);
        }
        target if target == env::var("HOST").unwrap() => {}
        target => panic!("the Blood engine isn't set up for {target}"),
    }
    let status = build.status().unwrap_or_else(|e| panic!("could not run {blood}: {e}"));
    assert!(status.success(), "blood build failed");
    println!("cargo:rustc-link-search=native={}", out.display());
    println!("cargo:rustc-link-lib=static=fl_engine");
}
