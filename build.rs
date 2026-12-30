use std::{env, path::PathBuf, process::Command};

// Cargo can find MSVC from an ordinary PowerShell session even when rc.exe
// is absent from PATH. Look for the Windows 10/11 SDK alongside MSVC.
fn resource_compiler() -> PathBuf {
    if let Some(paths) = env::var_os("PATH") {
        if let Some(rc) = env::split_paths(&paths)
            .map(|p| p.join("rc.exe"))
            .find(|p| p.is_file())
        {
            return rc;
        }
    }
    let root = PathBuf::from(env::var_os("ProgramFiles(x86)").unwrap_or_default())
        .join("Windows Kits/10/bin");
    let mut found = std::fs::read_dir(root)
        .into_iter()
        .flatten()
        .flatten()
        .map(|e| e.path().join("x64/rc.exe"))
        .filter(|p| p.is_file())
        .collect::<Vec<_>>();
    found.sort();
    found.pop().unwrap_or_else(|| "rc.exe".into())
}

fn main() {
    if env::var("CARGO_CFG_TARGET_OS").as_deref() != Ok("windows") {
        return;
    }
    println!("cargo:rerun-if-changed=assets/windows.rc");
    println!("cargo:rerun-if-changed=assets/zplayer.ico");
    let msvc = env::var("CARGO_CFG_TARGET_ENV").as_deref() == Ok("msvc");
    let out =
        PathBuf::from(env::var_os("OUT_DIR").unwrap()).join(if msvc { "app.res" } else { "app.o" });
    let status = if msvc {
        Command::new(resource_compiler())
            .args(["/nologo", "/fo"])
            .arg(&out)
            .arg("assets/windows.rc")
            .status()
    } else {
        let tool = if env::var("CARGO_CFG_TARGET_ARCH").as_deref() == Ok("aarch64") {
            "aarch64-w64-mingw32-windres"
        } else if cfg!(windows) {
            "windres"
        } else {
            "x86_64-w64-mingw32-windres"
        };
        Command::new(tool)
            .args(["-i", "assets/windows.rc", "-O", "coff", "-o"])
            .arg(&out)
            .status()
    };
    assert!(
        status
            .expect("Windows SDK rc.exe or MinGW windres required")
            .success()
    );
    println!("cargo:rustc-link-arg={}", out.display());
}
