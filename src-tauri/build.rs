fn main() {
    // La clave pública del updater entra al compilar (ver scripts/release.ps1).
    println!("cargo:rerun-if-env-changed=NALA_UPDATER_PUBKEY");
    println!("cargo:rerun-if-changed=packaging/nala.manifest");
    // Manifiesto con <msix>: une nala.exe al paquete de identidad (notificaciones), si está registrado.
    let windows = tauri_build::WindowsAttributes::new().app_manifest(include_str!("packaging/nala.manifest"));
    tauri_build::try_build(tauri_build::Attributes::new().windows_attributes(windows)).expect("falló tauri-build");
}
