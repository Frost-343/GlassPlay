<p align="center">
  <img src="assets/banner.svg" width="100%" alt="GlassPlay — Music Overlay" />
</p>

<p align="center">
  <img src="https://img.shields.io/badge/Windows-v2.9.5-0b101b?style=flat-square&labelColor=059669" alt="Windows v2.9.5" />
  <img src="https://img.shields.io/badge/Android-v1.7.3-0b101b?style=flat-square&labelColor=0284c7" alt="Android v1.7.3" />
  <img src="https://img.shields.io/badge/Temas-22-0b101b?style=flat-square&labelColor=0d9488" alt="22 Temas" />
  <img src="https://img.shields.io/badge/Motor-Zero%20WebView-0b101b?style=flat-square&labelColor=334155" alt="Zero WebView" />
  <a href="LICENSE"><img src="https://img.shields.io/badge/Licencia-GPLv3-0b101b?style=flat-square&labelColor=1e293b" alt="Licencia GPL-3.0" /></a>
</p>

<p align="center">
  <a href="#novedades-y-modos">Modos</a> ·
  <a href="#windows-vs-android">Windows vs Android</a> ·
  <a href="#rendimiento">Rendimiento</a> ·
  <a href="#catálogo-de-temas">Temas</a> ·
  <a href="#controles-y-atajos">Controles</a> ·
  <a href="#compilación">Compilación</a> ·
  <a href="#arquitectura">Arquitectura</a>
</p>

---

> Widget flotante nativo con estética de **cristal translúcido** para controlar la reproducción musical sobre cualquier ventana o juego a pantalla completa. Construido en **Rust (`Direct2D` + `DirectComposition` + `HLSL`)** para Windows y **Java puro (sin Gradle)** para Android, sin WebView, sin login y sin claves de API.

GlassPlay permanece como una cápsula compacta sobre la pantalla y se expande con fluidez hacia una tarjeta redimensionable con controles, espectro en vivo, barra de progreso temática, volumen y ajustes rápidos. En Windows se integra con **SMTC** y en Android con `MediaSessionManager`, funcionando con cualquier reproductor compatible con el sistema.

---

## Novedades y modos

<p align="center">
  <img src="assets/modes-preview.svg" width="100%" alt="Tamaños de Pill, Card redimensionable 2D y Modo Fantasma selectivo" />
</p>

| Capacidad | Descripción |
| :--- | :--- |
| **Cristal refractado GPU** | Shader HLSL de refracción y desenfoque de fondo GPU redondeado (`sdRoundedBox`), sin recortes cuadrados de DWM en esquinas. |
| **4 tamaños de Pill** | `Nano`, `Mini`, `Normal` y `Grande`, todos con **controles inline** opcionales (`Play/Pausa` y `Siguiente`) y **mini barra de progreso temática** en vivo. |
| **Card redimensionable 2D** | Ajuste libre de ancho, alto o diagonal desde bordes y esquinas con escalado proporcional en los 22 temas; doble clic restaura el tamaño base. |
| **Audio Reactivo 2.0 (PC)** | Captura WASAPI Loopback + FFT Radix-2 de 1024 puntos en 8 bandas con detección de beats, picos flotantes (`peak-hold`), micro-espectro de 13 barras y niveles `OFF / Sutil / Medio / Alto`. |
| **Modo Juego / Fantasma selectivo** | Click-through real entre procesos (`Ctrl+Alt+G` en PC o botón dedicado en Android). Con botones inline activos en la Pill, solo `Play/Pausa` y `Siguiente` permanecen cliqueables sin robar foco. |
| **Tinte adaptativo v2** | Muestreo `36×36` en 24 buckets HSL con 4 intensidades (`OFF / Sutil / Medio / Vivo`) que retinta paleta, sliders, bordes y detalles manteniendo el tema original intacto en `OFF`. |

---

## Windows vs Android

| Aspecto | Windows (`v2.9.5`) | Android (`v1.7.3`) |
| :--- | :--- | :--- |
| **Stack nativo** | Rust, Win32, Direct3D 11 (HLSL), DirectComposition, Direct2D 1.1, DirectWrite, WIC | Java (`--release 11`), `aapt2`, `d8`, `zipalign`, `apksigner` (sin Gradle) |
| **Compatibilidad** | Windows 10 / 11 (x64) | Android 8.0 – 15 (`minSdk 26`, `targetSdk 34`) |
| **Control multimedia** | Windows SMTC (bytes crudos de carátula) | `MediaListenerService` + registro universal de reproductores y fallback de carátula |
| **Volumen** | Exclusivo por sesión de audio (WASAPI) y rueda del ratón (`±5%`) | `STREAM_MUSIC` |
| **Audio reactivo** | WASAPI Loopback + FFT 1024-pt (`OFF / Sutil / Medio / Alto`) | Excluido intencionalmente en móvil |
| **Tasa de fotogramas** | **Alto FPS** (`VSync` hardware) vs **Eco FPS** (`~15 FPS`, `0%` en pausa) | Selector **Eco** · **Equilibrado** · **Alto** |
| **Tamaños de Pill** | `190×38` · `224×44` · `256×52` · `316×52` DIP | `108×24` · `126×28` · `154×32` · `192×32` dp |
| **Card redimensionable** | `320–520 × 164–260` DIP (defecto `344×180`) | `216–320 × 108–166` dp (defecto `234×114`) |
| **Modo Juego / Fantasma** | Click-through (`Ctrl+Alt+G`) + controles inline selectivos | Fantasma seguro (Android 12–15) + botón dedicado en Card + proxy selectivo |
| **Utilidades** | Instancia única, bandeja del sistema, inicio automático, arrastre con recolección a Pill | Auto-plegado al borde, botón **Centrar**, accesos OEM para 15+ marcas |
| **Tamaño del binario** | `~1.34 MB` (`.exe`) | `~225 KB` (`.apk` firmado v2 + v3) |

---

## Rendimiento

### Windows (medición real reproduciendo con Alto FPS ON + Reactivo Alto)

| Métrica | Versión legacy (WebView2) | Actual (`v2.9.5` nativo) | Mejora |
| :--- | ---: | ---: | ---: |
| **Procesos** | 7 | **1** | `-85.7%` |
| **RAM Privada** | 337.0 MB | **26.8 MB** | `-92.1%` |
| **RAM Working Set** | 589.5 MB | **57.8 MB** | `-90.2%` |
| **CPU (reproduciendo)** | 8.31% | **0.97%** (`0.0%` en pausa) | `-88.3%` |
| **Hilos / Handles** | 143 / 3,471 | **18 / 407** | `-87%` |

### Android (medición real por ADB)

| Métrica | Valor |
| :--- | ---: |
| **RAM total (PSS)** | **~38–51 MB** (`0` `StencilAttachment` en GPU Caches) |
| **Fluidez (`gfxinfo`)** | **0.00% jank** (`p50: 8–12 ms`, `p99: 13–14 ms`) |
| **CPU en pausa** | **0%** (ticker completamente detenido) |

---

## Catálogo de temas

<p align="center">
  <img src="assets/themes-palette.svg" width="100%" alt="Catálogo de 22 temas arquitectónicos de GlassPlay" />
</p>

Cada uno de los **22 temas** define paleta, radios, marco de carátula, estilo de controles, barra de progreso (20 diseños dedicados, replicados en la mini barra de la Pill), ecualizador y escena de fondo:

- **Esenciales:** Oscuro, Claro, OLED
- **Interfaz y cristal:** Pulse, Aero, Chat, Lounge, Crimson
- **Estudio y retro:** Vinyl, Vintage, Nord, Mocha, Tokyo, Sunset
- **Juegos y temáticos:** Clockwork, Hazard, Astral, Voxel (fuente pixelada OFL 1.1), Tactical, Prism, Mythic y **Miku** (escenario Vocaloid turquesa/magenta con coletas animadas, barra piano-roll MIDI e insignia `01`)

---

## Controles y atajos

### Windows

| Acción | Comportamiento |
| :--- | :--- |
| `Ctrl + Alt + S` | Mostrar / ocultar globalmente |
| `Ctrl + Alt + G` | Activar / desactivar Modo Juego (click-through) |
| **Rueda del ratón** | Ajustar volumen exclusivo de la sesión (`±5%`) |
| **Clic central** | Play / Pausa instantáneo |
| **Arrastrar ventana** | Recoge la Card suavemente a Pill bajo el cursor para reposicionar |
| **Arrastrar borde / esquina** | Redimensiona la Card en 2D (doble clic restaura `344×180`) |
| **Clic en título / copiar** | Copia `"Canción — Artista"` al portapapeles |

### Android

- **Doble toque en la Pill:** Play / Pausa instantáneo sin expandir.
- **Botones inline:** Play / Pausa y Siguiente directos en los 4 tamaños de Pill (incluso con Modo Fantasma activo).
- **Arrastrar al borde:** pliega la Pill en una pestaña lateral compacta.
- **Botón Fantasma / Centrar:** acceso directo al modo click-through en la Card y centrado seguro bajo la barra de estado.

Para detalles completos de la edición móvil, consulta [android/README.md](android/README.md).

---

## Compilación

### Windows

Requiere **Rust** (toolchain MSVC) y **Windows SDK**.

```powershell
cargo build --release
.\target\release\glassplay.exe
```

La configuración se guarda en `%APPDATA%\GlassPlay\config.json`.

### Android

Requiere **JDK 11+** y **Android SDK Build-Tools 35 / Platform 34**.

```powershell
cd android
.\build.ps1

# Instalar por ADB
adb install -r dist\GlassPlay-v1.7.3.apk
```

El archivo `.gitignore` excluye `target/`, `build/`, `dist/`, ejecutables (`.exe`), paquetes (`.apk`) y certificados/claves de firma (`.jks`, `.cer`, `.pfx`).

> **Nota sobre falsos positivos en antivirus:** `glassplay.exe` es un binario nativo en **Rust** distribuido **sin firma de pago**. Por este motivo, algunos motores heurísticos secundarios en VirusTotal (como *Bkav Pro* o *SecureAge*) pueden mostrar falsos positivos genéricos, mientras que los antivirus principales (incluido Microsoft Defender) lo reportan limpio. El código fuente completo es público bajo licencia **GPL-3.0**: puedes verificar el hash `SHA-256` publicado en cada Release o compilar el proyecto directamente desde cero.

---

## Arquitectura

<details>
<summary>Ver árbol modular del repositorio (Windows Rust + Android Java)</summary>

```text
GlassPlay/
├── src/                                Edición Windows (Rust nativo)
│   ├── main.rs                         Instancia única, ventana Win32, wnd_proc y loop híbrido VSync/Eco
│   ├── config.rs                       Persistencia JSON, niveles de Tinte/Reactivo/Cristal y autostart
│   ├── palette.rs                      Clustering dual-tono 36×36 en 24 buckets HSL
│   ├── smtc.rs                         Integración WinRT SMTC sin base64
│   ├── tray.rs                         Bandeja del sistema (22 temas, 4 Pills, toggles)
│   ├── ui_layout.rs                    Geometría lógica DIP 2D y hit-testing
│   ├── ui_state.rs                     Máquina de animaciones, morphing y balística FFT
│   ├── win_glass.rs                    Click-through, regiones one-shot, DwmFlush, hotkeys y portapapeles
│   ├── app/                            Controlador principal y arrastre/redimensionado 2D
│   ├── audio/                          Volumen WASAPI por sesión, loopback y FFT Radix-2 1024-pt
│   ├── theme/                          Catálogo de 22 temas (designs.rs, palettes.rs)
│   └── renderer/                       Pipeline GPU D3D11 (HLSL cristal) + DComp + D2D + WIC
│       ├── background/                 Fondos temáticos (classic, os_apps, stylized, gaming, rim)
│       └── progress/                   20 barras temáticas y micro-espectro en vivo
├── assets/                             Banners y diagramas SVG, ícono (.ico/.png/.rgba) y fuentes OFL 1.1
├── Cargo.toml / build.rs               Dependencias puras y recursos incrustados Windows
└── android/                            Edición Android (Java puro, sin Gradle)
    ├── AndroidManifest.xml             v1.7.3 (versionCode 15) y <queries> universales
    ├── build.ps1                       aapt2 -> javac -> d8 -> zipalign -> apksigner
    ├── res/                            Ícono launcher y fuentes OFL 1.1
    └── src/com/frost343/spotifyglass/
        ├── MainActivity.java           Hub de configuración (Ajustes | Temas | Sistema)
        ├── OverlayService.java         Servicio flotante y proxy selectivo de Modo Fantasma
        ├── LiquidGlassOverlayView.java Vista principal sin clipPath GPU
        ├── MediaListenerService.java   Escucha universal MediaSession / NotificationListener
        ├── AppTheme.java / AppPrefs.java / ColorExtractor.java / MediaState.java / OemCompat.java
        ├── media/                      PlayerRegistry y MediaArtExtractor
        ├── overlay/                    Renderizadores modulares (fondos, carátula, barras, controles, chrome)
        └── ui/                         AuroraBackdropView, PillPreviewView y HubUiKit
```

</details>

---

<p align="center">
  <sub>Mantenido por <strong>Frost_343</strong> · Distribuido bajo licencia <a href="LICENSE">GPL-3.0</a> (fuentes pixeladas bajo OFL 1.1)</sub>
</p>
