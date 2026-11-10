fn main() {
    println!("cargo:rerun-if-env-changed=MCPANEL_BETA");
    tauri_build::build()
}
