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
- **Causa encontrada (app 1.2):** en el Poco F5 de Elder (HyperOS 3, Android 15) la app se cerraba al abrir el lector de QR: `NoClassDefFoundError: androidx/core/content/ContextCompat`. zxing-android-embedded lo usa y no lo trae. Se arregló añadiendo `androidx.core:core:1.13.1`. Con la 1.2 el lector abre en su móvil. El aviso de «técnicas de refuerzo de seguridad» era solo el diálogo de cierre de HyperOS.
- Historial: **La 1.1 (release, no depurable) TAMBIÉN se cierra al abrirla en el móvil de Elder** (10 dic 2026), con el mismo aviso de su capa de fabricante: «Nala está utilizando técnicas de refuerzo de seguridad que no son compatibles con la versión actual de Android». En el emulador (Android 17 puro) abre y funciona entera. El fallo depende del móvil.
  1. **Antes de tocar código, conseguir la traza.** Pedir a Elder: (a) la marca, modelo y versión de Android del móvil (Ajustes → Acerca del teléfono); (b) captura de «Ver historial» en el aviso; o (c) activar Opciones de desarrollador → Depuración USB, conectar por cable y ejecutar `adb logcat -b crash` y `adb logcat | findstr /i "nala AndroidRuntime"` justo al abrir la app.
  2. Ese aviso lo muestran capas como ColorOS/realme/OnePlus o HyperOS cuando la app muere al arrancar. También puede salir si el sistema no acepta el APK o la firma: comprobar si la app llega a crear proceso (`adb shell pidof app.nala.remote`).
  3. Si no hay traza, probar en este orden, compilando y dándole a Elder un APK por cada intento (subir `versionCode` cada vez):
     - Bajar la cadena de compilación a una estable y conocida: AGP 8.7.x + Gradle 8.10 + JDK 17/21 (Temurin; `JAVA_HOME` solo para el build). Hoy se usa AGP 9.3.1 + Gradle 9.7.1 + JDK 25, muy nuevos.
     - Proyecto mínimo de prueba: solo una actividad con un `TextView` y sin zxing. Si ese abre, el culpable es una dependencia o el tema. Después añadir el WebView y luego el lector de QR.
     - Cambiar el tema a `@android:style/Theme.DeviceDefault.NoActionBar` y quitar los colores de barras del XML.
     - `targetSdk 35` con borde a borde y manejo de insets, por si la capa exige un target reciente.
     - Firmar con una clave propia de Elder en vez de la de depuración. Algunas capas desconfían de la firma «Android Debug». Elder crea la clave con `keytool` y exporta las variables `NALA_KEYSTORE*`; el build ya las usa.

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

## Tarea nueva: usar Nala fuera de la red de casa

Elder quiere controlar el PC desde el móvil **también fuera de su Wi-Fi** (datos móviles u otra red). Hoy el servidor solo escucha en la red local, `auth::is_private` filtra IPs, y el QR lleva la IP local.

Opciones, de mejor a peor:

> **HECHO en Nala 0.9.9 y app 1.3:** el PC acepta conexiones de Tailscale (`auth::allowed_peer`). El QR lleva `&alt=<IP 100.x>` si Tailscale está conectado al abrir Ajustes → Móvil, que también lo indica. La app guarda `alt` e intenta primero la IP de casa y luego la de Tailscale, con la misma huella. Probado en el Poco F5 con datos móviles: funciona. La app 1.4 comprueba en 2,5 s qué dirección responde; antes se quedaba en negro más de un minuto esperando la IP de casa. MagicDNS no se usa.

1. **Tailscale (recomendada).** Red privada cifrada entre el PC y el móvil, sin abrir puertos.
   - Elder instala Tailscale en el PC y en el móvil con la misma cuenta; él crea la cuenta e inicia sesión.
   - En Nala: aceptar también conexiones desde direcciones de Tailscale (100.64.0.0/10 y fd7a:115c:a1e0::/48) en `auth::is_private`, con una prueba. En Ajustes → Móvil, una opción «Usar fuera de casa (Tailscale)» que genere el QR con la IP 100.x del PC o su nombre MagicDNS.
   - En la app: guardar varias direcciones (local y Tailscale) con la misma huella e intentar primero la local y luego la de Tailscale. La huella del certificado sigue siendo la misma, así que la seguridad no cambia.
2. **Cloudflare Tunnel o similar.** Expone el PC a Internet a través de un dominio. Más frágil: hay que proteger el token, limitar intentos y tener cuidado con «Ver la pantalla» y con mouse y teclado. Solo con el visto bueno explícito de Elder.
3. **Abrir el puerto en el router.** No recomendado: deja el control del PC expuesto a Internet.

Lo que no cambia: todo apagado por defecto, el token y la huella en el QR, y el aviso en el PC cuando alguien ve la pantalla. Fuera de casa, recordar que el streaming de pantalla gasta datos (unos 8 fps a 1280 px; quizá bajar la calidad o los fps fuera de la red local).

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
