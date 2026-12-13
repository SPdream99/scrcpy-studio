use std::path::PathBuf;
use std::process::Command;

fn find_windres() -> Option<PathBuf> {
    if let Ok(p) = std::env::var("WINDRES") {
        let p = PathBuf::from(p);
        if p.exists() {
            return Some(p);
        }
    }
    for cand in [
        r"C:\msys64\ucrt64\bin\windres.exe",
        r"C:\msys64\mingw64\bin\windres.exe",
        r"C:\msys64\clang64\bin\windres.exe",
    ] {
        let p = PathBuf::from(cand);
        if p.exists() {
            return Some(p);
        }
    }
    None
}

fn main() {
    println!("cargo:rerun-if-changed=res/app.rc");
    println!("cargo:rerun-if-changed=res/app.manifest");
    println!("cargo:rerun-if-changed=res/icon.ico");

    let out_dir = PathBuf::from(std::env::var("OUT_DIR").expect("OUT_DIR"));
    let obj = out_dir.join("app_res.o");
    let rc = PathBuf::from("res/app.rc");

    if rc.exists() {
        let need = match (find_windres(), obj.metadata()) {
            (Some(_w), Ok(meta)) => {
                let newest_src = [rc.clone(), PathBuf::from("res/icon.ico"), PathBuf::from("res/app.manifest")]
                    .iter()
                    .filter_map(|p| p.metadata().ok().and_then(|m| m.modified().ok()))
                    .max();
                match (newest_src, meta.modified().ok()) {
                    (Some(s), Some(o)) => s > o,
                    _ => true,
                }
            }
            (Some(_), Err(_)) => true,
            (None, _) => false,
        };
        if need {
            match find_windres() {
                Some(windres) => {
                    let status = Command::new(&windres)
                        .arg("-I").arg("res")
                        .arg("-O").arg("coff")
                        .arg("-F").arg("pe-x86-64")
                        .arg(&rc)
                        .arg("-o").arg(&obj)
                        .status();
                    match status {
                        Ok(s) if s.success() => {}
                        other => println!("cargo:warning=windres failed: {:?}", other),
                    }
                }
                None => println!("cargo:warning=windres not found; exe will have no icon/manifest"),
            }
        }
        if obj.exists() {
            println!("cargo:rustc-link-arg={}", obj.display());
        }
    }
}
