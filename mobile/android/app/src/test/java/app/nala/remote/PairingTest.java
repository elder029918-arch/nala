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
    public void fingerprintIsSha256Hex() {
        assertEquals(FP, Pairing.sha256Hex("abc".getBytes()));
        assertTrue(Pairing.matches(FP.toUpperCase(), "abc".getBytes()));
        assertFalse(Pairing.matches(FP, "abd".getBytes()));
    }
}
