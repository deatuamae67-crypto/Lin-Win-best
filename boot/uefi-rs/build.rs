use std::{env, path::PathBuf, process::Command};
fn main() {
    let root =
        PathBuf::from(env::var_os("CARGO_MANIFEST_DIR").unwrap()).join("../../kernel/hal-cpp");
    let obj = PathBuf::from(env::var_os("OUT_DIR").unwrap()).join("serial.obj");
    println!(
        "cargo:rerun-if-changed={}",
        root.join("serial.cpp").display()
    );
    println!(
        "cargo:rerun-if-changed={}",
        root.join("serial.hpp").display()
    );
    println!("cargo:rerun-if-env-changed=LINWIN_CLANGXX");
    println!("cargo:rustc-link-arg=/timestamp:0");
    // Exclude the directory-dependent CodeView PDB identifier from release media.
    if env::var("PROFILE").as_deref() == Ok("release") {
        println!("cargo:rustc-link-arg=/debug:none");
    }
    let compiler = env::var_os("LINWIN_CLANGXX").unwrap_or_else(|| "clang++".into());
    let status = Command::new(compiler)
        .args([
            "--target=x86_64-pc-windows-msvc",
            "-std=c++17",
            "-mno-red-zone",
            "-ffreestanding",
            "-fno-exceptions",
            "-fno-rtti",
            "-fno-stack-protector",
            "-O2",
            "-c",
        ])
        .arg(root.join("serial.cpp"))
        .arg("-o")
        .arg(&obj)
        .status()
        .expect("clang++ required");
    assert!(status.success(), "HAL compilation failed");
    println!("cargo:rustc-link-arg={}", obj.display());
}
