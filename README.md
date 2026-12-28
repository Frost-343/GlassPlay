<p align="center">
  <img src="assets/banner.svg" width="100%" alt="GlassPlay Banner" />
</p>

<p align="center">
  <img src="https://img.shields.io/badge/Windows-v2.1.0-0f172a?style=flat-square&labelColor=059669" alt="Windows v2.1.0" />
  <img src="https://img.shields.io/badge/Android-v1.1.0-0f172a?style=flat-square&labelColor=0284c7" alt="Android v1.1.0" />
  <img src="https://img.shields.io/badge/Temas-21-0f172a?style=flat-square&labelColor=334155" alt="21 Temas" />
  <img src="https://img.shields.io/badge/Licencia-Privado-0f172a?style=flat-square&labelColor=1e293b" alt="Privado" />
</p>

> Widget flotante minimalista con cristal translúcido para controlar la música sobre cualquier ventana o juego. Nativo en **Rust (Direct2D)** y **Java puro**, sin WebView ni claves de API.

---

GlassPlay permanece como una pill compacta sobre la pantalla y se expande con controles de reproducción, barra de progreso, volumen y ajustes rápidos. En Windows se integra directamente con **SMTC** y en Android con `MediaSessionManager`, funcionando con cualquier reproductor compatible con el sistema.

## PC vs Android

| Aspecto | Windows (`v2.1.0`) | Android (`v1.1.0`) |
| --- | --- | --- |
| Tecnología | Rust, Win32, DirectComposition, Direct2D 1.1, DirectWrite, WIC | Java (`--release 11`), `aapt2`, `d8` (sin Gradle) |
| Compatibilidad | Windows 10 / 11 (x64) | Android 8.0 – 15 (`minSdk 26`, `targetSdk 34`) |
| Control multimedia | Windows SMTC | `MediaListenerService` + fallback de carátula en 3 niveles |
| Volumen | Exclusivo por aplicación (WASAPI) y rueda del ratón (`±5%`) | `STREAM_MUSIC` |
| Audio reactivo | Opcional (desactivado por defecto) | No |
| Tasa de fotogramas | Botón **Alto FPS** (`VSync` vs `Eco` ~15 FPS) | Selector **Eco** · **Equilibrado** · **Alto** |
| Modo juego | Click-through (`Ctrl+Alt+G`) y arrastre con recolección a Pill | Modo Fantasma seguro (Android 12–15) y botón **Centrar** |
| Utilidades extra | Instancia única, bandeja del sistema, inicio automático | Auto-plegado al borde, accesos directos por fabricante |
| Tamaño final | ~0.7 MB (`.exe`) | ~185 KB (`.apk` firmado v2 + v3) |

## Rendimiento

### Windows

| Métrica | Versión anterior (WebView2) | Actual (`v2.1.0` nativo) |
| --- | ---: | ---: |
| Procesos | 7 | **1** |
| RAM (Working Set) | 589.5 MB | **~41–51 MB** |
| Memoria privada | 337.0 MB | **21.8 MB** |
| CPU (reproduciendo) | 8.31% | **0.65%** (0% en pausa) |
| Hilos / Handles | 143 / 3,471 | **17 / 383** |

### Android (medición real por ADB)

| Métrica | Valor |
| --- | ---: |
| RAM total (PSS) | **44.8 MB** (`GL mtrack: 7.9 MB`, `Views: 79`) |
| Fluidez (`gfxinfo`) | **0.00% jank** (`p50: 8 ms`, `p95: 11 ms`, `p99: 13 ms`) |
| CPU en pausa | **0%** (ticker detenido) |

## Temas (21)

Cada tema define su propia paleta, bordes, marco de carátula, botones, barra de progreso, ecualizador y fondo:

- **Esenciales:** Oscuro, Claro, OLED
- **Interfaz:** Pulse, Aero, Chat, Lounge, Crimson
- **Estudio y retro:** Vinyl, Vintage, Nord, Mocha, Tokyo, Sunset
- **Juegos y fantasía:** Clockwork, Hazard, Astral (barra de progreso como tren espacial), Voxel (fuente pixelada OFL 1.1), Tactical, Prism, Mythic (obsidiana-violeta, oro y carmesí con minimapa cuadrado y rueda de habilidades)

Todos incluyen tinte dual-tono adaptativo opcional extraído de la carátula.

## Atajos y controles (PC)

- `Ctrl + Alt + S` — Mostrar / ocultar globalmente
- `Ctrl + Alt + G` — Activar / desactivar Modo Juego (click-through)
- **Rueda del ratón** — Volumen exclusivo (`±5%`)
- **Clic central** — Play / Pausa
- **Arrastrar** — Recoge la ventana a Pill para moverla cómodamente
- **Botón copiar** — Copia `"Canción — Artista"` al portapapeles

En Android, el botón **Centrar** devuelve la Pill al centro superior debajo de la barra de notificaciones; un límite de seguridad impide que quede atrapada allí al arrastrarla.

## Compilación

### Windows

Requiere Rust (toolchain MSVC) y Windows SDK.

```powershell
cargo build --release

# Firma local opcional con SHA-256
.\sign.ps1

.\target\release\glassplay.exe
```

La configuración se guarda en `%APPDATA%\GlassPlay\config.json`.

### Android

Requiere JDK 11+ y Android SDK Build-Tools 35 / Platform 34.

```powershell
cd android
.\build.ps1

# Instalar por ADB
adb install -r dist\GlassPlay-v1.1.0.apk
```

El `.gitignore` excluye `target/`, `build/`, `dist/`, ejecutables (`.exe`), paquetes (`.apk`) y claves o certificados de firma (`.jks`, `.cer`, `.pfx`).

## Estructura

```text
GlassPlay/
├── src/                        Edición Windows (Rust)
│   ├── main.rs                 Ventana Win32, instancia única, VSync/Eco, bandeja y hotkeys
│   ├── renderer.rs             Renderizador D3D11 + DirectComposition + Direct2D + WIC
│   ├── theme.rs                Catálogo de 21 temas
│   ├── ui_layout.rs            Layout DIP, hit-testing, animaciones y color HSL
│   ├── smtc.rs                 Control multimedia vía WinRT SMTC
│   ├── audio.rs                Volumen WASAPI por proceso y picos reactivos
│   ├── config.rs               Persistencia JSON y autostart
│   └── win_glass.rs            Utilidades Win32 (Acrylic, topmost, portapapeles)
├── assets/                     Banner SVG, ícono (.ico/.png/.rgba) y fuentes OFL 1.1
├── Cargo.toml / build.rs       Configuración de compilación y recursos Windows
├── sign.ps1                    Script de firma local SHA-256
└── android/                    Edición Android (Java puro, sin Gradle)
    ├── AndroidManifest.xml     v1.1.0 (versionCode 4) y <queries> del sistema
    ├── build.ps1               aapt2 -> javac -> d8 -> zipalign -> apksigner
    ├── res/                    Ícono launcher y fuentes OFL 1.1
    └── src/com/frost343/spotifyglass/
        ├── MainActivity.java
        ├── LiquidGlassOverlayView.java
        ├── OverlayService.java
        ├── MediaListenerService.java
        ├── AppTheme.java
        ├── AppPrefs.java
        ├── ColorExtractor.java
        ├── MediaState.java
        └── OemCompat.java
```

---

<p align="center">
  <sub>Mantenido por <strong>Frost_343</strong> · Repositorio privado</sub>
</p>
