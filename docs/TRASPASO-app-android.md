# Traspaso: app de Nala para Android

Escrito el 10 dic 2026 para que otra IA termine la app y la deje funcionando. Responde a Elder en español.

## Qué es y qué tiene que hacer

Nala es una app de escritorio para Windows (Tauri 2 + Svelte 5, repo `C:\Users\Elder\Documents\nala`, rama `feat/fase9`). Incluye un servidor HTTPS en la red local para controlar el PC desde el móvil: música, volumen, abrir apps, hablarle a Nala, mouse y teclado, y ver la pantalla. Hasta ahora se usa desde el navegador del móvil.

La app de Android tiene que:

1. La primera vez, escanear el QR de **Nala → Ajustes → Móvil** y guardar el emparejamiento.
2. Las siguientes veces, abrir directamente la página de control del PC a pantalla completa, sin el aviso de certificado del navegador.
3. Aceptar **solo** el certificado de ese PC (fijado por la huella del QR). Si el certificado no coincide, negarse y avisar.
4. Si el PC no responde o el token cambió (401/403), ofrecer «Reintentar» y «Escanear otra vez».
5. Llevar el icono de la cachorrita golden y llamarse «Nala».

## Estado actual (10 dic 2026, app 1.1)

- Código en `mobile/android/` (Java, una sola actividad, sin AppCompat). `npm run android` pasa las pruebas unitarias, compila la versión **release** (no depurable) y la deja en `release/Nala-movil.apk`.
- La release va firmada con la clave de depuración de este PC, salvo que existan las variables `NALA_KEYSTORE`, `NALA_KEYSTORE_PASSWORD`, `NALA_KEY_ALIAS` y `NALA_KEY_PASSWORD` (la clave la crea y guarda Elder).
- **Probado en emulador** (AVD `nala_test`, Android 17, páginas de 16 KB) contra un servidor HTTPS de prueba con certificado propio:
  - La app abre y el emparejamiento funciona.
  - Carga la página de control: música, apps, confirmación de apagar, pantalla en vivo.
  - Con una huella falsa, se niega con «Este no es tu PC».
  - La release abre sin cerrarse.
- Para probar sin cámara, solo la versión de depuración acepta emparejar con `adb shell am start -n app.nala.remote/.MainActivity -d '<url del QR>'`. La release lo ignora, para que otra app no pueda cambiar el PC.
- **Pendiente:** confirmar en el móvil de Elder. La 1.0 (APK de depuración) se cerraba al abrirla, con el aviso de su capa de fabricante sobre «técnicas de refuerzo de seguridad». La 1.1 ya no es depurable; si sigue cerrándose, conseguir la traza con «Ver historial» o con `adb logcat -b crash` y revisar las sospechas de abajo.

### Sospechas, a comprobar con la traza

1. **Herramientas muy nuevas**: AGP 9.3.1 + Gradle 9.7.1 + JDK 25 (el `jbr` de Android Studio). Se eligieron porque Gradle 8 no corre en Java 25. Si la traza apunta a la compilación (VerifyError, dex, clases que faltan), bajar a una combinación estable: AGP 8.7–8.11 + Gradle 8.x + JDK 17/21 (instalar Temurin 21, `JAVA_HOME` solo para el build).
2. **zxing-android-embedded 4.3.0** usado con `IntentIntegrator` desde un `android.app.Activity` simple. Si falla, usar `ScanContract` con `androidx.activity:activity` y `ComponentActivity`. Otra opción es el escáner de Google (`com.google.android.gms:play-services-code-scanner`), que no necesita permiso de cámara.
3. **Tema** `android:Theme.Material.NoActionBar` con colores de barras: en algunas capas de fabricante conviene `Theme.DeviceDefault.NoActionBar` o `Theme.Material3` de material-components.
4. **APK de depuración** (`application-debuggable`): algunas capas tratan distinto las apps depurables. Probar un build *release* firmado. **Elder genera y guarda la clave de firma**: no crearla, leerla ni guardarla tú; dale el comando `keytool` y que configure `signingConfigs` con variables de entorno.
5. **targetSdk 34 con compileSdk 36**: debería funcionar, pero si la tienda o el sistema exigen 35+, adaptar las barras con insets (borde a borde).

## Cómo se empareja (no cambiar el formato sin cambiar los dos lados)

- El QR contiene `https://<ip-local>:<puerto>/?t=<token>&fp=<sha256-hex del certificado DER>`.
  - El PC lo genera en `src-tauri/src/remote/mod.rs` (`pairing_url`).
  - La huella sale de `src-tauri/src/remote/tls.rs` (`fingerprint`, `fingerprint_of`); el certificado DER está en el directorio de datos de Nala (`remote-cert.der`).
  - Nala ≥ 0.9.6 ya publica este QR; las versiones anteriores no traen `fp`.
- La página del móvil es `src-tauri/src/remote/page.html`. Lee el token de `?t=` y lo manda en la cabecera `X-Nala-Token` en cada `fetch` (`/api/...`; la pantalla en `/api/screen?w=`, que devuelve JPEG). La página ignora `fp`.
- En la app, `Pairing.java` lee el QR y lo valida (https, puerto, `t` no vacío, `fp` de 64 hex) y compara huellas en tiempo constante. Tiene pruebas en `app/src/test/.../PairingTest.java`; conservarlas.
- En `MainActivity.java`, `onReceivedSslError` hace `proceed()` solo si el host:puerto es el emparejado **y** la huella del certificado coincide; en cualquier otro caso `cancel()`. Esto es lo que da la seguridad: **no aceptar nunca certificados sin comprobar la huella**, ni siquiera para depurar.
- La URL y la huella se guardan en `SharedPreferences` privadas, con `allowBackup=false`. El token es un secreto: no escribirlo en logs.

## Detalles que ya se sabe que pasan

- La página usa `webkitSpeechRecognition` para dictar; en WebView no existe. Ocultar ese botón dentro de la app, por ejemplo con un User-Agent propio o un `?app=1` que la página detecte, o aceptar que se dicte con el micrófono del teclado.
- La pestaña «Pantalla y mouse» pide frames unos 8 por segundo y se detiene con `visibilitychange`; la app llama a `web.onPause()` y `web.onResume()`.
- Si la IP del PC cambia, hay que volver a escanear. Una mejora opcional sería buscar el PC con mDNS/NSD (`_nala._tcp`), pero el PC aún no lo anuncia.

## Cómo comprobar que funciona (criterios de aceptación)

1. `npm run android` termina sin errores y las pruebas unitarias pasan (`:app:testDebugUnitTest`).
2. En el emulador y en el móvil de Elder la app abre sin cerrarse y muestra la pantalla de bienvenida con la cachorrita.
3. Con Nala 0.9.6 en el PC (Ajustes → Móvil activado): escanear, cargar la página de control y que funcionen la música, el volumen, las apps, el teclado, el touchpad y ver la pantalla.
4. Con un QR de otro PC, o cambiando `remote-cert.der`, la app se niega con «Este no es tu PC».
5. Con el PC apagado aparece «No encuentro Nala en tu PC»; con «Generar enlace nuevo» en el PC aparece «El código cambió».

## Reglas que no se rompen

- No subir a GitHub ni crear etiquetas sin un «sí» explícito de Elder para esa vez.
- No crear, leer ni guardar claves de firma, contraseñas, `.pfx`, `.jks` ni `%USERPROFILE%\.tauri\nala.key`. Elder se encarga de las claves.
- No cerrar el proceso de Nala en el PC; pedir a Elder que la cierre desde la bandeja.
- No escribir en disco ni en logs el token, el audio, las transcripciones ni las imágenes de la pantalla.
- `arreglos.md` es solo local: no se sube.
- Pruebas del PC: `npx vitest run`, `npx svelte-check --threshold error` y `cd src-tauri && cargo test --lib` (en Bash: `export PATH="$HOME/.cargo/bin:$PATH"`).
