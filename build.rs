use std::{env, path::PathBuf, process::Command};

fn main() {
    println!("cargo:rerun-if-changed=native/sdl_bridge.c");
    if env::var_os("CARGO_FEATURE_NATIVE").is_none() {
        return;
    }
    let out = PathBuf::from(env::var_os("OUT_DIR").expect("OUT_DIR"));
    let object = out.join("sdl_bridge.o");
    let archive = out.join("libpl_bridge.a");
    let flags = Command::new("pkg-config")
        .args(["--cflags", "sdl2"])
        .output()
        .expect("pkg-config required for native feature");
    assert!(
        flags.status.success(),
        "SDL2 development headers required: {}",
        String::from_utf8_lossy(&flags.stderr)
    );
    let flags = String::from_utf8(flags.stdout).expect("UTF-8 flags");
    let status = Command::new(env::var_os("CC").unwrap_or_else(|| "cc".into()))
        .args(["-std=c11", "-O2", "-Wall", "-Wextra", "-Werror"])
        .args(flags.split_whitespace())
        .args(["-c", "native/sdl_bridge.c", "-o"])
        .arg(&object)
        .status()
        .expect("C compiler required");
    assert!(status.success(), "SDL bridge compile failed");
    let status = Command::new(env::var_os("AR").unwrap_or_else(|| "ar".into()))
        .arg("crs")
        .arg(&archive)
        .arg(&object)
        .status()
        .expect("archiver required");
    assert!(status.success(), "SDL bridge archive failed");
    println!("cargo:rustc-link-search=native={}", out.display());
    println!("cargo:rustc-link-lib=static=pl_bridge");
    let libs = Command::new("pkg-config")
        .args(["--libs", "sdl2"])
        .output()
        .expect("SDL2 pkg-config");
    assert!(
        libs.status.success(),
        "SDL2 library required: {}",
        String::from_utf8_lossy(&libs.stderr)
    );
    for flag in String::from_utf8(libs.stdout)
        .expect("UTF-8 flags")
        .split_whitespace()
    {
        if let Some(dir) = flag.strip_prefix("-L") {
            println!("cargo:rustc-link-search=native={dir}");
        } else if let Some(lib) = flag.strip_prefix("-l") {
            println!("cargo:rustc-link-lib={lib}");
        } else {
            println!("cargo:rustc-link-arg={flag}");
        }
    }
}
