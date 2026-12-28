# GlassPlay v2.1.0

Widget flotante siempre visible (`always-on-top`) para Spotify en Windows 10/11 con estética **Liquid Glass estilo iPhone (iOS 26)**, escrito **100% en Rust nativo** (`Win32` + `DirectComposition` + `Direct2D 1.1` + `DirectWrite` + `WIC`), **sin WebView2 ni navegadores embebidos**.

## Consumo real de recursos (v2.1.0 Nativo vs v1.1.0 WebView2)

| Métrica | v1.1.0 (WebView2) | v2.1.0 (Nativo Direct2D) | Reducción |
|---|---:|---:|---:|
| Procesos | 7 | **1** | **-85.7%** |
| RAM (Working Set) | 589.5 MB | **51.4 MB** | **-91.3%** |
| Memoria privada | 337.0 MB | **21.8 MB** | **-93.5%** |
| CPU (reproduciendo) | 8.31% | **0.65%** | **-92.2%** |
| Hilos / Handles | 143 / 3,471 | **17 / 383** | **-88% / -89%** |
| Ejecutable `.exe` | 1.20 MB | **0.69 MB** | **-42.5%** |

## Características principales

- **Pill minimalista expandible**: carátula, título, artista y ecualizador animado; se expande al pasar el cursor con brillo especular en el borde y entrada limpia.
- **Liquid Glass iOS 26**: opacidad ajustable (`10%–95%`), tinte dual-tono adaptativo extraído de la carátula (12 buckets HSL), modo **Cristal claro** y soporte para **Blur fondo**.
- **Sin login ni API key**: integración directa con Windows Media Control (**SMTC**), compatible con Spotify Free y Premium.
- **Volumen exclusivo de Spotify**: controla solo el proceso `Spotify.exe` vía **WASAPI** (barra deslizante y rueda del mouse `±5%`).
- **Atajos y utilidades**:
  - `Ctrl + Alt + S`: Mostrar / Ocultar globalmente.
  - `Ctrl + Alt + G`: **Modo Juego** (click-through / `WS_EX_TRANSPARENT`).
  - **Clic central**: Play / Pausa instantáneo.
  - **Clic en título**: copia `"Canción — Artista"` al portapapeles.
  - **Fijar posición**, **Auto-ocultar sin Spotify**, **Inicio con Windows** (`HKCU\...\Run`).
- **Marca de agua discreta**: `Frost_343 · v2.1.0` visible solo al abrir el panel de opciones (`⚙️`).
- **Configuración persistente**: `%APPDATA%\SpotifyGlass\config.json`.

## Compilación y ejecución

```powershell
cargo build --release
.\target\release\spotify-glass.exe
```

## Estructura del proyecto

- `src/main.rs`: ventana Win32, loop de eventos, timers adaptativos, bandeja del sistema y hotkeys globales.
- `src/renderer.rs`: renderizador GPU nativo (`Direct3D11` + `DirectComposition` + `Direct2D` + `DirectWrite` + `WIC`).
- `src/ui_layout.rs`: geometría lógica DIP, hit-testing, estado de animaciones y clustering de color HSL.
- `src/win_glass.rs`: utilidades Win32 (`WS_EX_TOOLWINDOW`, `TOPMOST`, Acrylic, click-through, portapapeles, hotkeys).
- `src/smtc.rs`: lectura y control de Spotify vía WinRT SMTC.
- `src/audio.rs`: volumen y silencio exclusivo de `Spotify.exe` vía WASAPI.
- `src/config.rs`: persistencia JSON e inicio automático con Windows.
- `assets/icon.ico`, `assets/icon.png`, `assets/tray_icon.rgba`: ícono Liquid Glass multi-resolución.
- `build.rs`: incrustación de ícono y metadatos de versión en el ejecutable.
