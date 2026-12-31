# STATE.md — GlassPlay Android (Edición Gaming Multi-Marca)

**Última actualización:** 2026-12-31

## Resumen
Versión móvil nativa y ultraligera de GlassPlay para Android 8.0–15 (`minSdk 26`, `targetSdk 34`), compilada sin Gradle ni WebView (`aapt2` + `javac --release 11` + `d8` + `zipalign` + `apksigner`). Diseñada para ocupar lo mínimo en juegos a pantalla completa y funcionar de forma fiable en múltiples marcas Android.

## Estado actual
- **v1.7.3 compilada y firmada (v2 + v3)**: `dist\GlassPlay-v1.7.3.apk` (`versionCode 15`; mantiene `package="com.frost343.spotifyglass"` y `build\frost343.jks`).
- **Botón de modo Fantasma mejorado junto a Ajustes en la Card (`v1.7.3`)**:
  - Silueta clásica de fantasma (domo + falda ondulada de 3 picos + relleno sutil + 2 ojos) en `OverlayControlsRenderer` para que se reconozca de inmediato junto al engranaje (`S`), área táctil ampliada `±2dp` en `LiquidGlassOverlayView.hitTest` y toast `"Fantasma ON" / "Fantasma OFF"` en `OverlayService.onToggleGhostMode()`.
- **Micro-optimizaciones GPU/CPU aplicadas (`v1.7.2`)**:
  - **Sombra de texto sin blur (`OverlayChromeRenderer`)**: reemplazado `TextPaint.setShadowLayer` (pase gaussiano en Mali durante marquee) por sombra nítida 1-pass (`rgba(0,0,0,0.48f)`, `+0.75dp` Y) en Pill y Card.
  - **Cero `clipPath` / `StencilAttachment` por frame**: carátula dibujada con `BitmapShader` + `Matrix` cacheados (`OverlayArtworkRenderer`) con `drawOval`/`drawRoundRect`/`drawRect` (incluido sheen y borde), rim/bevel/sheen analíticos con `drawRoundRect` (`OverlayBackgroundRenderer`), engranajes de `Clockwork` contenidos dentro de las esquinas, cinta `Hazard` recortada con `clipRect` rectangular (sin stencil), y eliminado `canvas.clipPath` en `LiquidGlassOverlayView.onDraw`.
  - **`auto_start` limpio (`MainActivity.onCreate`)**: si `auto_start=true` y tiene permiso de superposición, inicia `OverlayService` (si no corre) y siempre cierra la ventana (`closeWindowKeepWidget()`).
- **Medición parcial tras instalar `v1.7.2` por ADB (pendiente re-medir en reproducción Solo Widget)**:
  - Con `MainActivity` en memoria (`ViewRootImpl: 1`, `visibility=8`, **sin** `OverlayService` aún porque MIUI mostró `SpecialPermissionInterceptActivity` y falta reactivar `MediaListenerService` tras cambiar `userId` de `10322` → `10323`): `38.3 MB` TOTAL PSS, `GL mtrack: 4.8 MB`, `0` entradas `StencilAttachment` en `GPU Caches`, `2.34 MB` GPU total.
  - Referencia previa **`v1.7.1`** con **Spotify reproduciendo en Solo Widget (`state=3`)**: `51.2 MB` TOTAL PSS, `GL mtrack: 14.4 MB`, `42.8%` de 1 núcleo CPU (`RenderThread 28.1%`, UI `15.6%`), `0.00%` jank legacy (`0/188`), GPU p50 `12ms` / p99 `14ms` (`5ms` sin marquee).
- **Port completo de novedades de escritorio v2.7–v2.9.4 (sin reactivo de audio)**:
  - **Nuevo tema `Miku` (22 temas totales, `AppTheme.MIKU = 21`)**: paleta Hatsune Miku `#39C5BB` + `#E12885` sobre escenario `#0E121C`, focos de concierto + cuadrícula piano-roll + onda synth animada + destellos `✦` + insignia LED `01` + dock con teclas piano-roll, **coletas turquesa de 3 mechones** con balanceo suave y broches magenta angulados `±34°` visibles en **Card y las 4 Pills** (sin superponerse con placa/barra/bordes), barra de progreso `VOCALOID_PITCH` (DAW + notas MIDI + playhead estrella), botón Play orbe con 2 nodos orbitales y ecualizador `MIKU_BARS` de 5 barras con picos magenta.
  - **4 tamaños de Pill (`Nano 108×24`, `Mini 126×28`, `Normal 154×32`, `Grande 192×32`) + botones inline en TODAS las Pills + mini barra de progreso temática en TODAS las Pills**: controles **Play/Pausa y Siguiente** clickeables directos (sin retraso ni expandir Card) escalados para las 4 Pills, más mini barra de progreso inferior adaptada a los 20 `ProgressStyle` (y vista previa viva actualizada en `PillPreviewView`).
  - **Modo Fantasma selectivo en Pill (`OverlayService.java`)**: cuando Fantasma está activo en modo Pill con botones inline y música conectada, una ventana proxy transparente milimétrica sobre `[Play/Pausa, Siguiente]` permite pulsar únicamente esos dos botones mientras el resto de la Pill mantiene `FLAG_NOT_TOUCHABLE` 100% passthrough al juego.
  - **Tinte de carátula v2 + retintado completo de tema (`ColorExtractor.java` + `OverlayRenderContext.java`)**: muestreo 36×36 ponderado al centro en 24 buckets HSL (15°), síntesis secundaria armónica `+38°`, `adaptForSurface(color, isLight)` y 4 niveles (`OFF / Sutil / Medio / Vivo`) que retintan por completo base, sliders, bordes, divisores, placas y detalles de todos los temas (conservando colores originales al 100% en `OFF`).
  - **Bordes más redondeados y pulido de `Clockwork` & `Hazard`**: radios suavizados en todos los temas (manteniendo `Voxel` pixelado y `Tokyo`/`Tactical` nítidos), engranajes animados engranados y segundero de reloj de bolsillo en `Clockwork`, cinta de precaución deslizante + pernos Phillips + LED `REC` parpadeante + aura naranja en `Hazard`.
  - **Card redimensionable en 2D (ancho, alto y diagonal)**: asa discreta en la esquina inferior derecha de Card/Ajustes (`216..320 × 108..166 dp`, doble toque restablece `234×114 dp`) con placas, docks, controles y cajón de ajustes anclados dinámicamente para no romperse en ninguno de los 22 temas.
  - **Chips de Ajustes ordenados lógicamente**: `Pill: ...` junto a `Botones Pill`, `Tinte: OFF/Sutil/Medio/Vivo` (también como selector de 4 botones en `MainActivity`).
- **Modularización limpia (`media/`, `overlay/`, `ui/`)**: arquitectura sin asignaciones por frame manteniendo `MainActivity`, `OverlayService` y `MediaListenerService` en el paquete raíz.
- **Compatibilidad universal de reproductores (`MediaListenerService` + `PlayerRegistry` + `MediaArtExtractor`)**: Lark Player, Spotify, YT Music, Poweramp, Musicolet, AIMP, VLC y cualquier app `MediaSession`/`MediaStyle`, con switch `Solo apps de música` y cierre limpio `Solo widget` (`finishAndRemoveTask` + exclusión dinámica de Recientes).
- **Soporte multi-marca (`OemCompat.java`)**: accesos OEM para Xiaomi/MIUI/HyperOS, Samsung, OPPO/Realme, OnePlus, Honor, Huawei, Transsion, Vivo/iQOO, Nubia/ZTE, ASUS, Nothing, Motorola, Lenovo, Meizu y AOSP, con Modo Fantasma seguro en Android 12–15, botón `Centrar`, límite superior seguro `minSafeY()` y 3 modos FPS (`Eco` / `Equilibrado` / `Alto`).

## Decisiones clave
- **Cero dependencias externas**: `javac --release 11` compatible con JDK 25 + `d8 --min-api 26`.
- **Sin reactivo de audio en móvil**: excluido intencionalmente en Android (reservado a escritorio Windows).
- **Sin `startForeground()`**: cero notificación propia; estabilidad mediante `MediaListenerService` + exclusión de batería.
- **Sin secretos en repo**: keystore local de desarrollo en `build\frost343.jks`.

## Archivos clave
- `AndroidManifest.xml`: v1.7.3 (`versionCode 15`), `stopWithTask="false"` en `OverlayService`, `<queries>` universales y gestores OEM.
- `build.ps1`: compilación, alineación, firma y verificación de `dist\GlassPlay-v1.7.3.apk`.
- `src/com/frost343/spotifyglass/`: `MainActivity.java` (pestañas `Ajustes | Temas | Sistema`, restablecer tamaño de Card, `auto_start` limpio), `OverlayService.java` (proxy selectivo de botones en Modo Fantasma + apertura de `MainActivity` desde el botón `S`), `MediaListenerService.java`, `LiquidGlassOverlayView.java` (sin `clipPath` GPU en `onDraw`), `AppPrefs.java` (4 tamaños Pill, 4 niveles Tinte, `pillControls`, `cardWidthDp`/`cardHeightDp`), `AppTheme.java` (22 temas incl. `Miku`), `ColorExtractor.java` (24-bucket HSL 36×36 sin asignaciones por frame), `MediaState.java`, `OemCompat.java`.
- `src/com/frost343/spotifyglass/media/`: `PlayerRegistry.java`, `MediaArtExtractor.java`.
- `src/com/frost343/spotifyglass/overlay/`: `OverlayRenderContext.java` (marca `Frost_343 · v1.7.3`, geometría 2D responsiva, caché de acentos y retintado completo), `OverlayDrawUtils.java`, `OverlayShaderCache.java`, `OverlayBackgroundRenderer.java` (rim/bevel/sheen analíticos `drawRoundRect`, engranajes acotados, `clipRect` para Hazard), `BgClassicRenderer.java`, `BgStylizedRenderer.java`, `BgGamingRenderer.java`, `OverlayProgressRenderer.java` (`VOCALOID_PITCH` + mini barras Pill con shader cacheado), `OverlayWarpProgressRenderer.java`, `OverlayArtworkRenderer.java` (`BitmapShader` + `Matrix` cacheados sin `clipPath`, coletas + broches Miku en Card y Pill), `OverlayControlsRenderer.java` (`MIKU_SYNTH` + botones inline Pill + icono clásico de Fantasma), `OverlayChromeRenderer.java` (sombra 1-pass sin `setShadowLayer` blur).
- `src/com/frost343/spotifyglass/ui/`: `AuroraBackdropView.java`, `PillPreviewView.java`, `HubUiKit.java`.

## Próximos pasos
1. Aceptar el permiso de **Acceso multimedia (`MediaListenerService`)** en el diálogo de MIUI (`SpecialPermissionInterceptActivity`), iniciar el widget en modo **Solo widget** con Spotify reproduciendo y correr el benchmark comparativo real de `v1.7.2` vs `v1.7.1` (`PSS`, `GL mtrack`, `CPU`, `GPU p50/p99` y `StencilAttachment`).
