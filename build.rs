//! Build script to embed Windows application icon and version metadata into fovea.exe.

fn main() {
    println!("cargo:rerun-if-changed=assets/fovea.ico");
    println!("cargo:rerun-if-changed=assets/fovea.rc");

    #[cfg(target_os = "windows")]
    {
        if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("windows") {
            let out_dir = match std::env::var("OUT_DIR") {
                Ok(d) => d,
                Err(_) => return,
            };
            let res_obj = format!("{}/fovea_res.o", out_dir);
            let status = std::process::Command::new("windres")
                .args(["assets/fovea.rc", "-O", "coff", "-o", &res_obj])
                .status();

            if let Ok(s) = status
                && s.success()
            {
                println!("cargo:rustc-link-arg-bins={}", res_obj);
            } else {
                println!(
                    "cargo:warning=windres not available; building without embedded Windows resource icon"
                );
            }
        }
    }
}
