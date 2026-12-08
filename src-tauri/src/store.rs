//! Almacén JSON genérico para los datos de cada función (%APPDATA%\Nala\data\<nombre>.json).

use serde_json::Value;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};

/// Nombres permitidos (evita escribir fuera de la carpeta de datos).
pub const NAMES: [&str; 4] = ["todos", "water", "pomodoro", "calendar"];

fn file(dir: &Path, name: &str) -> io::Result<PathBuf> {
    if NAMES.contains(&name) {
        Ok(dir.join(format!("{name}.json")))
    } else {
        Err(io::Error::new(io::ErrorKind::InvalidInput, format!("nombre de datos no válido: {name}")))
    }
}

/// Lee los datos; `null` si no existen. Un archivo corrupto pasa a `.bak` y se devuelve `null`.
pub fn load(dir: &Path, name: &str) -> io::Result<Value> {
    let path = file(dir, name)?;
    let Ok(text) = fs::read_to_string(&path) else { return Ok(Value::Null) };
    let text = text.strip_prefix('\u{feff}').unwrap_or(&text);
    match serde_json::from_str(text) {
        Ok(v) => Ok(v),
        Err(_) => {
            let bak = dir.join(format!("{name}.json.bak"));
            let _ = fs::remove_file(&bak);
            let _ = fs::rename(&path, &bak);
            Ok(Value::Null)
        }
    }
}

/// Guarda de forma atómica (temporal + renombrar).
pub fn save(dir: &Path, name: &str, value: &Value) -> io::Result<()> {
    let path = file(dir, name)?;
    fs::create_dir_all(dir)?;
    let tmp = dir.join(format!("{name}.json.tmp"));
    fs::write(&tmp, serde_json::to_vec(value).map_err(io::Error::other)?)?;
    fs::rename(&tmp, path)
}

fn data_dir() -> PathBuf {
    crate::settings::data_dir().join("data")
}

#[tauri::command]
pub fn load_data(name: String) -> Result<Value, String> {
    load(&data_dir(), &name).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn save_data(name: String, value: Value) -> Result<(), String> {
    save(&data_dir(), &name, &value).map_err(|e| e.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::tempdir;

    #[test]
    fn missing_is_null() {
        let d = tempdir().unwrap();
        assert_eq!(load(d.path(), "todos").unwrap(), Value::Null);
    }

    #[test]
    fn roundtrip() {
        let d = tempdir().unwrap();
        let v = serde_json::json!({"a": [1, 2]});
        save(d.path(), "water", &v).unwrap();
        assert_eq!(load(d.path(), "water").unwrap(), v);
    }

    #[test]
    fn corrupt_data_backed_up() {
        let d = tempdir().unwrap();
        fs::write(d.path().join("todos.json"), "{roto").unwrap();
        assert_eq!(load(d.path(), "todos").unwrap(), Value::Null);
        assert!(d.path().join("todos.json.bak").exists());
        // BOM no es corrupción.
        fs::write(d.path().join("water.json"), "\u{feff}[1]").unwrap();
        assert_eq!(load(d.path(), "water").unwrap(), serde_json::json!([1]));
    }

    #[test]
    fn unknown_name_rejected() {
        let d = tempdir().unwrap();
        assert!(load(d.path(), "../settings").is_err());
        assert!(save(d.path(), "otro", &Value::Null).is_err());
    }
}
