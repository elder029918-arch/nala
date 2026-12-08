fn main() {
    // La clave pública del updater entra al compilar (ver scripts/release.ps1).
    println!("cargo:rerun-if-env-changed=NALA_UPDATER_PUBKEY");
    tauri_build::build()
}
