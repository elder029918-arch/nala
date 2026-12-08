# Nala

Un notch con mascota para Windows: una píldora arriba de la pantalla con música, Pomodoro, tareas,
agua, calendario y una carita que se asoma cuando te levantas del PC y te saluda al volver.

Diseño: [docs/superpowers/specs/2026-12-07-nala-design.md](docs/superpowers/specs/2026-12-07-nala-design.md)

## Requisitos

- Windows 10/11 x64
- [Rust](https://rustup.rs) (toolchain `stable-x86_64-pc-windows-msvc`) y Visual Studio Build Tools con C++
- Node.js 20+ y WebView2 (ya viene en Windows 11)

## Desarrollo

```powershell
npm install
npm run tauri dev      # abre Nala en modo desarrollo
npm test               # tests del frontend (Vitest)
cargo test --manifest-path src-tauri/Cargo.toml   # tests de Rust
npm run release        # tests + build + release/NalaSetup.exe
```

## Funciones

- **Fase 1:** notch arriba de la pantalla (tamaños, monitor, pegado o flotante, oculto a pantalla
  completa), mascota que saluda al iniciar, se asoma cuando te levantas, se duerme y te saluda al
  volver, reacciones de batería, arranque con Windows.
- **Fase 2:** música de cualquier app con controles multimedia de Windows (carátula, progreso,
  anterior/pausa/siguiente), letras sincronizadas con píldora en vivo, páginas ordenables con
  iconos, HUD de volumen, brillo, Bloq Mayús e idioma del teclado, y avisos de batería, Wi‑Fi e
  internet y auriculares Bluetooth.

## Instalar

`npm run release` deja el instalador en `release/NalaSetup.exe`. Se instala solo para tu usuario
(sin pedir administrador) en `%LOCALAPPDATA%\Nala\nala.exe`. El arranque con Windows se activa
desde la tarjeta inicial o en Ajustes → General (clic derecho en el notch o icono de la bandeja).

## Datos

Nala guarda sus ajustes y datos en `%APPDATA%\Nala\` (las letras descargadas en
`%APPDATA%\Nala\lyrics\`). No envía telemetría. La única red que usa es
[LRCLIB](https://lrclib.net), para buscar letras con el título, artista, disco y duración de la canción.

## Limitaciones conocidas

- **Vidrio:** la píldora se dibuja translúcida (si Windows tiene la transparencia activada y no hay
  ahorro de batería) u opaca, pero sin el desenfoque *acrylic* de Windows. Ese desenfoque se aplica a
  toda la zona visible de la ventana y difuminaría también el área de la mascota bajo la píldora.
