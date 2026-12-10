package app.nala.remote;

import java.net.URI;
import java.security.MessageDigest;
import java.util.Locale;

/** Lo que trae el QR de Nala: la dirección (con el token) y la huella del certificado del PC. */
public final class Pairing {
    public final String url;
    public final String fingerprint;

    Pairing(String url, String fingerprint) {
        this.url = url;
        this.fingerprint = fingerprint;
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
        String token = null, fp = null;
        for (String kv : u.getRawQuery().split("&")) {
            int i = kv.indexOf('=');
            if (i <= 0) continue;
            String k = kv.substring(0, i), v = kv.substring(i + 1);
            if (k.equals("t")) token = v;
            if (k.equals("fp")) fp = v.toLowerCase(Locale.ROOT);
        }
        if (token == null || token.isEmpty() || fp == null || !fp.matches("[0-9a-f]{64}")) return null;
        String base = "https://" + u.getHost() + ":" + u.getPort() + "/?t=" + token;
        return new Pairing(base, fp);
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
