//! Control desde el móvil en la red local (puerto 47470). Apagado por defecto.
//! Cada petición a /api necesita el token; solo clientes de redes privadas; 20 peticiones/s.
//! Los textos que llegan del móvil no se guardan ni se escriben en logs.
pub mod auth;

use std::io::Read;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;

pub const PORT: u16 = 47470;
/// Cuerpos más grandes reciben 413.
pub const MAX_BODY: usize = 4096;
/// Longitud máxima de "Dile algo a Nala".
pub const MAX_SAY: usize = 500;

/// Lo que el servidor puede pedirle a Nala (en los tests, un doble).
pub trait Backend: Send + Sync {
    fn state(&self) -> serde_json::Value;
    fn apps(&self) -> Vec<String>;
    fn media(&self, action: &str);
    fn volume(&self, level: u8);
    fn say(&self, text: &str) -> (bool, String);
}

/// Atiende peticiones hasta que `stop` se active.
pub fn serve(server: tiny_http::Server, token: Arc<Mutex<String>>, backend: Arc<dyn Backend>, stop: Arc<AtomicBool>) {
    let mut limit = auth::RateLimit::new();
    while !stop.load(Ordering::Relaxed) {
        let Ok(Some(mut req)) = server.recv_timeout(Duration::from_millis(300)) else { continue };
        let (code, kind, body) = handle(&mut req, &token, &*backend, &mut limit);
        let mut resp = tiny_http::Response::from_data(body).with_status_code(code);
        for (k, v) in [
            ("Content-Type", kind),
            ("Cache-Control", "no-store"),
            ("Referrer-Policy", "no-referrer"),
            ("X-Content-Type-Options", "nosniff"),
            ("X-Frame-Options", "DENY"),
        ] {
            if let Ok(h) = tiny_http::Header::from_bytes(k, v) {
                resp.add_header(h);
            }
        }
        let _ = req.respond(resp);
    }
}

const JSON: &str = "application/json; charset=utf-8";
const PAGE: &str = include_str!("page.html");

fn json(code: u16, v: serde_json::Value) -> (u16, &'static str, Vec<u8>) {
    (code, JSON, v.to_string().into_bytes())
}

fn fail(code: u16, msg: &str) -> (u16, &'static str, Vec<u8>) {
    json(code, serde_json::json!({ "ok": false, "text": msg }))
}

fn now_ms() -> u64 {
    std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_millis() as u64).unwrap_or(0)
}

fn handle(
    req: &mut tiny_http::Request,
    token: &Mutex<String>,
    backend: &dyn Backend,
    limit: &mut auth::RateLimit,
) -> (u16, &'static str, Vec<u8>) {
    use tiny_http::Method;
    if !req.remote_addr().is_some_and(|a| auth::is_private(a.ip())) {
        return fail(403, "Solo desde tu red local");
    }
    if !limit.allow(now_ms()) {
        return fail(429, "Demasiadas peticiones");
    }
    let path = req.url().split('?').next().unwrap_or("").to_string();
    let method = req.method().clone();
    if method == Method::Get && path == "/" {
        return (200, "text/html; charset=utf-8", PAGE.as_bytes().to_vec());
    }
    if !path.starts_with("/api/") {
        return fail(404, "No existe");
    }
    let given = req.headers().iter().find(|h| h.field.equiv("X-Nala-Token")).map(|h| h.value.as_str().to_string());
    if !auth::authorized(given.as_deref(), &token.lock().unwrap()) {
        return fail(401, "Token no válido");
    }
    if req.body_length().is_some_and(|n| n > MAX_BODY) {
        return fail(413, "Demasiado grande");
    }
    let mut body = Vec::new();
    if req.as_reader().take(MAX_BODY as u64 + 1).read_to_end(&mut body).is_err() {
        return fail(400, "Petición rota");
    }
    if body.len() > MAX_BODY {
        return fail(413, "Demasiado grande");
    }
    let input: serde_json::Value = serde_json::from_slice(&body).unwrap_or(serde_json::Value::Null);
    match (method, path.as_str()) {
        (Method::Get, "/api/state") => json(200, backend.state()),
        (Method::Get, "/api/apps") => json(200, serde_json::json!(backend.apps())),
        (Method::Post, p) if p.starts_with("/api/media/") => {
            let action = match &p["/api/media/".len()..] {
                "toggle" => "playPause",
                "next" => "next",
                "prev" => "previous",
                _ => return fail(404, "No existe"),
            };
            backend.media(action);
            json(200, serde_json::json!({ "ok": true }))
        }
        (Method::Post, "/api/volume") => match input["level"].as_u64() {
            Some(l) => {
                backend.volume(l.min(100) as u8);
                json(200, serde_json::json!({ "ok": true }))
            }
            None => fail(400, "Falta el nivel"),
        },
        (Method::Post, "/api/say") => {
            let text = input["text"].as_str().unwrap_or("").trim();
            if text.is_empty() || text.chars().count() > MAX_SAY {
                return fail(400, "Escribe algo de hasta 500 letras");
            }
            let (ok, text) = backend.say(text);
            json(200, serde_json::json!({ "ok": ok, "text": text }))
        }
        _ => fail(404, "No existe"),
    }
}

/// El servidor que corre ahora: su señal de parada y el token compartido.
static RUNNING: Mutex<Option<(Arc<AtomicBool>, Arc<Mutex<String>>)>> = Mutex::new(None);

struct AppBackend(tauri::AppHandle);

impl Backend for AppBackend {
    fn state(&self) -> serde_json::Value {
        use tauri::Manager;
        let media = self.0.state::<crate::media::MediaHolder>().0.lock().unwrap().clone();
        serde_json::json!({
            "media": media.map(|m| serde_json::json!({
                "title": m.title, "artist": m.artist, "app": m.app, "playing": m.playing, "art": m.art,
            })),
        })
    }
    fn apps(&self) -> Vec<String> {
        let names: Vec<String> = crate::assistant::actions::apps_index(false).into_iter().map(|a| a.name).collect();
        favorite_apps(&names, 8)
    }
    fn media(&self, action: &str) {
        crate::media::media_control(action.to_string());
    }
    fn volume(&self, level: u8) {
        crate::hud::set_volume(&crate::assistant::intent::VolumeAction::Set(level));
    }
    fn say(&self, text: &str) -> (bool, String) {
        let out = crate::voice::act(&self.0, text.to_string());
        (out.ok, out.text)
    }
}

/// Arranca o para el servidor según el ajuste; crea el token la primera vez.
pub fn apply(app: &tauri::AppHandle) {
    use tauri::Manager;
    let state = app.state::<crate::settings::SettingsState>();
    let (enabled, token) = {
        let mut s = state.0.lock().unwrap();
        if s.remote.enabled && s.remote.token.is_empty() {
            s.remote.token = auth::new_token();
            let _ = crate::settings::save_to(&crate::settings::data_dir(), &s);
        }
        (s.remote.enabled, s.remote.token.clone())
    };
    let mut running = RUNNING.lock().unwrap();
    match (enabled, running.as_ref()) {
        (true, Some((_, shared))) => *shared.lock().unwrap() = token,
        (true, None) => {
            // Windows pedirá permiso del cortafuegos la primera vez.
            let Ok(server) = tiny_http::Server::http(("0.0.0.0", PORT)) else { return };
            let stop = Arc::new(AtomicBool::new(false));
            let shared = Arc::new(Mutex::new(token));
            let backend: Arc<dyn Backend> = Arc::new(AppBackend(app.clone()));
            let (s, t) = (stop.clone(), shared.clone());
            std::thread::spawn(move || serve(server, t, backend, s));
            *running = Some((stop, shared));
        }
        (false, Some(_)) => {
            if let Some((stop, _)) = running.take() {
                stop.store(true, Ordering::Relaxed);
            }
        }
        (false, None) => {}
    }
}

/// IP local de la interfaz con salida (puerta de enlace). Un socket UDP "conectado" no envía nada.
fn local_ip() -> Option<std::net::IpAddr> {
    let sock = std::net::UdpSocket::bind("0.0.0.0:0").ok()?;
    sock.connect("203.0.113.1:9").ok()?;
    let ip = sock.local_addr().ok()?.ip();
    auth::is_private(ip).then_some(ip)
}

#[derive(serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RemoteInfo {
    pub url: String,
    pub qr_svg: String,
}

fn info(app: &tauri::AppHandle) -> Result<RemoteInfo, String> {
    use tauri::Manager;
    let s = app.state::<crate::settings::SettingsState>().0.lock().unwrap().remote.clone();
    if !s.enabled || s.token.is_empty() {
        return Err("El control desde el móvil está apagado".into());
    }
    if RUNNING.lock().unwrap().is_none() {
        return Err(format!("No pude abrir el puerto {PORT}; ¿otro programa lo usa?"));
    }
    let ip = local_ip().ok_or("No encuentro tu red local (¿Wi-Fi conectado?)")?;
    let url = format!("http://{ip}:{PORT}/?t={}", s.token);
    let qr = qrcode::QrCode::new(url.as_bytes()).map_err(|e| e.to_string())?;
    let qr_svg = qr
        .render::<qrcode::render::svg::Color>()
        .min_dimensions(180, 180)
        .dark_color(qrcode::render::svg::Color("#000000"))
        .light_color(qrcode::render::svg::Color("#ffffff"))
        .build();
    Ok(RemoteInfo { url, qr_svg })
}

#[tauri::command]
pub fn remote_info(app: tauri::AppHandle) -> Result<RemoteInfo, String> {
    info(&app)
}

/// Token nuevo: el anterior deja de valer al instante.
#[tauri::command]
pub fn remote_new_token(app: tauri::AppHandle) -> Result<RemoteInfo, String> {
    use tauri::{Emitter, Manager};
    {
        let state = app.state::<crate::settings::SettingsState>();
        let mut s = state.0.lock().unwrap();
        s.remote.token = auth::new_token();
        crate::settings::save_to(&crate::settings::data_dir(), &s).map_err(|e| e.to_string())?;
        let _ = app.emit("nala://settings", &*s);
    }
    apply(&app);
    info(&app)
}

/// Apps para los botones del móvil: primero las conocidas, luego por orden alfabético.
pub fn favorite_apps(names: &[String], n: usize) -> Vec<String> {
    const POPULAR: [&str; 16] = [
        "spotify", "google chrome", "microsoft edge", "firefox", "whatsapp", "discord", "steam", "telegram",
        "visual studio code", "word", "excel", "powerpoint", "outlook", "teams", "netflix", "obs studio",
    ];
    let rank = |name: &str| {
        let l = name.to_lowercase();
        POPULAR.iter().position(|p| l == *p).unwrap_or(POPULAR.len())
    };
    let mut sorted: Vec<&String> = names.iter().collect();
    sorted.sort_by(|a, b| rank(a).cmp(&rank(b)).then_with(|| a.to_lowercase().cmp(&b.to_lowercase())));
    sorted.dedup_by(|a, b| a.eq_ignore_ascii_case(b));
    sorted.into_iter().take(n).cloned().collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Write;
    use std::net::TcpStream;

    struct Fake;
    impl Backend for Fake {
        fn state(&self) -> serde_json::Value {
            serde_json::json!({ "media": null })
        }
        fn apps(&self) -> Vec<String> {
            vec!["Spotify".into()]
        }
        fn media(&self, _: &str) {}
        fn volume(&self, _: u8) {}
        fn say(&self, text: &str) -> (bool, String) {
            (true, format!("ok: {text}"))
        }
    }

    fn start() -> (u16, Arc<AtomicBool>) {
        let server = tiny_http::Server::http("127.0.0.1:0").unwrap();
        let port = server.server_addr().to_ip().unwrap().port();
        let stop = Arc::new(AtomicBool::new(false));
        let s = stop.clone();
        std::thread::spawn(move || serve(server, Arc::new(Mutex::new("secreto".into())), Arc::new(Fake), s));
        (port, stop)
    }

    /// Petición HTTP cruda; devuelve el código de estado.
    fn status(port: u16, raw: &[u8]) -> u16 {
        let mut c = TcpStream::connect(("127.0.0.1", port)).unwrap();
        c.set_read_timeout(Some(std::time::Duration::from_secs(5))).unwrap();
        let _ = c.write_all(raw);
        let mut buf = [0u8; 64];
        let n = c.read(&mut buf).unwrap_or(0);
        let head = String::from_utf8_lossy(&buf[..n]);
        head.split_whitespace().nth(1).and_then(|s| s.parse().ok()).unwrap_or(0)
    }

    #[test]
    fn api_without_token_is_401() {
        let (port, stop) = start();
        assert_eq!(status(port, b"GET /api/state HTTP/1.1\r\nHost: x\r\nConnection: close\r\n\r\n"), 401);
        stop.store(true, Ordering::Relaxed);
    }

    #[test]
    fn api_with_token_is_200() {
        let (port, stop) = start();
        let req = b"GET /api/state HTTP/1.1\r\nHost: x\r\nX-Nala-Token: secreto\r\nConnection: close\r\n\r\n";
        assert_eq!(status(port, req), 200);
        stop.store(true, Ordering::Relaxed);
    }

    #[test]
    fn page_needs_no_token() {
        let (port, stop) = start();
        assert_eq!(status(port, b"GET / HTTP/1.1\r\nHost: x\r\nConnection: close\r\n\r\n"), 200);
        stop.store(true, Ordering::Relaxed);
    }

    #[test]
    fn one_megabyte_body_is_413() {
        let (port, stop) = start();
        let head = format!(
            "POST /api/say HTTP/1.1\r\nHost: x\r\nX-Nala-Token: secreto\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
            1 << 20
        );
        let mut raw = head.into_bytes();
        raw.extend(std::iter::repeat_n(b'a', 1 << 20));
        assert_eq!(status(port, &raw), 413);
        stop.store(true, Ordering::Relaxed);
    }

    #[test]
    fn say_longer_than_500_is_rejected() {
        let (port, stop) = start();
        let body = format!("{{\"text\":\"{}\"}}", "a".repeat(501));
        let raw = format!(
            "POST /api/say HTTP/1.1\r\nHost: x\r\nX-Nala-Token: secreto\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
            body.len()
        );
        assert_eq!(status(port, raw.as_bytes()), 400);
        stop.store(true, Ordering::Relaxed);
    }

    #[test]
    fn favorites_prefer_popular_apps_then_alphabetical() {
        let names: Vec<String> = ["Zeta", "Spotify", "Alfa", "Google Chrome", "Beta"].iter().map(|s| s.to_string()).collect();
        assert_eq!(favorite_apps(&names, 3), vec!["Spotify", "Google Chrome", "Alfa"]);
    }
}
