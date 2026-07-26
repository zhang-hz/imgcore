fn main() {
    println!("cargo:rerun-if-env-changed=TAURI_CONFIG");
    #[cfg(feature = "tauri-backend")]
    tauri_build::build()
}
