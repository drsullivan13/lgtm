//! Compiles the Blood engine and the Objective-C files for the target that Cargo is building and links them.
use std::{env, path::PathBuf, process::Command};

const OBJC: [&str; 3] = ["net", "remind", "account"];

fn main() {
    let engine = PathBuf::from(env::var("CARGO_MANIFEST_DIR").unwrap()).join("../engine");
    for file in ["main.blood", "race.blood", "package.blood"] {
        println!("cargo:rerun-if-changed={}", engine.join(file).display());
    }
    for file in OBJC { println!("cargo:rerun-if-changed=src/{file}.m") }
    println!("cargo:rerun-if-env-changed=BLOOD");

    let blood = env::var("BLOOD")
        .unwrap_or_else(|_| format!("{}/.blood/bin/blood", env::var("HOME").unwrap()));
    let out = PathBuf::from(env::var("OUT_DIR").unwrap());
    let mut build = Command::new(&blood);
    build.current_dir(&engine).args(["build", "engine.root", "--emit", "staticlib", "-o"]);
    build.arg(out.join("libfl_engine.a"));
    let (sdk, clang) = match env::var("TARGET").unwrap().as_str() {
        "aarch64-apple-ios" => {
            build.args(["--target", "ios-arm64"]);
            ("iphoneos", "arm64-apple-ios15.0")
        }
        "aarch64-apple-ios-sim" => {
            build.args(["--target", "ios-sim-arm64"]);
            ("iphonesimulator", "arm64-apple-ios15.0-simulator")
        }
        // On a Mac, for the tests.
        target if target == env::var("HOST").unwrap() => ("macosx", "arm64-apple-macosx13.0"),
        target => panic!("the Blood engine isn't set up for {target}"),
    };
    let status = build.status().unwrap_or_else(|e| panic!("could not run {blood}: {e}"));
    assert!(status.success(), "blood build failed");
    println!("cargo:rustc-link-search=native={}", out.display());
    println!("cargo:rustc-link-lib=static=fl_engine");

    let run = |tool: &mut Command| assert!(tool.status().is_ok_and(|s| s.success()), "{tool:?} failed");
    let objects = OBJC.map(|file| {
        let object = out.join(file).with_extension("o");
        run(Command::new("xcrun").args(["--sdk", sdk, "clang", "-target", clang, "-fobjc-arc", "-Wall", "-Werror", "-Os", "-c"])
            .arg(format!("src/{file}.m")).arg("-o").arg(&object));
        object
    });
    let library = out.join("libphone.a");
    let _ = std::fs::remove_file(&library);
    run(Command::new("xcrun").args(["ar", "rcs"]).arg(&library).args(&objects));
    println!("cargo:rustc-link-lib=static=phone");
    println!("cargo:rustc-link-lib=framework=Foundation");
    if sdk != "macosx" {
        for name in ["UIKit", "UserNotifications"] { println!("cargo:rustc-link-lib=framework={name}") }
    }
    // Leave out frameworks that nothing refers to, which with `NO_PHOTO_PICKER` in main.rs includes PhotosUI.
    println!("cargo:rustc-link-arg-bins=-Wl,-dead_strip_dylibs");
}
