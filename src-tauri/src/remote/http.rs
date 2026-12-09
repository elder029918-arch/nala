//! HTTP/1.1 mínimo para el control del móvil: una petición con `Content-Length`, una respuesta.
use std::io::{BufRead, Read, Write};

/// Cabeceras de más de 8 KB se rechazan.
pub const MAX_HEAD: usize = 8 * 1024;

#[derive(Debug)]
pub struct Request {
    pub method: String,
    /// Ruta tal cual llegó, con `?…`.
    pub target: String,
    /// Ruta sin la parte `?…`.
    pub path: String,
    pub headers: Vec<(String, String)>,
    pub body: Vec<u8>,
}

impl Request {
    pub fn header(&self, name: &str) -> Option<&str> {
        self.headers.iter().find(|(k, _)| k.eq_ignore_ascii_case(name)).map(|(_, v)| v.as_str())
    }
    /// El cliente pidió cerrar la conexión tras la respuesta.
    pub fn wants_close(&self) -> bool {
        self.header("Connection").is_some_and(|v| v.eq_ignore_ascii_case("close"))
    }
}

#[derive(Debug, PartialEq, Eq)]
pub enum ReadError {
    /// El cliente cerró (o calló) sin empezar otra petición.
    Closed,
    /// Cuerpo mayor que el límite: 413.
    TooLarge,
    /// Petición que no se entiende: 400.
    Bad,
}

fn line<R: BufRead>(r: &mut R, used: &mut usize) -> Result<String, ReadError> {
    let mut buf = Vec::new();
    let n = r.by_ref().take((MAX_HEAD - *used) as u64 + 1).read_until(b'\n', &mut buf).map_err(|_| ReadError::Closed)?;
    *used += n;
    if *used > MAX_HEAD {
        return Err(ReadError::Bad);
    }
    if n == 0 {
        return Err(ReadError::Closed);
    }
    String::from_utf8(buf).map(|s| s.trim_end_matches(['\r', '\n']).to_string()).map_err(|_| ReadError::Bad)
}

pub fn read_request<R: BufRead>(r: &mut R, max_body: usize) -> Result<Request, ReadError> {
    let mut used = 0;
    let first = line(r, &mut used)?;
    let mut parts = first.split(' ');
    let (Some(method), Some(target), Some(version)) = (parts.next(), parts.next(), parts.next()) else {
        return Err(ReadError::Bad);
    };
    if !version.starts_with("HTTP/1.") {
        return Err(ReadError::Bad);
    }
    let mut headers = Vec::new();
    loop {
        let l = line(r, &mut used).map_err(|e| if e == ReadError::Closed { ReadError::Bad } else { e })?;
        if l.is_empty() {
            break;
        }
        let (k, v) = l.split_once(':').ok_or(ReadError::Bad)?;
        headers.push((k.trim().to_string(), v.trim().to_string()));
    }
    let mut req = Request {
        method: method.to_string(),
        target: target.to_string(),
        path: target.split('?').next().unwrap_or("").to_string(),
        headers,
        body: Vec::new(),
    };
    if req.header("Transfer-Encoding").is_some() {
        return Err(ReadError::Bad);
    }
    let len = match req.header("Content-Length") {
        Some(v) => v.parse::<usize>().map_err(|_| ReadError::Bad)?,
        None => 0,
    };
    if len > max_body {
        return Err(ReadError::TooLarge);
    }
    req.body = vec![0; len];
    r.read_exact(&mut req.body).map_err(|_| ReadError::Bad)?;
    Ok(req)
}

fn reason(code: u16) -> &'static str {
    match code {
        200 => "OK",
        301 => "Moved Permanently",
        400 => "Bad Request",
        401 => "Unauthorized",
        403 => "Forbidden",
        404 => "Not Found",
        413 => "Payload Too Large",
        429 => "Too Many Requests",
        _ => "Error",
    }
}

pub fn write_response<W: Write>(w: &mut W, code: u16, headers: &[(&str, &str)], body: &[u8], close: bool) -> std::io::Result<()> {
    let mut head = format!("HTTP/1.1 {code} {}\r\nContent-Length: {}\r\n", reason(code), body.len());
    for (k, v) in headers {
        head.push_str(&format!("{k}: {v}\r\n"));
    }
    head.push_str(if close { "Connection: close\r\n\r\n" } else { "Connection: keep-alive\r\n\r\n" });
    w.write_all(head.as_bytes())?;
    w.write_all(body)?;
    w.flush()
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Cursor;

    fn read(raw: &str, max: usize) -> Result<Request, ReadError> {
        read_request(&mut Cursor::new(raw.as_bytes().to_vec()), max)
    }

    #[test]
    fn reads_a_post_with_body() {
        let r = read("POST /api/say?x=1 HTTP/1.1\r\nHost: a\r\nX-Nala-Token: t\r\nContent-Length: 4\r\n\r\nhola", 100).unwrap();
        assert_eq!((r.method.as_str(), r.path.as_str(), r.body.as_slice()), ("POST", "/api/say", &b"hola"[..]));
        assert_eq!(r.header("x-nala-token"), Some("t"));
    }

    #[test]
    fn two_requests_on_one_connection() {
        let mut c = Cursor::new(b"GET / HTTP/1.1\r\n\r\nGET /b HTTP/1.1\r\nConnection: close\r\n\r\n".to_vec());
        assert_eq!(read_request(&mut c, 0).unwrap().path, "/");
        let second = read_request(&mut c, 0).unwrap();
        assert!(second.path == "/b" && second.wants_close());
        assert_eq!(read_request(&mut c, 0).unwrap_err(), ReadError::Closed);
    }

    #[test]
    fn rejects_big_bodies_and_garbage() {
        assert_eq!(read("POST / HTTP/1.1\r\nContent-Length: 5000\r\n\r\n", 4096).unwrap_err(), ReadError::TooLarge);
        assert_eq!(read("hola\r\n\r\n", 10).unwrap_err(), ReadError::Bad);
        assert_eq!(read("POST / HTTP/1.1\r\nTransfer-Encoding: chunked\r\n\r\n", 10).unwrap_err(), ReadError::Bad);
        let huge = format!("GET / HTTP/1.1\r\nX: {}\r\n\r\n", "a".repeat(MAX_HEAD));
        assert_eq!(read(&huge, 10).unwrap_err(), ReadError::Bad);
    }

    #[test]
    fn writes_a_response() {
        let mut out = Vec::new();
        write_response(&mut out, 200, &[("Content-Type", "text/plain")], b"ok", true).unwrap();
        let s = String::from_utf8(out).unwrap();
        assert!(s.starts_with("HTTP/1.1 200 OK\r\nContent-Length: 2\r\nContent-Type: text/plain\r\nConnection: close\r\n\r\nok"));
    }
}
