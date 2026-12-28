<div align="center">

<img src="assets/icon.png" width="112" height="112" alt="GlassPlay Icon" />

# GlassPlay

**Widget flotante de música *Liquid Glass* ultraligero para Windows y Android.**  
Sin WebView, sin navegador embebido, sin API keys y con **21 temas con arquitectura visual propia**.

<p>
  <img src="https://img.shields.io/badge/Windows-v2.1.0-0078D4?style=for-the-badge&logo=windows11&logoColor=white" alt="Windows v2.1.0" />
  <img src="https://img.shields.io/badge/Android-v1.1.0-3DDC84?style=for-the-badge&logo=android&logoColor=white" alt="Android v1.1.0" />
  <img src="https://img.shields.io/badge/Rust-Native%20Direct2D-DEA584?style=for-the-badge&logo=rust&logoColor=black" alt="Rust Native" />
  <img src="https://img.shields.io/badge/Java-Zero%20Gradle-ED8B00?style=for-the-badge&logo=openjdk&logoColor=white" alt="Pure Java" />
  <img src="https://img.shields.io/badge/Temas-21%20Dise%C3%B1os-FFB830?style=for-the-badge" alt="21 Temas" />
  <img src="https://img.shields.io/badge/Repo-Privado-1F2937?style=for-the-badge&logo=github&logoColor=white" alt="Private Repo" />
</p>

[Características](#-características-principales) · [PC vs Android](#-edición-pc-vs-android) · [Catálogo de 21 temas](#-catálogo-de-21-temas) · [Rendimiento](#-rendimiento-medido) · [Compilación](#-compilación) · [Estructura](#-estructura-del-proyecto)

</div>

---

## ✨ Características principales

<table>
<tr>
<td width="50%" valign="top">

### 🧊 Estética Liquid Glass
- Cristal translúcido con opacidad ajustable (`10%–95%`).
- **Tinte dual-tono adaptativo** extraído de la carátula (12 buckets HSL).
- Reflejo especular Fresnel, transiciones fluidas y 3 tamaños de Pill (**Nano**, **Mini**, **Normal**).
- **Marquee ping-pong** automático cuando el título o artista no caben en la ventana.

</td>
<td width="50%" valign="top">

### 🎮 Pensado para Gaming
- **Modo Juego / Modo Fantasma**: deja pasar todos los clics/toques directamente al juego.
- **Control de FPS**: botón **Alto FPS** en PC (`VSync` vs `Eco FPS`) y selector de 3 modos en Android (**Eco**, **Equilibrado**, **Alto**).
- **Sin login ni API keys**: funciona vía Windows **SMTC** y Android **MediaSessionManager**.
- **Compatible con Spotify, YouTube Music** y reproductores del sistema.

</td>
</tr>
<tr>
<td width="50%" valign="top">

### 🔊 Audio inteligente
- **En PC**: volumen y silencio **exclusivos** del reproductor vía **WASAPI** (no toca el juego) + **audio reactivo** opcional en tiempo real.
- **En Android**: control de `STREAM_MUSIC`, **auto-plegado al borde** tipo Game Turbo y **botón Centrar** con límite seguro debajo de la barra de notificaciones.

</td>
<td width="50%" valign="top">

### 🛡️ Privado, nativo y limpio
- **Cero WebView / cero Electron**: un único proceso nativo en Windows y APK de **~185 KB** en Android.
- **Instancia única** en Windows (`CreateMutexW`) que restaura la ventana si ya está abierta.
- **Cero notificaciones persistentes propias** en Android.

</td>
</tr>
</table>

---

## ⚔️ Edición PC vs Android

| Característica | 🖥️ Windows (`GlassPlay v2.1.0`) | 📱 Android (`GlassPlay v1.1.0`) |
| --- | --- | --- |
| **Stack** | Rust + Win32 + DirectComposition + Direct2D 1.1 + DirectWrite + WIC | Java puro (`--release 11`) + `aapt2` + `d8` (sin Gradle) |
| **Compatibilidad** | Windows 10 / 11 (x64) | Android 8.0 – 15 (`minSdk 26`, `targetSdk 34`) |
| **Integración multimedia** | Windows SMTC (Spotify, YT Music, web, etc.) | `MediaListenerService` + fallback de carátula en 3 niveles |
| **Control de volumen** | Exclusivo por app (**WASAPI**) + rueda `±5%` | `STREAM_MUSIC` integrado |
| **Audio reactivo** | Sí (opcional, desactivado por defecto) | Animación sincronizada por modo FPS |
| **Tasa de fotogramas** | Botón **Alto FPS** (`VSync` 60/120/144 Hz vs `Eco` ~15 FPS) | Selector **Eco** · **Equilibrado** · **Alto** |
| **Protección en partida** | **Modo Juego** (`Ctrl+Alt+G`) + arrastre con recolección a Pill | **Modo Fantasma** (Android 12–15 safe alpha) + **Centrar** |
| **Temas incluidos** | **21** diseños completos | **21** diseños completos |
| **Soporte OEM** | Bandeja del sistema, autostart e instancia única | Xiaomi/HyperOS, Samsung, OPPO/Realme, OnePlus, Huawei/Honor, Vivo/iQOO, Motorola, AOSP |
| **Tamaño final** | ~`0.7 MB` `.exe` | ~`185 KB` `.apk` (firmado v2 + v3) |

---

## 🎨 Catálogo de 21 temas

Cada tema cambia **paleta, geometría, marco de carátula, estilo de botones, barra de progreso, ecualizador y arquitectura de fondo**:

| Grupo | Tema | Estilo visual |
| --- | --- | --- |
| **Esenciales** | `Oscuro` · `Claro` · `OLED` | Liquid Glass clásico, cristal luminoso y negro puro con miras `+` |
| **Sistemas & Apps** | `Pulse` · `Aero` · `Chat` · `Lounge` · `Crimson` | Onda HyperOS, Windows 7 Aero Glass, burbujas de voz, cliente oscuro con rail lateral y disco rojo |
| **Estudio & Retro** | `Vinyl` · `Vintage` · `Nord` · `Mocha` · `Tokyo` · `Sunset` | Vinilo giratorio, deck cassette/Hi-Fi con VU meter, blueprint ártico, bento pastel, PCB neón y synthwave |
| **Gaming & Pop** | `Clockwork` · `Hazard` · `Astral` | Engranajes victorianos, cinta urbana CRT, astrolabio con **barra de progreso como tren espacial** |
| | `Voxel` · `Tactical` · `Prism` | Césped/deepslate con fuente pixelada OFL 1.1, HUD UAV con radar, HUD cielo-blanco con cristal facetado |
| | **`Mythic`** | **MLBB *Mythical Glory***: obsidiana-violeta, oro campeón `#FFB830`, carmesí-magenta `#E83880`, minimapa cuadrado recto, marcador 5v5, 5 estrellas de rango y rueda de habilidades curva |

---

## 📊 Rendimiento medido

### 🖥️ Windows — Nativo Direct2D vs v1.1.0 WebView2

| Métrica | v1.1.0 (WebView2) | **v2.1.0 (Nativo Direct2D)** | Reducción |
| --- | ---: | ---: | ---: |
| Procesos | 7 | **1** | **−85.7%** |
| RAM (Working Set) | 589.5 MB | **~41–51 MB** | **−91.3%** |
| Memoria privada | 337.0 MB | **21.8 MB** | **−93.5%** |
| CPU (reproduciendo) | 8.31% | **0.65%** (`0.0%` en pausa) | **−92.2%** |
| Hilos / Handles | 143 / 3,471 | **17 / 383** | **−88% / −89%** |

### 📱 Android — Telemetría real vía ADB (Redmi Note 10S)

| Métrica | Valor medido |
| --- | ---: |
| **RAM Total (PSS)** | **44.8 MB** (`GL mtrack: 7.9 MB`, `Views: 79`, `0` WebViews) |
| **Fluidez (`gfxinfo`)** | **0.00% jank** (`p50: 8 ms`, `p95: 11 ms`, `p99: 13 ms`) |
| **CPU en pausa** | **0.0%** (ticker detenido) |

---

## ⌨️ Controles y atajos (PC)

| Acción | Resultado |
| --- | --- |
| `Ctrl + Alt + S` | Mostrar / ocultar globalmente |
| `Ctrl + Alt + G` | Activar / desactivar **Modo Juego** (click-through) |
| **Rueda del ratón** | Ajustar volumen exclusivo (`±5%`) |
| **Clic central** | Play / Pausa instantáneo |
| **Arrastrar** | Recoge a Pill suavemente y reubica en cualquier borde/esquina |
| **Botón copiar** | Copia `"Canción — Artista"` al portapapeles |

---

## 🛠️ Compilación

### 🖥️ Windows (PC)

Requiere **Rust** (toolchain MSVC) y Windows SDK.

```powershell
# Compilar en modo release
cargo build --release

# (Opcional) Firmar localmente con SHA-256
.\sign.ps1

# Ejecutar
.\target\release\glassplay.exe
```

Configuración persistente en `%APPDATA%\GlassPlay\config.json` (con migración automática desde `%APPDATA%\SpotifyGlass`).

### 📱 Android (Móvil)

Requiere **JDK 11+** y **Android SDK Build-Tools 35 / Platform 34**.

```powershell
cd android
.\build.ps1

# Instalar por ADB
adb install -r dist\GlassPlay-v1.1.0.apk
```

> **Nota de seguridad:** El repositorio excluye explícitamente `target/`, `build/`, `dist/`, ejecutables (`.exe`), paquetes (`.apk`) y claves de firma (`.jks`, `.cer`, `.pfx`).

---

## 📁 Estructura del proyecto

```text
GlassPlay/
├── src/                        # 🖥️ Edición Windows (Rust nativo)
│   ├── main.rs                 # Ventana Win32, instancia única, VSync/Eco, bandeja y hotkeys
│   ├── renderer.rs             # Motor GPU Direct3D11 + DirectComposition + Direct2D + WIC
│   ├── theme.rs                # Catálogo de 21 temas (paletas y geometría)
│   ├── ui_layout.rs            # Layout DIP, hit-testing, animaciones y clustering HSL
│   ├── smtc.rs                 # Integración WinRT SMTC (Spotify, YT Music, etc.)
│   ├── audio.rs                # Control WASAPI exclusivo + picos reactivos L/R
│   ├── config.rs               # Persistencia JSON y autostart
│   └── win_glass.rs            # Utilidades Win32 (Acrylic, topmost, portapapeles)
├── assets/                     # Ícono Liquid Glass (.ico/.png/.rgba) y fuentes OFL 1.1
├── Cargo.toml / build.rs       # Configuración Rust y metadatos del ejecutable
├── sign.ps1                    # Script de firma local SHA-256
├── STATE.md                    # Estado técnico de la versión PC
└── android/                    # 📱 Edición Android (Java puro, sin Gradle)
    ├── AndroidManifest.xml     # v1.1.0 (versionCode 4) y <queries> OEM
    ├── build.ps1               # Pipeline aapt2 → javac → d8 → zipalign → apksigner
    ├── res/                    # Ícono launcher y fuentes pixeladas OFL 1.1
    ├── src/com/frost343/spotifyglass/
    │   ├── MainActivity.java           # Control Hub Liquid Glass (3 pestañas)
    │   ├── LiquidGlassOverlayView.java # Overlay GPU, caché estática, 21 temas y 3 modos FPS
    │   ├── OverlayService.java         # Servicio silencioso + límite seguro superior
    │   ├── MediaListenerService.java   # Escucha multimedia + fallback de carátulas
    │   ├── AppTheme.java               # Catálogo de 21 temas
    │   ├── AppPrefs.java               # Preferencias persistentes
    │   ├── ColorExtractor.java         # Extracción dual-tono HSL
    │   ├── MediaState.java             # Estado inmutable de reproducción
    │   └── OemCompat.java              # Compatibilidad multi-marca y Modo Fantasma seguro
    └── STATE.md                # Estado técnico de la versión Android
```

---

<div align="center">

Desarrollado por **Frost_343** · Repositorio privado  
*Windows `v2.1.0` · Android `v1.1.0`*

</div>
