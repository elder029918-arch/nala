package app.nala.remote;

import android.annotation.SuppressLint;
import android.app.Activity;
import android.content.Intent;
import android.content.SharedPreferences;
import android.content.pm.ApplicationInfo;
import android.graphics.Color;
import android.graphics.Typeface;
import android.graphics.drawable.GradientDrawable;
import android.net.http.SslCertificate;
import android.net.http.SslError;
import android.os.Bundle;
import android.util.TypedValue;
import android.view.Gravity;
import android.view.View;
import android.webkit.SslErrorHandler;
import android.webkit.WebChromeClient;
import android.webkit.WebResourceError;
import android.webkit.WebResourceRequest;
import android.webkit.WebResourceResponse;
import android.webkit.WebSettings;
import android.webkit.WebView;
import android.webkit.WebViewClient;
import android.widget.Button;
import android.widget.ImageView;
import android.widget.LinearLayout;
import android.widget.TextView;

import com.google.zxing.client.android.Intents;
import com.google.zxing.integration.android.IntentIntegrator;
import com.google.zxing.integration.android.IntentResult;

import java.security.cert.X509Certificate;

/**
 * App de Nala para el móvil: empareja con el QR de Ajustes → Móvil y abre la página de control
 * del PC. Solo acepta el certificado cuya huella venía en el QR, así nadie puede hacerse pasar
 * por tu PC aunque esté en la misma Wi-Fi.
 */
public class MainActivity extends Activity {
    private static final int INK = Color.rgb(0x12, 0x14, 0x1b);
    private static final int TEXT = Color.rgb(0xf3, 0xef, 0xe6);
    private static final int MUTED = Color.rgb(0xa3, 0xa0, 0x99);
    private static final int FUR = Color.rgb(0xf2, 0xb4, 0x5a);

    private SharedPreferences prefs;
    private Pairing pairing;
    private WebView web;
    /** Ya se probó por Tailscale tras fallar la dirección de casa. */
    private boolean triedAlt;
    /** Cada intento de conexión; uno viejo que termina tarde no abre nada. */
    private int connectAttempt;

    @Override
    protected void onCreate(Bundle state) {
        super.onCreate(state);
        prefs = getSharedPreferences("pairing", MODE_PRIVATE);
        String url = prefs.getString("url", null), fp = prefs.getString("fp", null);
        if (url != null && fp != null) pairing = new Pairing(url, fp, prefs.getString("alt", null));
        // Solo en la versión de depuración: emparejar con `adb shell am start -d <url del QR>`
        // (para probar sin cámara). En la versión normal otra app no puede cambiar el PC.
        boolean debuggable = (getApplicationInfo().flags & ApplicationInfo.FLAG_DEBUGGABLE) != 0;
        Pairing fromIntent = debuggable && getIntent().getData() != null ? Pairing.parse(getIntent().getData().toString()) : null;
        if (fromIntent != null) save(fromIntent);
        if (pairing == null) showWelcome(null);
        else showRemote();
    }

    // ---------- Pantallas ----------

    private void showWelcome(String problem) {
        destroyWeb();
        LinearLayout col = column();
        col.addView(logo());
        col.addView(text("Nala", 30, TEXT, true));
        col.addView(text("Controla tu PC desde el móvil.", 16, TEXT, false));
        col.addView(space(18));
        col.addView(text("En el PC abre Nala → Ajustes → Móvil, activa el control y escanea el código que aparece.", 14, MUTED, false));
        if (problem != null) {
            col.addView(space(14));
            col.addView(text(problem, 14, Color.rgb(0xff, 0x8a, 0x7e), false));
        }
        col.addView(space(26));
        col.addView(button("Escanear el código", true, v -> scan()));
        setContentView(col);
    }

    private void showOffline(String title, String detail) {
        destroyWeb();
        LinearLayout col = column();
        col.addView(logo());
        col.addView(text(title, 22, TEXT, true));
        col.addView(space(8));
        col.addView(text(detail, 14, MUTED, false));
        col.addView(space(26));
        col.addView(button("Reintentar", true, v -> showRemote()));
        col.addView(space(10));
        col.addView(button("Escanear el código otra vez", false, v -> scan()));
        col.addView(space(10));
        col.addView(button("Desvincular este móvil", false, v -> askUnlink()));
        setContentView(col);
    }

    /** Olvida el PC (dirección, token y huella) tras confirmarlo, y vuelve al inicio. */
    private void askUnlink() {
        new android.app.AlertDialog.Builder(this)
                .setTitle("¿Desvincular este móvil?")
                .setMessage("La app olvidará tu PC y tendrás que escanear el código otra vez para usarla. "
                        + "Para que nadie más pueda entrar con el enlace anterior, genera uno nuevo en el PC (Ajustes → Móvil).")
                .setPositiveButton("Desvincular", (d, w) -> unlink())
                .setNegativeButton("Cancelar", null)
                .show();
    }

    private void unlink() {
        connectAttempt++;
        pairing = null;
        prefs.edit().clear().apply();
        android.webkit.CookieManager.getInstance().removeAllCookies(null);
        android.webkit.WebStorage.getInstance().deleteAllData();
        showWelcome(null);
    }

    /**
     * Busca qué dirección del PC responde (casa o Tailscale) y abre esa. Una IP de casa
     * vista desde los datos móviles no contesta ni rechaza: sin esta comprobación el
     * WebView se queda en negro más de un minuto antes de rendirse.
     */
    private void showRemote() {
        destroyWeb();
        LinearLayout col = column();
        col.addView(logo());
        col.addView(text("Conectando con tu PC…", 18, TEXT, true));
        setContentView(col);
        final Pairing p = pairing;
        final int attempt = ++connectAttempt;
        new Thread(() -> {
            String found = null;
            for (String candidate : p.candidates()) {
                if (reachable(candidate, 2500)) {
                    found = candidate;
                    break;
                }
            }
            // Si ninguna responde, se carga la de casa para que el WebView muestre el error.
            final String target = found != null ? found : p.url;
            final boolean onAlt = found != null && !found.equals(p.url);
            runOnUiThread(() -> {
                if (attempt == connectAttempt && !isFinishing()) openWeb(target, onAlt);
            });
        }).start();
    }

    /** ¿Acepta conexiones el PC en esa dirección? Solo abre y cierra el socket TCP. */
    private static boolean reachable(String url, int timeoutMs) {
        try (java.net.Socket sock = new java.net.Socket()) {
            java.net.URI u = java.net.URI.create(url);
            sock.connect(new java.net.InetSocketAddress(u.getHost(), u.getPort()), timeoutMs);
            return true;
        } catch (Exception e) {
            return false;
        }
    }

    @SuppressLint("SetJavaScriptEnabled")
    private void openWeb(String target, boolean onAlt) {
        triedAlt = onAlt;
        destroyWeb();
        web = new WebView(this);
        web.setBackgroundColor(INK);
        WebSettings s = web.getSettings();
        s.setJavaScriptEnabled(true);
        s.setDomStorageEnabled(true);
        s.setMediaPlaybackRequiresUserGesture(false);
        s.setAllowFileAccess(false);
        s.setAllowContentAccess(false);
        // La página reconoce la app (p. ej. para ocultar el dictado, que en WebView no funciona).
        s.setUserAgentString(s.getUserAgentString() + " NalaApp/1");
        web.setWebViewClient(new Client());
        // Sin esto, los confirm() y alert() de la página (p. ej. al apagar el PC) no se ven.
        web.setWebChromeClient(new WebChromeClient());
        setContentView(web);
        web.loadUrl(target);
    }

    private final class Client extends WebViewClient {
        @Override
        public void onReceivedSslError(WebView view, SslErrorHandler handler, SslError error) {
            SslCertificate c = error.getCertificate();
            X509Certificate x = c == null ? null : c.getX509Certificate();
            byte[] der = null;
            try {
                if (x != null) der = x.getEncoded();
            } catch (Exception ignored) {
            }
            if (der != null && sameHost(error.getUrl()) && Pairing.matches(pairing.fingerprint, der)) {
                handler.proceed();
            } else {
                handler.cancel();
                // En otra Wi-Fi, la IP de casa puede ser de otro aparato: se prueba por Tailscale.
                if (tryAlt()) return;
                showOffline("Este no es tu PC",
                        "El certificado no coincide con el del código que escaneaste. Si reinstalaste Nala en el PC, escanea el código otra vez.");
            }
        }

        @Override
        public void onReceivedError(WebView view, WebResourceRequest req, WebResourceError err) {
            if (req.isForMainFrame() && !tryAlt()) {
                showOffline("No encuentro Nala en tu PC", pairing.alt == null
                        ? "Comprueba que el PC está encendido, con Nala abierta, en la misma Wi-Fi que el móvil y con el control desde el móvil activado. Para usarla fuera de casa, instala Tailscale en el PC y en el móvil y escanea el código otra vez."
                        : "No responde ni en tu Wi-Fi ni por Tailscale. Comprueba que el PC está encendido con Nala abierta y que Tailscale está conectado en el PC y en el móvil.");
            }
        }

        @Override
        public void onReceivedHttpError(WebView view, WebResourceRequest req, WebResourceResponse res) {
            if (req.isForMainFrame() && (res.getStatusCode() == 401 || res.getStatusCode() == 403)) {
                showOffline("El código cambió", "En el PC se generó un código nuevo. Escanéalo otra vez.");
            }
        }

        @Override
        public boolean shouldOverrideUrlLoading(WebView view, WebResourceRequest req) {
            String link = req.getUrl().toString();
            if (Pairing.isUnlinkLink(link)) {
                askUnlink();
                return true;
            }
            if (sameHost(link)) return false;
            // Cualquier otro enlace se abre fuera de la app.
            try {
                startActivity(new Intent(Intent.ACTION_VIEW, req.getUrl()));
            } catch (Exception ignored) {
            }
            return true;
        }
    }

    private boolean sameHost(String url) {
        return url != null && pairing.isOurs(url);
    }

    /** Si la dirección de casa falla, prueba una vez por Tailscale. */
    private boolean tryAlt() {
        String alt = pairing.altUrl();
        if (triedAlt || alt == null || web == null) return false;
        triedAlt = true;
        web.post(() -> {
            if (web != null) web.loadUrl(alt);
        });
        return true;
    }

    // ---------- Escanear ----------

    private void scan() {
        IntentIntegrator in = new IntentIntegrator(this);
        in.setDesiredBarcodeFormats(IntentIntegrator.QR_CODE);
        in.setPrompt("Apunta al código de Nala en el PC");
        in.setBeepEnabled(false);
        in.setOrientationLocked(false);
        in.addExtra(Intents.Scan.SCAN_TYPE, Intents.Scan.NORMAL_SCAN);
        in.initiateScan();
    }

    @Override
    protected void onActivityResult(int request, int result, Intent data) {
        IntentResult r = IntentIntegrator.parseActivityResult(request, result, data);
        if (r == null) {
            super.onActivityResult(request, result, data);
            return;
        }
        if (r.getContents() == null) {
            if (pairing == null) showWelcome(null);
            return;
        }
        Pairing p = Pairing.parse(r.getContents());
        if (p == null) {
            showWelcome(r.getContents().startsWith("https://")
                    ? "Ese código es de una versión antigua de Nala. Actualiza Nala en el PC y vuelve a escanear."
                    : "Ese código no es de Nala.");
            return;
        }
        save(p);
        showRemote();
    }

    private void save(Pairing p) {
        pairing = p;
        prefs.edit().putString("url", p.url).putString("fp", p.fingerprint).putString("alt", p.alt).apply();
    }

    // ---------- Ciclo de vida ----------

    @Override
    public void onBackPressed() {
        if (web != null && web.canGoBack()) web.goBack();
        else super.onBackPressed();
    }

    @Override
    protected void onPause() {
        super.onPause();
        if (web != null) web.onPause();
    }

    @Override
    protected void onResume() {
        super.onResume();
        if (web != null) web.onResume();
    }

    @Override
    protected void onDestroy() {
        destroyWeb();
        super.onDestroy();
    }

    private void destroyWeb() {
        if (web == null) return;
        web.stopLoading();
        web.destroy();
        web = null;
    }

    // ---------- Piezas de la interfaz ----------

    private int dp(float v) {
        return Math.round(TypedValue.applyDimension(TypedValue.COMPLEX_UNIT_DIP, v, getResources().getDisplayMetrics()));
    }

    private LinearLayout column() {
        LinearLayout col = new LinearLayout(this);
        col.setOrientation(LinearLayout.VERTICAL);
        col.setGravity(Gravity.CENTER);
        col.setBackgroundColor(INK);
        col.setPadding(dp(32), dp(32), dp(32), dp(32));
        return col;
    }

    private View logo() {
        ImageView img = new ImageView(this);
        img.setImageResource(R.mipmap.ic_launcher);
        LinearLayout.LayoutParams lp = new LinearLayout.LayoutParams(dp(96), dp(96));
        lp.bottomMargin = dp(18);
        img.setLayoutParams(lp);
        return img;
    }

    private TextView text(String s, float sp, int color, boolean bold) {
        TextView t = new TextView(this);
        t.setText(s);
        t.setTextSize(TypedValue.COMPLEX_UNIT_SP, sp);
        t.setTextColor(color);
        t.setGravity(Gravity.CENTER);
        t.setLineSpacing(0, 1.15f);
        if (bold) t.setTypeface(Typeface.DEFAULT_BOLD);
        return t;
    }

    private View space(int h) {
        View v = new View(this);
        v.setLayoutParams(new LinearLayout.LayoutParams(1, dp(h)));
        return v;
    }

    private Button button(String label, boolean primary, View.OnClickListener onClick) {
        Button b = new Button(this);
        b.setText(label);
        b.setAllCaps(false);
        b.setTextSize(TypedValue.COMPLEX_UNIT_SP, 16);
        b.setTypeface(Typeface.DEFAULT_BOLD);
        b.setTextColor(primary ? INK : TEXT);
        GradientDrawable bg = new GradientDrawable();
        bg.setCornerRadius(dp(14));
        bg.setColor(primary ? FUR : Color.rgb(0x27, 0x2b, 0x38));
        b.setBackground(bg);
        b.setStateListAnimator(null);
        b.setOnClickListener(onClick);
        LinearLayout.LayoutParams lp = new LinearLayout.LayoutParams(LinearLayout.LayoutParams.MATCH_PARENT, dp(52));
        b.setLayoutParams(lp);
        return b;
    }
}
