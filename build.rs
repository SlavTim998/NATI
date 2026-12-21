use std::{env, fs, path::PathBuf, process::Command};

fn main() {
    println!("cargo:rerun-if-changed=build.rs");
    println!("cargo:rerun-if-changed=Cargo.toml");
    let version = env::var("CARGO_PKG_VERSION").unwrap().replace('-', ".");
    println!("cargo:rustc-env=NATI_VERSION={version}");
    if env::var("CARGO_CFG_TARGET_OS").unwrap() != "windows" {
        return;
    }
    let v: Vec<_> = version.split('.').collect();
    assert_eq!(v.len(), 7);
    // The Windows numeric tuple uses a 16-bit field for the date.
    let numeric = format!(
        "{},{},{},{}",
        v[0],
        v[1],
        v[4].parse::<u16>().unwrap() * 512
            + v[3].parse::<u16>().unwrap() * 32
            + v[2].parse::<u16>().unwrap(),
        v[5]
    );
    let flags = if v[6] == "full" { 0 } else { 2 };
    let out = PathBuf::from(env::var_os("OUT_DIR").unwrap());
    println!("cargo:rerun-if-changed=NATI.ico");
    let icon = PathBuf::from(env::var_os("CARGO_MANIFEST_DIR").unwrap())
        .join("NATI.ico")
        .to_string_lossy()
        .replace('\\', "/");
    let rc = out.join("version.rc");
    fs::write(
        &rc,
        format!(
            r#"
101 ICON "{icon}"
1 VERSIONINFO
FILEVERSION {numeric}
PRODUCTVERSION {numeric}
FILEFLAGSMASK 0x3fL
FILEFLAGS {flags}
FILEOS 0x40004L
FILETYPE 1
BEGIN
 BLOCK "StringFileInfo"
 BEGIN
  BLOCK "040904B0"
  BEGIN
   VALUE "FileDescription", "NATI Archiver {version}\0"
   VALUE "FileVersion", "{version}\0"
   VALUE "InternalName", "NATI\0"
   VALUE "OriginalFilename", "NATI.exe\0"
   VALUE "ProductName", "NATI\0"
   VALUE "ProductVersion", "{version}\0"
  END
 END
 BLOCK "VarFileInfo"
 BEGIN
  VALUE "Translation", 0x409, 1200
 END
END
"#
        ),
    )
    .unwrap();
    let msvc = env::var("CARGO_CFG_TARGET_ENV").unwrap() == "msvc";
    let obj = out.join(if msvc { "version.res" } else { "version.o" });
    let status = if msvc {
        Command::new("rc.exe")
            .arg("/nologo")
            .arg("/fo")
            .arg(&obj)
            .arg(&rc)
            .status()
    } else {
        let tool = if cfg!(windows) {
            "windres"
        } else {
            "x86_64-w64-mingw32-windres"
        };
        Command::new(tool)
            .arg("--preprocessor=gcc")
            .args([
                "--preprocessor-arg=-E",
                "--preprocessor-arg=-xc",
                "-O",
                "coff",
                "-i",
            ])
            .arg(&rc)
            .arg("-o")
            .arg(&obj)
            .status()
    }
    .expect("Windows resource compiler required");
    assert!(status.success());
    println!("cargo:rustc-link-arg-bin=nati={}", obj.display());
}
