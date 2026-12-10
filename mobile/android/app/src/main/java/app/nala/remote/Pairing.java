package app.nala.remote;

import java.net.URI;
import java.security.MessageDigest;
import java.util.Locale;

/** Lo que trae el QR de Nala: la dirección (con el token) y la huella del certificado del PC. */
public final class Pairing {
    public final String url;
    public final String fingerprint;
    /** IP de Tailscale del PC (para fuera de casa) o null. */
    public final String alt;

    Pairing(String url, String fingerprint) {
        this(url, fingerprint, null);
    }

    Pairing(String url, String fingerprint, String alt) {
        this.url = url;
        this.fingerprint = fingerprint;
        this.alt = isTailscaleIp(alt) ? alt : null;
    }

    /** La misma dirección pero por Tailscale, o null si el PC no lo tenía al emparejar. */
    public String altUrl() {
        if (alt == null) return null;
        URI u = URI.create(url);
        return "https://" + alt + ":" + u.getPort() + "/?" + u.getRawQuery();
    }

    /** Enlace «Desvincular este móvil» de la página de control. */
    public static boolean isUnlinkLink(String url) {
        return "nala-app://unlink".equals(url);
    }

    /** Direcciones a probar, en orden: la de casa y luego la de Tailscale. */
    public java.util.List<String> candidates() {
        java.util.List<String> out = new java.util.ArrayList<>();
        out.add(url);
        String a = altUrl();
        if (a != null) out.add(a);
        return out;
    }

    /** ¿Es una dirección de este PC (en casa o por Tailscale)? */
    public boolean isOurs(String other) {
        try {
            URI o = new URI(other), u = URI.create(url);
            if (!"https".equals(o.getScheme()) || o.getPort() != u.getPort()) return false;
            return u.getHost().equals(o.getHost()) || (alt != null && alt.equals(o.getHost()));
        } catch (Exception e) {
            return false;
        }
    }

    /** 100.64.0.0/10: la red privada de Tailscale. */
    static boolean isTailscaleIp(String s) {
        if (s == null || !s.matches("100\\.\\d{1,3}\\.\\d{1,3}\\.\\d{1,3}")) return false;
        String[] p = s.split("\\.");
        int b = Integer.parseInt(p[1]), c = Integer.parseInt(p[2]), d = Integer.parseInt(p[3]);
        return b >= 64 && b <= 127 && c <= 255 && d <= 255;
    }

    /** host:puerto del PC, para no salir de él. */
    public String hostPort() {
        URI u = URI.create(url);
        return u.getHost() + ":" + u.getPort();
    }

    /** Lee el QR de Ajustes → Móvil. Devuelve null si no es de Nala o le falta la huella. */
    public static Pairing parse(String text) {
        if (text == null) return null;
        URI u;
        try {
            u = new URI(text.trim());
        } catch (Exception e) {
            return null;
        }
        if (!"https".equals(u.getScheme()) || u.getHost() == null || u.getPort() <= 0 || u.getRawQuery() == null) return null;
        String token = null, fp = null, alt = null;
        for (String kv : u.getRawQuery().split("&")) {
            int i = kv.indexOf('=');
            if (i <= 0) continue;
            String k = kv.substring(0, i), v = kv.substring(i + 1);
            if (k.equals("t")) token = v;
            if (k.equals("fp")) fp = v.toLowerCase(Locale.ROOT);
            if (k.equals("alt")) alt = v;
        }
        if (token == null || token.isEmpty() || fp == null || !fp.matches("[0-9a-f]{64}")) return null;
        String base = "https://" + u.getHost() + ":" + u.getPort() + "/?t=" + token;
        return new Pairing(base, fp, alt);
    }

    public static String sha256Hex(byte[] data) {
        try {
            byte[] h = MessageDigest.getInstance("SHA-256").digest(data);
            StringBuilder sb = new StringBuilder();
            for (byte b : h) sb.append(String.format(Locale.ROOT, "%02x", b));
            return sb.toString();
        } catch (Exception e) {
            return "";
        }
    }

    /** ¿Es este certificado el del PC emparejado? */
    public static boolean matches(String fingerprint, byte[] certificate) {
        return fingerprint != null && MessageDigest.isEqual(
                fingerprint.toLowerCase(Locale.ROOT).getBytes(), sha256Hex(certificate).getBytes());
    }
}
