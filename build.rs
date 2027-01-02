use std::{env, path::PathBuf, process::Command};

// Cargo can find MSVC from an ordinary PowerShell session even when rc.exe
// is absent from PATH. Look for the Windows 10/11 SDK alongside MSVC.
fn resource_compiler() -> PathBuf {
    if let Some(paths) = env::var_os("PATH")
        && let Some(rc) = env::split_paths(&paths)
            .map(|p| p.join("rc.exe"))
            .find(|p| p.is_file())
    {
        return rc;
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
    println!("cargo:rerun-if-changed=src/changes.tsv");
    let notes = std::fs::read_to_string("src/changes.tsv").expect("release notes");
    let (current, previous) = notes.lines().next().unwrap().split_once('\t').unwrap();
    assert_eq!(current, env!("CARGO_PKG_VERSION"), "refresh release notes");
    assert!(
        previous.split('.').count() == 3 && previous.split('.').all(|v| v.parse::<u32>().is_ok())
    );
    println!("cargo:rustc-env=ZPLAYER_PREVIOUS={previous}");
    let mac = env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("macos");
    // 1.5.0 and 1.5.1 shipped only on Windows and Linux.
    let previous_platform = if mac && current == "1.5.2" {
        "1.4.4"
    } else {
        previous
    };
    println!("cargo:rustc-env=ZPLAYER_PREVIOUS_PLATFORM={previous_platform}");
    if mac {
        println!("cargo:rerun-if-changed=macos/App.m");
        println!("cargo:rerun-if-env-changed=MPV_PREFIX");
        let prefix =
            PathBuf::from(env::var_os("MPV_PREFIX").expect("set MPV_PREFIX to brew --prefix mpv"));
        let obj = PathBuf::from(env::var_os("OUT_DIR").unwrap()).join("App.o");
        assert!(
            Command::new("clang")
                .args([
                    "-fobjc-arc",
                    "-fblocks",
                    "-Os",
                    "-Wno-deprecated-declarations",
                    "-c",
                    "macos/App.m",
                    "-I"
                ])
                .arg(prefix.join("include"))
                .arg("-o")
                .arg(&obj)
                .status()
                .unwrap()
                .success()
        );
        println!("cargo:rustc-link-arg={}", obj.display());
        println!(
            "cargo:rustc-link-search=native={}",
            prefix.join("lib").display()
        );
        println!("cargo:rustc-link-lib=mpv");
        println!("cargo:rustc-link-lib=framework=AppKit");
        println!("cargo:rustc-link-lib=framework=OpenGL");
        return;
    }
    if env::var("CARGO_CFG_TARGET_OS").as_deref() != Ok("windows") {
        return;
    }
    // Embed the helper without indentation and comment-only lines. Never
    // rewrite commands or quoted arguments. Windows CI parses the result
    // and checks token equivalence with the maintained PowerShell source.
    println!("cargo:rerun-if-changed=tools/update.ps1");
    let src = std::fs::read_to_string("tools/update.ps1").expect("update helper");
    let compact = src
        .lines()
        .map(str::trim_start)
        .filter(|line| !line.is_empty() && !line.starts_with('#'))
        .collect::<Vec<_>>()
        .join("\n");
    std::fs::write(
        PathBuf::from(env::var_os("OUT_DIR").unwrap()).join("helper.ps1"),
        compact,
    )
    .expect("write embedded helper");
    println!("cargo:rerun-if-changed=assets/windows.rc");
    println!("cargo:rerun-if-changed=assets/zplayer.ico");
    println!("cargo:rerun-if-changed=assets/media");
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
