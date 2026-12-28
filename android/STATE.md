# STATE.md — GlassPlay Android (Edición Gaming Multi-Marca)

**Última actualización:** 2026-12-28

## Resumen
Versión móvil nativa y ultraligera de GlassPlay para Android 8.0–15 (`minSdk 26`, `targetSdk 34`), compilada sin Gradle ni WebView (`aapt2` + `javac --release 11` + `d8` + `zipalign` + `apksigner`). Diseñada para ocupar lo mínimo en juegos a pantalla completa y funcionar de forma fiable en múltiples marcas Android.

## Estado actual
- **v1.1.0 compilada y firmada (v2 + v3)**: `dist\GlassPlay-v1.1.0.apk` (mantiene `package="com.frost343.spotifyglass"` y `build\frost343.jks` para actualizar sin desinstalar).
- **Rama `feat/rich-animations` (en desarrollo, mantiene `versionCode 4` / `v1.1.0`)**: overlay (`LiquidGlassOverlayView.java`) actualizado con resortes (`SpringVal`) para expansión Dynamic Island y feedback táctil, pool de ondas `Ripple`, crossfade + zoom bloom de carátula y slide cinético de pista, morph geométrico `Play↔Pause`, engranaje rotativo, kicks en prev/next, brillo Fresnel reactivo al tacto, cáustica/onda de cambio de tema, burbujas de vista previa al arrastrar sliders y efectos ambientales animados en los **20 `BgStyle`** sin asignaciones de shaders ni arrays por frame (engranajes y destellos extraídos a helpers; barrido `cachedSheenShader` recortado a `clipPath`). Control Hub (`MainActivity.java`) animado con indicador de pestañas deslizante, transición crossfade entre tabs, rebote táctil (`attachSpringTouch`) en botones/tiles/banner, switches con `OvershootInterpolator`, pulso en `statusPill`, `AuroraBackdropView` vivo con orbes unitarios Lissajous + motas y `PillPreviewView` animado (EQ vivo, anillo rotativo, sheen diagonal, partículas por tema y morph de tamaño). Todo detenido automáticamente en `onPause`/`onStop`/`onDetachedFromWindow` y cuando el overlay está en pausa/reposo (`0%` CPU inactivo).
- **Marquee ping-pong fluido (`drawMarqueeText`)**: cuando el título (en Pill o Card) o el artista excede el ancho disponible, se desplaza suavemente de un lado al otro con pausa en los extremos (~30 FPS adaptativos; 0 coste si cabe completo).
- **Sistema de 21 temas con diseño arquitectónico propio (`AppTheme.java` + `LiquidGlassOverlayView.java`)**: **Oscuro**, **Claro**, **Vinyl**, **Nord**, **Mocha**, **Tokyo**, **Sunset**, **OLED**, **Pulse**, **Vintage**, **Aero**, **Chat**, **Crimson**, **Clockwork**, **Hazard**, **Astral** (barra de progreso como tren espacial con vagones iluminados), **Lounge**, **Voxel** (fuente pixelada OFL 1.1), **Tactical**, **Prism** (HUD cielo-blanco con cristal facetado) y **Mythic** (MLBB *Mythical Glory*: obsidiana-violeta + oro `#FFB830` + carmesí-magenta `#E83880`, marcador 5v5 + crest alado, minimapa cuadrado recto con Lord/Turtle/buffs/torretas, 5 estrellas de rango, rueda de habilidades curva, orbe verde Ult lista, insignia Lv. 15 y barra violeta→carmesí→oro con alas).
- **Detección robusta de carátulas (`MediaListenerService.java`)**: fallback en 3 niveles (`MediaMetadata` bitmap → `content://` / `file://` URI vía `ContentResolver` → `Notification.getLargeIcon()` / `getActiveNotifications()`) + reintentos automáticos (`350ms` / `1000ms`) cuando Spotify entrega la carátula de forma asíncrona tras cambiar de canción.
- **Soporte multi-marca (`OemCompat.java`)**:
  - Detección automática y accesos directos nativos para **Xiaomi/Redmi/POCO (MIUI/HyperOS)**, **Samsung (One UI)**, **OPPO/Realme (ColorOS/Realme UI)**, **OnePlus (OxygenOS)**, **Huawei/Honor (EMUI/MagicOS)**, **Vivo/iQOO (FuntouchOS/OriginOS)**, **Motorola** y **Pixel/AOSP**.
  - `<queries>` en `AndroidManifest.xml` para visibilidad de gestores OEM en Android 11+.
  - Tarjeta en `MainActivity` con estado en vivo de **Batería sin restricciones**, acceso OEM específico y guía de **Ajustes restringidos** en Android 13+.
  - **Modo Fantasma seguro Android 12–15**: limita `lp.alpha` con `InputManager.getMaximumObscuringOpacityForTouch()` para garantizar passthrough de toques al juego.
  - **Botón `Centrar` + límite superior seguro (`OverlayService.java` + `MainActivity.java`)**: nuevo botón **Centrar** en la tarjeta Hero junto a **Modo Fantasma** que coloca la Pill en el centro superior justo debajo de la barra de notificaciones/estado (`ACTION_CENTER`), y `clampParams()` ahora aplica `minSafeY()` (máximo entre `status_bar_height`, `DisplayCutout`, `WindowInsets.Type.statusBars()` y `32dp` + `6dp` de margen en vertical) para que la Pill nunca vuelva a quedar atrapada en la barra de estado al arrastrar, redimensionar o restaurar coordenadas antiguas.
- **Cero notificación persistente de la app** + botón 1-tap para silenciar el aviso del sistema Android.
- **Conexión directa a `MediaSessionManager`**: `MediaListenerService.ensureAttached(ctx)` + `requestRebind()` + fallback de carátula `METADATA_KEY_DISPLAY_ICON`.
- **Optimizaciones v1.1.0 (`LiquidGlassOverlayView.java` + `AppPrefs.java` + `MainActivity.java`)**: caché offscreen (`bgCacheBitmap`) del fondo estático de los 20 temas, shaders `WARP_TRAIL` sin reconstrucción por `shimmer` (modulación por `Paint.setAlpha`), `stepColor()` garantizando convergencia de color en `ticker`, `edgeRadii` reutilizable y selector persistente de **3 modos FPS** (tarjeta **Tasa de fotogramas** en `MainActivity` + chip `FPS: Eco/Equil./Alto` en la cuadrícula 3×3 del overlay): **Eco** (`12/7/3 fps`), **Equilibrado** (`30/22/20/4 fps`, defecto) y **Alto** (`60/45/30/5 fps`).
- **Consumo medido en vivo por ADB (Redmi Note 10S, Spotify reproduciendo, `MainActivity` + `OverlayService` activos)**: `44.8 MB` TOTAL PSS (`GL mtrack: 7.9 MB`, `Native Heap: 16.7 MB`, `Dalvik Alloc: 2.7 MB`, `Views: 79`), **0.00% jank** (`0/379` frames, p50 `8ms`, p90 `11ms`, p95 `11ms`, p99 `13ms`, `0` missed Vsync) y **~17–24% de 1 núcleo** (~`2.1–3.4%` del SoC octa-core; delta real 5 s `/proc/stat`: `26.8%` de 1 núcleo). Perfil por hilo (`top -H`): `RenderThread` (`~50%`) + `mali-cmar-backe` (`~11%`) dominan el gasto por `clipPath` en HWUI/Mali y recomposiciones a ~25–30 FPS.

## Decisiones clave
- **Cero dependencias externas**: `javac --release 11` compatible con JDK 25 + `d8 --min-api 26`.
- **Sin `startForeground()`**: cero notificación propia; estabilidad mediante `MediaListenerService` + exclusión de batería.
- **Sin secretos en repo**: keystore local de desarrollo en `build\frost343.jks`.

## Archivos clave
- `AndroidManifest.xml`: v1.1.0 (`versionCode 4`), `<queries>` para Spotify y gestores OEM.
- `build.ps1`: compilación, alineación, firma y verificación de `dist\GlassPlay-v1.1.0.apk`.
- `src/com/frost343/spotifyglass/OemCompat.java`: detección de marca, intents OEM, batería y `getSafeGhostAlpha()`.
- `src/com/frost343/spotifyglass/AppTheme.java`: catálogo de 21 temas con paletas y diseños estructurales (`BgStyle`, `ArtStyle`, `ButtonStyle`, `ProgressStyle`, `EqStyle`).
- `src/com/frost343/spotifyglass/LiquidGlassOverlayView.java`: vista multi-tema GPU con caché de shaders, 4 modos (`CARD_H_DP = 114f`, controles y cápsula de volumen centrados en `cy = 91dp` dentro del dock `74..108dp`), selector 4×6 en ajustes (`SETTINGS_H_DP = 365f`), gestos y marca `Frost_343 · v1.1.0` solo en ajustes.
- `src/com/frost343/spotifyglass/OverlayService.java`: servicio silencioso, `WindowManager`, `DisplayCutout`, orientación y Modo Fantasma Android 12–15.
- `src/com/frost343/spotifyglass/MediaListenerService.java`: escucha de Spotify por eventos (`MediaSessionManager` directo + `requestRebind()`).
- `src/com/frost343/spotifyglass/MainActivity.java`: Control Hub Liquid Glass rediseñado (edge-to-edge, fondo `AuroraBackdropView` dinámico según tema, tarjeta Hero con vista previa en vivo `PillPreviewView` + CTA 1-tap + Modo Fantasma, y 3 pestañas `Control | Temas | Sistema`).

## Próximos pasos
1. Probar `GlassPlay-v1.1.0.apk` en otros dispositivos (Samsung, Motorola, Huawei, OPPO/OnePlus, etc.) o ajustar detalles visuales si se solicita.
