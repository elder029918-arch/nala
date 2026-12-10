//! Control desde el móvil en la red local (HTTPS, puerto 47470). Apagado por defecto.
//! Cada petición a /api necesita el token; solo clientes de redes privadas; límite de peticiones.
//! Los textos que llegan del móvil no se guardan ni se escriben en logs.
pub mod auth;
pub mod http;
pub mod screen;
pub mod tls;

use std::io::{BufReader, Read, Write};
use std::net::{IpAddr, TcpListener, TcpStream};
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use crate::input::InputEvent;

pub const PORT: u16 = 47470;
/// Cuerpos más grandes reciben 413.
pub const MAX_BODY: usize = 4096;
/// Longitud máxima de "Dile algo a Nala".
pub const MAX_SAY: usize = 500;
/// Eventos de mouse por segundo (el resto de la API tiene su propio límite de 20).
pub const INPUT_PER_SECOND: u32 = 150;
/// Eventos por petición a /api/input.
pub const MAX_EVENTS: usize = 32;
/// Imágenes de la pantalla por segundo como máximo.
pub const SCREEN_PER_SECOND: u32 = 15;
/// Conexiones abiertas a la vez.
pub const MAX_CONNS: usize = 16;

/// Lo que el servidor puede pedirle a Nala (en los tests, un doble).
pub trait Backend: Send + Sync {
    fn state(&self) -> serde_json::Value;
    fn apps(&self) -> Vec<String>;
    fn media(&self, action: &str);
    fn volume(&self, level: u8);
    fn say(&self, text: &str) -> (bool, String);
    /// "Mouse y teclado" activado en Ajustes.
    fn input_enabled(&self) -> bool;
    fn input(&self, ev: &InputEvent) -> bool;
    /// "Ver la pantalla" activado en Ajustes.
    fn screen_enabled(&self) -> bool;
    /// JPEG de la pantalla principal de unos `width` px de ancho.
    fn screen(&self, width: u32) -> Option<Vec<u8>>;
}

/// Todo lo que comparten las conexiones.
pub struct Ctx {
    pub token: Arc<Mutex<String>>,
    pub backend: Arc<dyn Backend>,
    limit: Mutex<auth::RateLimit>,
    input_limit: Mutex<auth::RateLimit>,
    screen_limit: Mutex<auth::RateLimit>,
    conns: AtomicUsize,
}

impl Ctx {
    pub fn new(token: Arc<Mutex<String>>, backend: Arc<dyn Backend>) -> Self {
        Ctx {
            token,
            backend,
            limit: Mutex::new(auth::RateLimit::new(auth::PER_SECOND)),
            input_limit: Mutex::new(auth::RateLimit::new(INPUT_PER_SECOND)),
            screen_limit: Mutex::new(auth::RateLimit::new(SCREEN_PER_SECOND)),
            conns: AtomicUsize::new(0),
        }
    }
}

/// Acepta conexiones hasta que `stop` se active. Con `tls`, todo va cifrado y una petición
/// sin cifrar se redirige a https; sin él (solo en las pruebas) se atiende HTTP normal.
pub fn serve(listener: TcpListener, tls: Option<Arc<rustls::ServerConfig>>, ctx: Arc<Ctx>, stop: Arc<AtomicBool>) {
    let _ = listener.set_nonblocking(true);
    while !stop.load(Ordering::Relaxed) {
        match listener.accept() {
            Ok((stream, peer)) => {
                if !auth::allowed_peer(peer.ip()) || ctx.conns.load(Ordering::Relaxed) >= MAX_CONNS {
                    continue;
                }
                ctx.conns.fetch_add(1, Ordering::Relaxed);
                let (ctx, tls, stop) = (ctx.clone(), tls.clone(), stop.clone());
                std::thread::spawn(move || {
                    connection(stream, tls, &ctx, &stop);
                    ctx.conns.fetch_sub(1, Ordering::Relaxed);
                });
            }
            Err(_) => std::thread::sleep(Duration::from_millis(30)),
        }
    }
}

fn connection(stream: TcpStream, tls: Option<Arc<rustls::ServerConfig>>, ctx: &Ctx, stop: &AtomicBool) {
    let _ = stream.set_nonblocking(false);
    let _ = stream.set_nodelay(true);
    let _ = stream.set_read_timeout(Some(Duration::from_secs(30)));
    let _ = stream.set_write_timeout(Some(Duration::from_secs(10)));
    let Some(cfg) = tls else {
        return requests(BufReader::new(stream), ctx, stop);
    };
    let mut first = [0u8; 1];
    match stream.peek(&mut first) {
        // 0x16: inicio de un saludo TLS.
        Ok(1) if first[0] == 0x16 => {
            let Ok(conn) = rustls::ServerConnection::new(cfg) else { return };
            requests(BufReader::new(rustls::StreamOwned::new(conn, stream)), ctx, stop);
        }
        Ok(1) => redirect(BufReader::new(stream)),
        _ => {}
    }
}

/// http://… → https://… (mismo host, ruta y token).
fn redirect(mut r: BufReader<TcpStream>) {
    let Ok(req) = http::read_request(&mut r, 0) else { return };
    let Some(host) = req.header("Host").filter(|h| !h.is_empty() && !h.contains(['/', '\r', '\n'])) else { return };
    let location = format!("https://{host}{}", req.target);
    let _ = http::write_response(r.get_mut(), 301, &[("Location", &location)], b"", true);
}

const SECURITY_HEADERS: [(&str, &str); 4] = [
    ("Cache-Control", "no-store"),
    ("Referrer-Policy", "no-referrer"),
    ("X-Content-Type-Options", "nosniff"),
    ("X-Frame-Options", "DENY"),
];

fn requests<S: Read + Write>(mut r: BufReader<S>, ctx: &Ctx, stop: &AtomicBool) {
    while !stop.load(Ordering::Relaxed) {
        let (code, kind, body, close) = match http::read_request(&mut r, MAX_BODY) {
            Ok(req) => {
                let (code, kind, body) = handle(&req, ctx);
                (code, kind, body, req.wants_close())
            }
            Err(http::ReadError::Closed) => return,
            Err(http::ReadError::TooLarge) => {
                let (c, k, b) = fail(413, "Demasiado grande");
                (c, k, b, true)
            }
            Err(http::ReadError::Bad) => {
                let (c, k, b) = fail(400, "Petición rota");
                (c, k, b, true)
            }
        };
        let mut headers = vec![("Content-Type", kind)];
        headers.extend(SECURITY_HEADERS);
        if http::write_response(r.get_mut(), code, &headers, &body, close).is_err() || close {
            if code == 413 {
                // Se descarta lo que el cliente aún esté enviando para que pueda leer la respuesta.
                let _ = std::io::copy(&mut r.by_ref().take(2 << 20), &mut std::io::sink());
            }
            return;
        }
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

/// Valor de `name` en la parte `?…` de la ruta.
fn query<'a>(target: &'a str, name: &str) -> Option<&'a str> {
    let (_, q) = target.split_once('?')?;
    q.split('&').find_map(|kv| kv.split_once('=').filter(|(k, _)| *k == name).map(|(_, v)| v))
}

fn now_ms() -> u64 {
    std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_millis() as u64).unwrap_or(0)
}

fn handle(req: &http::Request, ctx: &Ctx) -> (u16, &'static str, Vec<u8>) {
    let limit = match req.path.as_str() {
        "/api/input" => &ctx.input_limit,
        "/api/screen" => &ctx.screen_limit,
        _ => &ctx.limit,
    };
    if !limit.lock().unwrap().allow(now_ms()) {
        return fail(429, "Demasiadas peticiones");
    }
    let (method, path) = (req.method.as_str(), req.path.as_str());
    if method == "GET" && path == "/" {
        return (200, "text/html; charset=utf-8", PAGE.as_bytes().to_vec());
    }
    if !path.starts_with("/api/") {
        return fail(404, "No existe");
    }
    if !auth::authorized(req.header("X-Nala-Token"), &ctx.token.lock().unwrap()) {
        return fail(401, "Token no válido");
    }
    let backend = &*ctx.backend;
    let input: serde_json::Value = serde_json::from_slice(&req.body).unwrap_or(serde_json::Value::Null);
    match (method, path) {
        ("GET", "/api/state") => {
            let mut s = backend.state();
            s["input"] = serde_json::json!(backend.input_enabled());
            json(200, s)
        }
        ("GET", "/api/screen") => {
            if !backend.screen_enabled() {
                return fail(403, "Activa «Ver la pantalla» en Ajustes → Móvil, en el PC");
            }
            let width = query(&req.target, "w").and_then(|w| w.parse().ok()).unwrap_or(screen::DEFAULT_WIDTH);
            match backend.screen(width) {
                Some(jpeg) => (200, "image/jpeg", jpeg),
                None => fail(503, "No pude ver la pantalla"),
            }
        }
        ("GET", "/api/apps") => json(200, serde_json::json!(backend.apps())),
        ("POST", p) if p.starts_with("/api/media/") => {
            let action = match &p["/api/media/".len()..] {
                "toggle" => "playPause",
                "next" => "next",
                "prev" => "previous",
                _ => return fail(404, "No existe"),
            };
            backend.media(action);
            json(200, serde_json::json!({ "ok": true }))
        }
        ("POST", "/api/volume") => match input["level"].as_u64() {
            Some(l) => {
                backend.volume(l.min(100) as u8);
                json(200, serde_json::json!({ "ok": true }))
            }
            None => fail(400, "Falta el nivel"),
        },
        ("POST", "/api/say") => {
            let text = input["text"].as_str().unwrap_or("").trim();
            if text.is_empty() || text.chars().count() > MAX_SAY {
                return fail(400, "Escribe algo de hasta 500 letras");
            }
            let (ok, text) = backend.say(text);
            json(200, serde_json::json!({ "ok": ok, "text": text }))
        }
        ("POST", "/api/input") => {
            if !backend.input_enabled() {
                return fail(403, "Activa «Mouse y teclado» en Ajustes → Móvil, en el PC");
            }
            let list = match input.get("events").and_then(|e| e.as_array()) {
                Some(list) => list.iter().collect::<Vec<_>>(),
                None => vec![&input],
            };
            if list.is_empty() || list.len() > MAX_EVENTS {
                return fail(400, "Demasiados eventos");
            }
            let Some(events) = list.into_iter().map(crate::input::parse_event).collect::<Option<Vec<_>>>() else {
                return fail(400, "Evento no válido");
            };
            let ok = events.iter().all(|e| backend.input(e));
            json(200, serde_json::json!({ "ok": ok }))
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
        let power = *self.0.state::<crate::battery::PowerState>().0.lock().unwrap();
        let screen = self.screen_enabled();
        serde_json::json!({
            "media": media.map(|m| serde_json::json!({
                "title": m.title, "artist": m.artist, "album": m.album, "app": m.app, "playing": m.playing, "art": m.art,
                "durationMs": m.duration_ms, "positionMs": m.position_ms, "sampledAt": m.sampled_at,
            })),
            "battery": power.filter(|p| p.has_battery).map(|p| serde_json::json!({ "percent": p.percent, "charging": p.ac })),
            "volume": crate::hud::current_volume(),
            "screen": screen,
            "now": now_ms(),
        })
    }
    fn apps(&self) -> Vec<String> {
        let names: Vec<String> = crate::assistant::actions::apps_index(false).into_iter().map(|a| a.name).collect();
        phone_apps(&names, 8)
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
    fn input_enabled(&self) -> bool {
        use tauri::Manager;
        self.0.state::<crate::settings::SettingsState>().0.lock().unwrap().remote.input
    }
    fn input(&self, ev: &InputEvent) -> bool {
        crate::input::send(ev)
    }
    fn screen_enabled(&self) -> bool {
        use tauri::Manager;
        self.0.state::<crate::settings::SettingsState>().0.lock().unwrap().remote.screen
    }
    fn screen(&self, width: u32) -> Option<Vec<u8>> {
        watching(&self.0);
        screen::frame(width)
    }
}

static WATCH: Mutex<screen::Watch> = Mutex::new(screen::Watch::new());

/// Avisa en el PC cuando el móvil empieza a mirar la pantalla, y cuando deja de hacerlo.
fn watching(app: &tauri::AppHandle) {
    use tauri::Emitter;
    if !WATCH.lock().unwrap().frame(now_ms()) {
        return;
    }
    let _ = app.emit("nala://remote-screen", true);
    let app = app.clone();
    std::thread::spawn(move || loop {
        std::thread::sleep(Duration::from_secs(1));
        if WATCH.lock().unwrap().idle(now_ms()) {
            let _ = app.emit("nala://remote-screen", false);
            return;
        }
    });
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
            let Some(cfg) = tls::load_or_create(&crate::settings::data_dir()).and_then(|(c, k)| tls::server_config(c, k)) else { return };
            // Windows pedirá permiso del cortafuegos la primera vez. Si se acaba de apagar,
            // el servidor anterior tarda unos milisegundos en soltar el puerto.
            let mut listener = None;
            for _ in 0..10 {
                match TcpListener::bind(("0.0.0.0", PORT)) {
                    Ok(l) => {
                        listener = Some(l);
                        break;
                    }
                    Err(_) => std::thread::sleep(Duration::from_millis(100)),
                }
            }
            let Some(listener) = listener else { return };
            let stop = Arc::new(AtomicBool::new(false));
            let shared = Arc::new(Mutex::new(token));
            let ctx = Arc::new(Ctx::new(shared.clone(), Arc::new(AppBackend(app.clone()))));
            let s = stop.clone();
            std::thread::spawn(move || serve(listener, Some(cfg), ctx, s));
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
/// Sin internet (p. ej. la zona Wi-Fi del móvil sin datos) se prueba con las redes privadas típicas.
fn local_ip() -> Option<IpAddr> {
    ["203.0.113.1:9", "192.168.0.1:9", "192.168.1.1:9", "192.168.43.1:9", "192.168.137.1:9", "10.0.0.1:9", "172.16.0.1:9"]
        .iter()
        .find_map(|probe| {
            let sock = std::net::UdpSocket::bind("0.0.0.0:0").ok()?;
            sock.connect(probe).ok()?;
            let ip = sock.local_addr().ok()?.ip();
            (auth::is_private(ip) && !ip.is_loopback() && !ip.is_unspecified()).then_some(ip)
        })
}

#[derive(serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RemoteInfo {
    pub url: String,
    pub qr_svg: String,
    /// IP de Tailscale de este PC (para usar el móvil fuera de casa), si está conectado.
    pub remote_ip: Option<String>,
}

/// Dirección del QR. `fp` (huella del certificado) y `alt` (IP de Tailscale, para fuera de casa)
/// los usa la app de Android; la página los ignora.
fn pairing_url(ip: IpAddr, token: &str, fp: Option<&str>, alt: Option<IpAddr>) -> String {
    let mut url = format!("https://{ip}:{PORT}/?t={token}");
    if let Some(fp) = fp {
        url.push_str(&format!("&fp={fp}"));
    }
    if let Some(alt) = alt {
        url.push_str(&format!("&alt={alt}"));
    }
    url
}

/// IP de este PC en Tailscale, si está conectado. 100.100.100.100 es la dirección interna de
/// Tailscale: el sistema solo la enruta por su túnel, así que la IP de salida es la nuestra.
fn tailscale_ip() -> Option<IpAddr> {
    let sock = std::net::UdpSocket::bind("0.0.0.0:0").ok()?;
    sock.connect("100.100.100.100:53").ok()?;
    let ip = sock.local_addr().ok()?.ip();
    auth::is_tailscale(ip).then_some(ip)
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
    let remote = tailscale_ip();
    let url = pairing_url(ip, &s.token, tls::fingerprint(&crate::settings::data_dir()).as_deref(), remote);
    let qr = qrcode::QrCode::new(url.as_bytes()).map_err(|e| e.to_string())?;
    let qr_svg = qr
        .render::<qrcode::render::svg::Color>()
        .min_dimensions(180, 180)
        .dark_color(qrcode::render::svg::Color("#000000"))
        .light_color(qrcode::render::svg::Color("#ffffff"))
        .build();
    Ok(RemoteInfo { url, qr_svg, remote_ip: remote.map(|ip| ip.to_string()) })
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
    const POPULAR: [&str; 18] = [
        "youtube music", "claude", "whatsapp", "brave", "google chrome", "microsoft edge", "firefox", "discord", "steam", "telegram",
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

/// Botones «Abrir en el PC» del móvil: las favoritas, menos las que Elder no quiere ahí.
pub fn phone_apps(names: &[String], n: usize) -> Vec<String> {
    const HIDDEN: [&str; 2] = ["discord", "spotify"];
    let shown: Vec<String> = names.iter().filter(|a| !HIDDEN.contains(&a.to_lowercase().as_str())).cloned().collect();
    favorite_apps(&shown, n)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_android_app_gets_an_unlink_link_hidden_from_browsers() {
        assert!(PAGE.contains(r#"href="nala-app://unlink" hidden"#));
        assert!(PAGE.contains("$('unlink').hidden = false"));
    }

    #[test]
    fn pairing_url_carries_token_and_certificate_fingerprint() {
        let ip: IpAddr = "192.168.1.20".parse().unwrap();
        assert_eq!(pairing_url(ip, "tok", Some("ab12"), None), format!("https://192.168.1.20:{PORT}/?t=tok&fp=ab12"));
        assert_eq!(pairing_url(ip, "tok", None, None), format!("https://192.168.1.20:{PORT}/?t=tok"));
        // Con Tailscale, la app también sabe cómo llegar desde fuera de casa.
        let ts: IpAddr = "100.101.102.103".parse().unwrap();
        assert_eq!(
            pairing_url(ip, "tok", Some("ab12"), Some(ts)),
            format!("https://192.168.1.20:{PORT}/?t=tok&fp=ab12&alt=100.101.102.103")
        );
    }

    #[derive(Default)]
    struct Fake {
        input: bool,
        screen: bool,
        widths: Mutex<Vec<u32>>,
        got: Mutex<Vec<InputEvent>>,
    }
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
        fn input_enabled(&self) -> bool {
            self.input
        }
        fn input(&self, ev: &InputEvent) -> bool {
            self.got.lock().unwrap().push(ev.clone());
            true
        }
        fn screen_enabled(&self) -> bool {
            self.screen
        }
        fn screen(&self, width: u32) -> Option<Vec<u8>> {
            self.widths.lock().unwrap().push(width);
            Some(vec![0xFF, 0xD8, 0xFF, 0xD9])
        }
    }

    fn start_with(fake: Arc<Fake>, tls: Option<Arc<rustls::ServerConfig>>) -> (u16, Arc<AtomicBool>) {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let port = listener.local_addr().unwrap().port();
        let stop = Arc::new(AtomicBool::new(false));
        let ctx = Arc::new(Ctx::new(Arc::new(Mutex::new("secreto".into())), fake));
        let s = stop.clone();
        std::thread::spawn(move || serve(listener, tls, ctx, s));
        (port, stop)
    }

    fn start() -> (u16, Arc<AtomicBool>) {
        start_with(Arc::new(Fake::default()), None)
    }

    fn post(path: &str, body: &str) -> String {
        format!(
            "POST {path} HTTP/1.1
Host: x
X-Nala-Token: secreto
Content-Type: application/json
Content-Length: {}
Connection: close

{body}",
            body.len()
        )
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
    fn input_is_refused_until_enabled_in_settings() {
        let (port, stop) = start();
        assert_eq!(status(port, post("/api/input", r#"{"t":"click"}"#).as_bytes()), 403);
        stop.store(true, Ordering::Relaxed);
    }

    #[test]
    fn input_events_reach_the_pc_when_enabled() {
        let fake = Arc::new(Fake { input: true, ..Default::default() });
        let (port, stop) = start_with(fake.clone(), None);
        let batch = r#"{"events":[{"t":"move","dx":5,"dy":-3},{"t":"click","b":"right"}]}"#;
        assert_eq!(status(port, post("/api/input", batch).as_bytes()), 200);
        assert_eq!(status(port, post("/api/input", r#"{"t":"key","k":"rm -rf"}"#).as_bytes()), 400);
        let got = fake.got.lock().unwrap().clone();
        assert_eq!(got, vec![InputEvent::Move { dx: 5, dy: -3 }, InputEvent::Click { button: crate::input::Button::Right, double: false }]);
        stop.store(true, Ordering::Relaxed);
    }

    fn get(path: &str) -> String {
        format!("GET {path} HTTP/1.1\r\nHost: x\r\nX-Nala-Token: secreto\r\nConnection: close\r\n\r\n")
    }

    #[test]
    fn screen_is_refused_until_enabled_in_settings() {
        let (port, stop) = start();
        assert_eq!(status(port, get("/api/screen?w=800").as_bytes()), 403);
        stop.store(true, Ordering::Relaxed);
    }

    #[test]
    fn screen_sends_a_jpeg_of_the_asked_width() {
        let fake = Arc::new(Fake { screen: true, ..Default::default() });
        let (port, stop) = start_with(fake.clone(), None);
        let mut c = TcpStream::connect(("127.0.0.1", port)).unwrap();
        c.set_read_timeout(Some(std::time::Duration::from_secs(5))).unwrap();
        c.write_all(get("/api/screen?w=800").as_bytes()).unwrap();
        let mut out = Vec::new();
        let _ = c.read_to_end(&mut out);
        let text = String::from_utf8_lossy(&out);
        assert!(text.starts_with("HTTP/1.1 200"), "{text}");
        assert!(text.contains("Content-Type: image/jpeg"));
        assert!(out.ends_with(&[0xFF, 0xD8, 0xFF, 0xD9]));
        assert_eq!(status(port, get("/api/screen").as_bytes()), 200, "sin ancho usa uno por defecto");
        assert_eq!(*fake.widths.lock().unwrap(), vec![800, screen::DEFAULT_WIDTH]);
        stop.store(true, Ordering::Relaxed);
    }

    #[test]
    fn plain_http_is_redirected_to_https() {
        let (port, stop) = start_with(Arc::new(Fake::default()), Some(tls::test_config()));
        let mut c = TcpStream::connect(("127.0.0.1", port)).unwrap();
        c.set_read_timeout(Some(std::time::Duration::from_secs(5))).unwrap();
        c.write_all(b"GET /?t=abc HTTP/1.1
Host: 192.168.1.8:47470

").unwrap();
        let mut out = String::new();
        let _ = c.read_to_string(&mut out);
        assert!(out.starts_with("HTTP/1.1 301"), "{out}");
        assert!(out.contains("Location: https://192.168.1.8:47470/?t=abc"));
        stop.store(true, Ordering::Relaxed);
    }

    /// Cliente de prueba que acepta el certificado propio (como el móvil tras el aviso).
    #[derive(Debug)]
    struct AcceptAny(Arc<rustls::crypto::CryptoProvider>);
    impl rustls::client::danger::ServerCertVerifier for AcceptAny {
        fn verify_server_cert(
            &self,
            _: &rustls::pki_types::CertificateDer<'_>,
            _: &[rustls::pki_types::CertificateDer<'_>],
            _: &rustls::pki_types::ServerName<'_>,
            _: &[u8],
            _: rustls::pki_types::UnixTime,
        ) -> Result<rustls::client::danger::ServerCertVerified, rustls::Error> {
            Ok(rustls::client::danger::ServerCertVerified::assertion())
        }
        fn verify_tls12_signature(
            &self,
            m: &[u8],
            c: &rustls::pki_types::CertificateDer<'_>,
            d: &rustls::DigitallySignedStruct,
        ) -> Result<rustls::client::danger::HandshakeSignatureValid, rustls::Error> {
            rustls::crypto::verify_tls12_signature(m, c, d, &self.0.signature_verification_algorithms)
        }
        fn verify_tls13_signature(
            &self,
            m: &[u8],
            c: &rustls::pki_types::CertificateDer<'_>,
            d: &rustls::DigitallySignedStruct,
        ) -> Result<rustls::client::danger::HandshakeSignatureValid, rustls::Error> {
            rustls::crypto::verify_tls13_signature(m, c, d, &self.0.signature_verification_algorithms)
        }
        fn supported_verify_schemes(&self) -> Vec<rustls::SignatureScheme> {
            self.0.signature_verification_algorithms.supported_schemes()
        }
    }

    #[test]
    fn api_works_over_tls() {
        let (port, stop) = start_with(Arc::new(Fake::default()), Some(tls::test_config()));
        let provider = Arc::new(rustls::crypto::aws_lc_rs::default_provider());
        let cfg = rustls::ClientConfig::builder_with_provider(provider.clone())
            .with_safe_default_protocol_versions()
            .unwrap()
            .dangerous()
            .with_custom_certificate_verifier(Arc::new(AcceptAny(provider)))
            .with_no_client_auth();
        let conn = rustls::ClientConnection::new(Arc::new(cfg), "nala.local".try_into().unwrap()).unwrap();
        let tcp = TcpStream::connect(("127.0.0.1", port)).unwrap();
        tcp.set_read_timeout(Some(std::time::Duration::from_secs(5))).unwrap();
        let mut tls = rustls::StreamOwned::new(conn, tcp);
        tls.write_all(b"GET /api/state HTTP/1.1
Host: x
X-Nala-Token: secreto
Connection: close

").unwrap();
        let mut out = Vec::new();
        let _ = tls.read_to_end(&mut out);
        let out = String::from_utf8_lossy(&out);
        assert!(out.starts_with("HTTP/1.1 200"), "{out}");
        assert!(out.contains(r#""input":false"#));
        stop.store(true, Ordering::Relaxed);
    }

    #[test]
    fn favorites_prefer_popular_apps_then_alphabetical() {
        let names: Vec<String> = ["Zeta", "Spotify", "Alfa", "Google Chrome", "YouTube Music", "Beta"].iter().map(|s| s.to_string()).collect();
        assert_eq!(favorite_apps(&names, 3), vec!["YouTube Music", "Google Chrome", "Alfa"]);
    }

    #[test]
    fn phone_buttons_lead_with_youtube_music_and_claude_without_discord_or_spotify() {
        let names: Vec<String> = ["Discord", "Spotify", "WhatsApp", "Claude", "YouTube Music", "Brave", "Alfa"].iter().map(|s| s.to_string()).collect();
        assert_eq!(phone_apps(&names, 5), vec!["YouTube Music", "Claude", "WhatsApp", "Brave", "Alfa"]);
    }
}
