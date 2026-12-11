fn main() {
    println!("cargo:rerun-if-changed=build.rs");
    println!("cargo:rerun-if-changed=ui/appwindow.slint");
    println!("cargo:rerun-if-changed=app.rc");
    println!("cargo:rerun-if-changed=icons/icon.ico");
    println!("cargo:rerun-if-changed=icons/icon.png");

    slint_build::compile("ui/appwindow.slint").unwrap();

    #[cfg(windows)]
    {
        // Automatically compile app.rc into app.res and libmanifest.a if windres is available
        if std::path::Path::new("app.rc").exists() && std::path::Path::new("icons/icon.ico").exists() {
            let res = std::process::Command::new("windres")
                .args(["-i", "app.rc", "-O", "coff", "-o", "app.res"])
                .status();
            if let Ok(st) = res {
                if st.success() {
                    let _ = std::process::Command::new("llvm-ar")
                        .args(["rcs", "lib/libmanifest.a", "app.res"])
                        .status();
                }
            }
        }
    }

    println!("cargo:rustc-link-search=native=c:/Users/Dipo/projects/software/lib");
    println!("cargo:rustc-link-lib=static=manifest");
    println!("cargo:rustc-link-arg=c:/Users/Dipo/projects/software/app.res");

    #[cfg(windows)]
    {
        if let Ok(out_dir) = std::env::var("OUT_DIR") {
            let out_path = std::path::PathBuf::from(out_dir);
            if let Some(target_dir) = out_path.ancestors().nth(3) {
                // Ensure libunwind.dll is copied alongside output binaries if using gnullvm
                if let Ok(rustc) = std::env::var("RUSTC") {
                    let rustc_path = std::path::PathBuf::from(rustc);
                    if let Some(bin_dir) = rustc_path.parent() {
                        let dll = bin_dir.join("libunwind.dll");
                        if dll.exists() {
                            let _ = std::fs::copy(&dll, target_dir.join("libunwind.dll"));
                        }
                    }
                }

                // Write arvane.exe.manifest into target_dir
                let manifest_content = r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<assembly xmlns="urn:schemas-microsoft-com:asm.v1" manifestVersion="1.0">
  <dependency>
    <dependentAssembly>
      <assemblyIdentity
        type="win32"
        name="Microsoft.Windows.Common-Controls"
        version="6.0.0.0"
        processorArchitecture="*"
        publicKeyToken="6595b64144ccf1df"
        language="*"
      />
    </dependentAssembly>
  </dependency>
</assembly>
"#;
                let _ = std::fs::write(target_dir.join("keyforge.exe.manifest"), manifest_content);
                let _ = std::fs::write(target_dir.join("arvane.exe.manifest"), manifest_content);
            }
        }
    }
}
