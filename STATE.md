# STATE.md — GlassPlay

**Última actualización:** 2026-12-28

## Resumen
Widget flotante siempre visible (`always-on-top`) para Spotify en Windows 10/11 **100% nativo en Rust** (`Win32` + `DirectComposition` + `Direct2D 1.1` + `DirectWrite` + `WIC`), sin WebView2 ni navegador embebido. Estética Liquid Glass estilo iOS 26, pill minimalista expandible al pasar el cursor, conexión sin API/login vía Windows SMTC y volumen exclusivo de `Spotify.exe` vía WASAPI.

## Estado actual
- **v2.1.0 Nativo + Animaciones 60 FPS + Sistema de Temas** compilado (`--release`, 0 errores, 0 warnings).
- **Rama `feat/rich-animations` (en desarrollo, mantiene versión `2.1.0`)**: motor de física de resortes (`Spring` sub-stepped `<= 8ms`) con morphing asimétrico estilo Dynamic Island y squash-stretch acotado al swapchain; crossfade + zoom bloom de carátula y deslizamiento cinético de pista; óptica Liquid Glass viva (aurora Lissajous reactiva al pulso/beat, cáustica interna, dispersión prismática al cursor y onda expansiva al cambiar de tema); efectos ambientales animados a medida en los **20 `BgStyle`** (engranajes engranados en *Clockwork*, estrellas/orbe/cometas en *Astral*, ascuas y radar en *Mythic*/*Tactical*, burbujas en *Aero*, XP pixels en *Voxel*, etc.); y micro-interacciones detalladas (ondas de toque `Ripple`, morph geométrico `Play↔Pause`, rotación analítica de pin/engranaje, retroceso en prev/next, check de copiado, pestaña deslizante con resorte en Opciones, toast elástico y burbujas de vista previa al arrastrar sliders). Mantiene `0%` CPU en pausa/reposo y cero `SetWindowPos`/`ResizeBuffers` por frame.
- **21 temas con diseño arquitectónico propio** (`src/theme.rs` + `src/renderer.rs`): **Oscuro**, **Claro**, **Vinyl**, **Nord**, **Mocha**, **Tokyo**, **Sunset**, **OLED**, **Pulse**, **Vintage**, **Aero**, **Chat**, **Crimson**, **Clockwork**, **Hazard**, **Astral** (barra de progreso como tren espacial con vagones iluminados), **Lounge**, **Voxel** (fuente pixelada OFL 1.1), **Tactical**, **Prism** (HUD cielo-blanco con cristal facetado) y **Mythic** (MLBB *Mythical Glory*: obsidiana-violeta + oro `#FFB830` + carmesí-magenta `#E83880`, marcador 5v5 + crest alado, minimapa cuadrado recto con Lord/Turtle/buffs/torretas, 5 estrellas de rango, rueda de habilidades curva, orbe verde Ult lista, insignia Lv. 15 y barra violeta→carmesí→oro con alas). Seleccionables desde la pestaña **Temas** dentro de **Opciones** (`SETTINGS_H = 406`) y desde el submenú **Tema** de la bandeja.
- **Animaciones smooth nativas sin stutter incluso en batería**:
  - **Cero `SetWindowPos`/`ResizeBuffers` por frame**: al expandir se agranda la superficie DirectComposition **una sola vez**, el cristal anima su `glass_rect()` centrado dentro del swapchain transparente (con `WM_NCHITTEST` `HTTRANSPARENT` en el margen invisible), y al colapsar se encoge **una sola vez** al terminar la animación.
  - **Loop híbrido VSync con botón `Alto FPS` (`config.json` -> `high_fps`, activo por defecto)**: disponible en fila 2 de **Opciones** y en la bandeja del sistema (**Alto FPS (VSync)**). Con **Alto FPS ON**, las transiciones activas (`morph`, `hover`, `drag`, `toast`, `fade` de color), el audio reactivo y toda reproducción expandida (**Card**/**Opciones**, incluyendo el tren de **Astral** y la onda de **Pulse**) corren con `Present(1)` (VSync hardware a 60/120/144 Hz), mientras **Pill** pasiva baja a `30 FPS` (`33ms`). Con **Alto FPS OFF (Eco FPS)**, el loop VSync se apaga por completo y la reproducción baja a `66ms` (~`15 FPS`, `50ms` con audio reactivo, `33ms` solo durante morph/arrastre). En pausa siempre se bloquea en `GetMessageW` (`~0%` CPU).
  - Carátula como **elemento compartido** (círculo giratorio ↔ squircle), filas escalonadas (`t1`, `t2`, `t3`), panel de opciones deslizante (`ts`), micro-springs en botones/chips/sliders, reflejo en borde (`glint_alpha`), barrido diagonal y slide vertical en toasts.
- **Consumo real medido (vs v1.1.0 WebView2)**:
  - Procesos: **7 → 1** (`0` procesos `msedgewebview2.exe`).
  - RAM Working Set: **589.5 MB → 63.4 MB** (-89.2%).
  - Memoria privada: **337.0 MB → 33.7 MB** (-90.0%).
  - CPU (reproduciendo en reposo): **8.31% → 1.17%** (-85.9%; `0.0%` en pausa).
  - Hilos / Handles: **143 → 16** hilos / **3,471 → 386** handles.
  - Ejecutable en disco: **1.20 MB → 0.69 MB** (-42.5%).
- **Ecualizador y VU meter reactivos al audio real de `Spotify.exe`** (`IAudioMeterInformation` vía WASAPI): lectura estéreo L/R sin locks (`AudioPeaks` con `AtomicU32`) a 60 Hz, suavizado balístico (ataque rápido / caída natural + detección de transientes) conectado a todos los estilos de ecualizador, el VU meter de *Vintage* y la amplitud de onda de *Pulse*, sincronizado con VSync hardware (60/120/144 FPS).
- **3 tamaños de Pill (`PillSize`)** inspirados en móvil: **Nano** (`190×38`, una línea), **Mini** (`224×44`) y **Normal** (`256×52`), con chip interactivo (`Pill: ...`) en Opciones y submenú **Tamaño Pill** en la bandeja del sistema, persistidos en `config.json`.
- **Arrastre inteligente con recolección a Pill (solo PC)**: al arrastrar desde `DragArea` (`SetCapture` + umbral de `4px`, sin loop modal bloqueante), si la ventana está expandida (`Card` u `Opciones`) se recoge suavemente a **Pill** bajo el cursor con deslizamiento amortiguado VSync, `clamp_visible_to_virtual_screen` (permite pegar la Pill visible al borde del monitor incluso con márgenes transparentes), cooldown de `350ms` para no reabrirse al soltar, restauración automática si `pinned_expanded` está activo y guardado único de posición en `config.json`.
- **100% de funciones mantenidas**: tinte dual-tono de carátula (12 buckets HSL), `Cristal` (`10%–95%`), `Blur fondo`, `Tinte carátula`, `Cristal claro`, `Fijar pos.`, `Auto-ocultar`, `Modo Juego` (`Ctrl+Alt+G`), mostrar/ocultar global (`Ctrl+Alt+S`), `Inicio Windows`, rueda de volumen (`±5%`), clic central Play/Pausa, clic en título para copiar `"Canción — Artista"`, toasts HUD, marquee en títulos largos, marca de agua `Frost_343 · v2.1.0` visible solo en opciones e ícono Liquid Glass embebido.

## Decisiones clave
- **Cero WebView2**: `tao`, `wry`, `base64` y `assets/ui.html` eliminados; el renderizado GPU vive en `src/renderer.rs` sobre `IDCompositionDevice` + `DXGI_SWAP_EFFECT_FLIP_SEQUENTIAL` con `WS_EX_NOREDIRECTIONBITMAP`.
- **Pinceles cacheados y timer adaptativo**: se reutilizan `solid_brush` / `icon_brush` con `SetColor` sin asignaciones COM por frame, y `TIMER_ANIM` cambia entre `16ms` (interacción/toast/sweep), `50ms` (reproducción pasiva) y apagado (pausa/inactivo).
- **Seguridad ante reentrancia Win32**: `WM_MOVE`/`WM_EXITSIZEMOVE`/`WM_DPICHANGED` usan `try_borrow_mut()` porque `SetWindowPos` invoca `WM_MOVE` de forma síncrona al redimensionar desde `TIMER_HOVER_ENTER`/`LEAVE`.
- **Datos persistentes e instancia única**: `%APPDATA%\GlassPlay\config.json` (con migración automática desde `%APPDATA%\SpotifyGlass\config.json`), ejecutable `target\release\glassplay.exe`, autoarranque en `HKCU\Software\Microsoft\Windows\CurrentVersion\Run\GlassPlay` (limpia entrada heredada `SpotifyGlass`) y bloqueo de instancia única vía mutex `Local\GlassPlay_Frost343_SingleInstance` (una segunda ejecución sale con código `0` y restaura/avisa a la instancia activa con `WM_APP_SHOW_EXISTING`).

## Archivos clave
- `Cargo.toml` / `build.rs`: dependencias puras (`windows`, `tray-icon`, `serde`) e incrustación de `assets/icon.ico` + metadatos `Frost_343` / `v2.1.0`.
- `src/main.rs`: ventana nativa Win32, loop `GetMessageW`, timers, bandeja del sistema, atajos globales e interacciones.
- `src/theme.rs`: enum `ThemeId`, paletas `ThemePalette` y geometría/diseño `ThemeDesign` (`BgStyle`, `ArtStyle`, `ButtonStyle`, `ProgressStyle`, `EqStyle`).
- `src/renderer.rs`: pipeline GPU Direct3D11 + DirectComposition + Direct2D + DirectWrite + WIC (decodificación nativa de carátulas).
- `src/ui_layout.rs`: geometría lógica DIP, hit-testing, estado de animación y clustering dual-tono HSL.
- `src/win_glass.rs`: estilos `WS_EX_TOOLWINDOW`, `TOPMOST`, `WS_EX_TRANSPARENT`, Acrylic (`SetWindowCompositionAttribute`), portapapeles UTF-16 y hotkeys globales.
- `src/smtc.rs`: integración WinRT SMTC (bytes crudos de carátula sin base64).
- `src/audio.rs`: volumen y silencio exclusivo del proceso `Spotify.exe` vía WASAPI.
- `src/config.rs`: persistencia JSON y registro de inicio automático en Windows.

## Próximos pasos
1. Opcional: validar visualmente el modo **Blur fondo** activado si el usuario alterna ese chip en Windows 11 24H2 (ya que `WS_EX_NOREDIRECTIONBITMAP` puede comportarse distinto con `ACCENT_ENABLE_ACRYLICBLURBEHIND`).
