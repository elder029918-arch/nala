//! Quién puede usar el control del móvil: red privada, token y un límite de peticiones.
use std::net::IpAddr;

/// Redes privadas: 10/8, 172.16/12, 192.168/16, 127/8, enlace local; en IPv6 ::1, fe80::/10 y fc00::/7.
pub fn is_private(ip: IpAddr) -> bool {
    match ip {
        IpAddr::V4(v4) => v4.is_private() || v4.is_loopback() || v4.is_link_local(),
        IpAddr::V6(v6) => {
            if let Some(v4) = v6.to_ipv4_mapped() {
                return is_private(IpAddr::V4(v4));
            }
            let first = v6.segments()[0];
            v6.is_loopback() || (first & 0xffc0) == 0xfe80 || (first & 0xfe00) == 0xfc00
        }
    }
}

/// Dirección de la red privada de Tailscale (100.64.0.0/10 o fd7a:115c:a1e0::/48): el móvil
/// llega por un túnel cifrado entre tus dispositivos aunque esté fuera de casa.
pub fn is_tailscale(ip: IpAddr) -> bool {
    match ip {
        IpAddr::V4(v4) => {
            let o = v4.octets();
            o[0] == 100 && (o[1] & 0xc0) == 64
        }
        IpAddr::V6(v6) => match v6.to_ipv4_mapped() {
            Some(v4) => is_tailscale(IpAddr::V4(v4)),
            None => {
                let s = v6.segments();
                s[0] == 0xfd7a && s[1] == 0x115c && s[2] == 0xa1e0
            }
        },
    }
}

/// Quién puede abrir una conexión: la red de casa o tus dispositivos de Tailscale.
pub fn allowed_peer(ip: IpAddr) -> bool {
    is_private(ip) || is_tailscale(ip)
}

/// Token correcto (comparación en tiempo constante); un token vacío nunca autoriza.
pub fn authorized(token_param: Option<&str>, token: &str) -> bool {
    let Some(given) = token_param else { return false };
    if token.is_empty() || given.len() != token.len() {
        return false;
    }
    given.bytes().zip(token.bytes()).fold(0u8, |acc, (a, b)| acc | (a ^ b)) == 0
}

/// Máximo de peticiones por segundo.
pub const PER_SECOND: u32 = 20;

/// Ventana de un segundo: hasta `max` peticiones; el resto recibe 429.
pub struct RateLimit {
    window: u64,
    count: u32,
    max: u32,
}

impl RateLimit {
    pub fn new(max: u32) -> Self {
        RateLimit { window: u64::MAX, count: 0, max }
    }
    pub fn allow(&mut self, now_ms: u64) -> bool {
        let w = now_ms / 1000;
        if w != self.window {
            self.window = w;
            self.count = 0;
        }
        self.count += 1;
        self.count <= self.max
    }
}

/// 16 bytes del generador del sistema en 32 caracteres hexadecimales.
pub fn new_token() -> String {
    let mut bytes = [0u8; 16];
    fill_random(&mut bytes);
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

#[cfg(windows)]
fn fill_random(buf: &mut [u8]) {
    use windows::Win32::Security::Cryptography::{BCryptGenRandom, BCRYPT_USE_SYSTEM_PREFERRED_RNG};
    let ok = unsafe { BCryptGenRandom(None, buf, BCRYPT_USE_SYSTEM_PREFERRED_RNG) }.is_ok();
    assert!(ok, "BCryptGenRandom falló");
}

#[cfg(not(windows))]
fn fill_random(buf: &mut [u8]) {
    use std::io::Read;
    std::fs::File::open("/dev/urandom").and_then(|mut f| f.read_exact(buf)).expect("sin /dev/urandom");
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ip(s: &str) -> IpAddr {
        s.parse().unwrap()
    }

    #[test]
    fn private_networks_only() {
        for ok in ["192.168.1.5", "10.0.0.1", "172.20.0.1", "127.0.0.1", "::1", "fe80::1", "::ffff:192.168.0.9"] {
            assert!(is_private(ip(ok)), "{ok} debería ser privada");
        }
        for bad in ["172.32.0.1", "8.8.8.8", "2001:4860::8888", "::ffff:8.8.8.8"] {
            assert!(!is_private(ip(bad)), "{bad} no es privada");
        }
    }

    #[test]
    fn tailscale_addresses_are_allowed_but_the_rest_of_internet_is_not() {
        for ok in ["100.64.0.1", "100.101.102.103", "100.127.255.254", "fd7a:115c:a1e0::1", "::ffff:100.90.1.2"] {
            assert!(is_tailscale(ip(ok)), "{ok} es de Tailscale");
            assert!(allowed_peer(ip(ok)), "{ok} puede conectarse");
        }
        for bad in ["100.63.255.255", "100.128.0.1", "8.8.8.8", "fd7a:115c:a1e1::1"] {
            assert!(!is_tailscale(ip(bad)), "{bad} no es de Tailscale");
        }
        assert!(allowed_peer(ip("192.168.1.5")));
        assert!(!allowed_peer(ip("8.8.8.8")));
    }

    #[test]
    fn token_must_match_and_not_be_empty() {
        assert!(authorized(Some("abc123"), "abc123"));
        assert!(!authorized(Some("viejo"), "abc123"));
        assert!(!authorized(None, "abc123"));
        assert!(!authorized(Some(""), ""), "token vacío nunca autoriza");
    }

    #[test]
    fn twenty_one_requests_in_one_second_are_limited() {
        let mut r = RateLimit::new(PER_SECOND);
        for i in 0..20 {
            assert!(r.allow(1_000 + i), "petición {i}");
        }
        assert!(!r.allow(1_500));
        assert!(r.allow(2_001), "en el segundo siguiente vuelve a dejar");
    }

    #[test]
    fn new_token_is_32_hex_and_random() {
        let a = new_token();
        assert_eq!(a.len(), 32);
        assert!(a.chars().all(|c| c.is_ascii_hexdigit()));
        assert_ne!(a, new_token());
    }
}
