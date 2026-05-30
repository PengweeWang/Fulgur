use std::path::PathBuf;
use std::env;

fn main() {
    embed_resource::compile("icon.rc", embed_resource::NONE);

    // Copy dav1d.dll from vcpkg to the cargo output directory so that
    // the AVIF decoder can find it at runtime.
    let vcpkg_root = env::var("VCPKG_ROOT").unwrap_or_else(|_| {
        // Fallback to the known location from README
        "E:\\software\\vcpkg".into()
    });
    let dll_source = PathBuf::from(&vcpkg_root)
        .join("installed")
        .join("x64-windows")
        .join("bin")
        .join("dav1d.dll");

    if dll_source.exists() {
        // Copy to the output directory (where the exe is built).
        let out_dir = env::var("CARGO_MANIFEST_DIR").unwrap();
        let profile = env::var("PROFILE").unwrap_or_else(|_| "debug".into());
        let target_dir = PathBuf::from(&out_dir).join("target").join(&profile);
        let dll_dest = target_dir.join("dav1d.dll");

        match std::fs::copy(&dll_source, &dll_dest) {
            Ok(_) => println!("cargo:warning=dav1d.dll copied to {}", dll_dest.display()),
            Err(e) => println!("cargo:warning=Failed to copy dav1d.dll: {}", e),
        }
    } else {
        println!("cargo:warning=dav1d.dll not found at {}", dll_source.display());
        println!("cargo:warning=AVIF decoding may not work. Install dav1d via vcpkg.");
    }
}
