package app.nala.remote;

import static org.junit.Assert.*;

import org.junit.Test;

public class PairingTest {
    private static final String FP = "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad";

    @Test
    public void readsTheQrOfNala() {
        Pairing p = Pairing.parse("https://192.168.1.20:47321/?t=abc123&fp=" + FP);
        assertNotNull(p);
        assertEquals("https://192.168.1.20:47321/?t=abc123", p.url);
        assertEquals(FP, p.fingerprint);
        assertEquals("192.168.1.20:47321", p.hostPort());
    }

    @Test
    public void rejectsQrWithoutFingerprintOrToken() {
        assertNull(Pairing.parse("https://192.168.1.20:47321/?t=abc123"));
        assertNull(Pairing.parse("https://192.168.1.20:47321/?fp=" + FP));
        assertNull(Pairing.parse("http://192.168.1.20:47321/?t=a&fp=" + FP));
        assertNull(Pairing.parse("https://192.168.1.20:47321/?t=a&fp=zz"));
        assertNull(Pairing.parse("hola"));
        assertNull(Pairing.parse(null));
    }

    @Test
    public void remembersTheTailscaleAddressForOutsideHome() {
        Pairing p = Pairing.parse("https://192.168.1.20:47470/?t=abc&fp=" + FP + "&alt=100.101.102.103");
        assertNotNull(p);
        assertEquals("https://192.168.1.20:47470/?t=abc", p.url);
        assertEquals("https://100.101.102.103:47470/?t=abc", p.altUrl());
        assertTrue(p.isOurs("https://100.101.102.103:47470/api/state"));
        assertTrue(p.isOurs("https://192.168.1.20:47470/"));
        assertFalse(p.isOurs("https://100.101.102.104:47470/"));
        assertFalse(p.isOurs("https://evil.example:47470/"));
        // Sin Tailscale, no hay dirección alternativa; una «alt» rara se ignora.
        assertNull(Pairing.parse("https://192.168.1.20:47470/?t=abc&fp=" + FP).altUrl());
        assertNull(Pairing.parse("https://192.168.1.20:47470/?t=abc&fp=" + FP + "&alt=evil.example").altUrl());
    }

    @Test
    public void triesHomeFirstThenTailscale() {
        Pairing p = Pairing.parse("https://192.168.1.20:47470/?t=abc&fp=" + FP + "&alt=100.101.102.103");
        assertEquals(java.util.Arrays.asList("https://192.168.1.20:47470/?t=abc", "https://100.101.102.103:47470/?t=abc"), p.candidates());
        assertEquals(java.util.Arrays.asList("https://192.168.1.20:47470/?t=abc"), Pairing.parse("https://192.168.1.20:47470/?t=abc&fp=" + FP).candidates());
    }

    @Test
    public void recognizesTheUnlinkLinkOfTheControlPage() {
        assertTrue(Pairing.isUnlinkLink("nala-app://unlink"));
        assertFalse(Pairing.isUnlinkLink("https://192.168.1.20:47470/unlink"));
        assertFalse(Pairing.isUnlinkLink("nala-app://otra-cosa"));
        assertFalse(Pairing.isUnlinkLink(null));
    }

    @Test
    public void fingerprintIsSha256Hex() {
        assertEquals(FP, Pairing.sha256Hex("abc".getBytes()));
        assertTrue(Pairing.matches(FP.toUpperCase(), "abc".getBytes()));
        assertFalse(Pairing.matches(FP, "abd".getBytes()));
    }
}
