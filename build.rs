use std::{env, path::PathBuf, process::Command};

fn main() {
    println!("cargo:rerun-if-changed=package.blood");
    println!("cargo:rerun-if-changed=src/core");
    let out = PathBuf::from(env::var_os("OUT_DIR").unwrap());
    let status = Command::new("blood")
        .args(["build", "matrix", "--emit", "staticlib", "--emit-header"])
        .arg(out.join("matrix.h"))
        .arg("-o")
        .arg(out.join("libmatrix_core.a"))
        .status()
        .expect("Install Blood 0.0.22 and ensure `blood` is on PATH");
    assert!(status.success(), "Blood core build failed: {status}");
    println!("cargo:rustc-link-search=native={}", out.display());
    println!("cargo:rustc-link-lib=static=matrix_core");
}
