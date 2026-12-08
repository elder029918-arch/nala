//! Almacén JSON genérico para los datos de cada función (%APPDATA%\Nala\data\<nombre>.json).

use serde_json::Value;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};

/// Nombres permitidos (evita escribir fuera de la carpeta de datos).
pub const NAMES: [&str; 5] = ["todos", "water", "pomodoro", "calendar", "shelf"];

fn file(dir: &Path, name: &str) -> io::Result<PathBuf> {
    if NAMES.contains(&name) {
        Ok(dir.join(format!("{name}.json")))
    } else {
        Err(io::Error::new(io::ErrorKind::InvalidInput, format!("nombre de datos no válido: {name}")))
    }
}

fn move_to_bak(dir: &Path, path: &Path, name: &str) {
    let bak = dir.join(format!("{name}.json.bak"));
    let _ = fs::remove_file(&bak);
    let _ = fs::rename(path, &bak);
}

/// Lee los datos; `null` si no existen. Un archivo corrupto (JSON roto o texto ilegible) pasa a
/// `.bak` y se devuelve `null`. Si no se puede leer por otra causa (bloqueado), devuelve el error
/// para que nadie lo sobrescriba.
pub fn load(dir: &Path, name: &str) -> io::Result<Value> {
    let path = file(dir, name)?;
    let text = match fs::read_to_string(&path) {
        Ok(t) => t,
        Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(Value::Null),
        Err(e) if e.kind() == io::ErrorKind::InvalidData => {
            move_to_bak(dir, &path, name);
            return Ok(Value::Null);
        }
        Err(e) => return Err(e),
    };
    let text = text.strip_prefix('\u{feff}').unwrap_or(&text);
    match serde_json::from_str(text) {
        Ok(v) => Ok(v),
        Err(_) => {
            move_to_bak(dir, &path, name);
            Ok(Value::Null)
        }
    }
}

/// Copia el archivo actual a `.bak` (datos de otra versión que no se pudieron migrar del todo).
pub fn backup(dir: &Path, name: &str) -> io::Result<()> {
    let path = file(dir, name)?;
    fs::copy(&path, dir.join(format!("{name}.json.bak"))).map(|_| ())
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
pub fn backup_data(name: String) -> Result<(), String> {
    backup(&data_dir(), &name).map_err(|e| e.to_string())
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
    fn unreadable_text_backed_up() {
        let d = tempdir().unwrap();
        fs::write(d.path().join("todos.json"), [0xff, 0xfe, 0x00, 0x5b]).unwrap();
        assert_eq!(load(d.path(), "todos").unwrap(), Value::Null);
        assert!(d.path().join("todos.json.bak").exists());
    }

    #[test]
    fn backup_copies_current_file() {
        let d = tempdir().unwrap();
        fs::write(d.path().join("water.json"), r#"{"v":2}"#).unwrap();
        backup(d.path(), "water").unwrap();
        assert_eq!(fs::read_to_string(d.path().join("water.json.bak")).unwrap(), r#"{"v":2}"#);
        assert!(d.path().join("water.json").exists());
        assert!(backup(d.path(), "../x").is_err());
    }

    #[test]
    fn unknown_name_rejected() {
        let d = tempdir().unwrap();
        assert!(load(d.path(), "../settings").is_err());
        assert!(save(d.path(), "otro", &Value::Null).is_err());
    }
}
