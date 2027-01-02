# STATE.md — GlassPlay Android (Edición Gaming Multi-Marca)

**Última actualización:** 2027-01-02

## Resumen
Versión móvil nativa y ultraligera de GlassPlay para Android 8.0–15 (`minSdk 26`, `targetSdk 34`), compilada sin Gradle ni WebView (`aapt2` + `javac --release 11` + `d8` + `zipalign` + `apksigner`). Diseñada para ocupar lo mínimo en juegos a pantalla completa y funcionar de forma fiable en múltiples marcas Android.

## Estado actual
- **v1.9.0 compilada y firmada (v2 + v3)**: `dist\GlassPlay-v1.9.0.apk` (`versionCode 18`; mantiene `package="com.frost343.spotifyglass"` y `build\frost343.jks`).
- **Port de novedades de escritorio PC `v2.11.0`–`v2.18.11` (sin editor de personalización, sin Cristal FX ni efectos reactivos de fondo)**:
  - **4 nuevos temas (22 → 26 temas totales)**:
    - **`Teto` (`id = 22`, Kasane Teto)**: fondo `CHIMERA_STAGE` (terciopelo borgoña/latón SynthV, costuras doradas, placa doble con esquinas de latón, badge `0401` + **mini baguette**, dock con remaches de latón), carátula `TWIN_DRILLS` (coletas taladro de cono invertido 5 anillos con boca hueca + ahoge + audífonos UTAU en encuadre lateral `|[Carátula]|`), botones `TETO_DRILL` (medallón de latón), barra `UTAU_WAVE` (espiral + cabezal taladro en Card y Pill) y EQ `TETO_DRILLS`.
    - **`Neru` (`id = 23`, Akita Neru)**: fondo `NERU_PHONE` (chasis Keitai 2007 amarillo/grafito, barra de señal + `MAIL` + batería 3 celdas, scanlines LCD, placa LCD retroiluminada + `BEEP` + **mini teléfono Keitai**, bandeja teclado), carátula `SIDE_PONYTAIL` (coleta lateral izquierda + broche + LED), botones `NERU_KEY` (D-Pad OK + teclas biseladas), barra `NERU_BEEP` (18 celdas LCD discretas en Card y Pill) y EQ `NERU_SIGNAL`.
    - **`Vergil` (`id = 24`, DMC 5)**: fondo `YAMATO_RIFT` (abrigo medianoche `#080C16` + cian Yamato `#4CC9FF` + violeta SDT `#9F72FF` + oro tsuba, grieta dimensional + 4 fragmentos cristalinos, lomo katana con *habaki/tsuba*, placa lacada con emblema `V` + medidor **Concentration** de 3 niveles inclinados `///`, espada Mirage en reposo, dock *Saya* con trenzado *tsuka-ito* + mini Yamato), carátula `YAMATO_SLASH`, botones `YAMATO_HILT` (*Tsuba* con ranuras *hitsu-ana*), barra `JUDGMENT_CUT` (hoja desenfundada + *hamon* + estrella `✦`) y EQ `MIRAGE_BLADES`.
    - **`Dante` (`id = 25`, DMC 5 rediseñado)**: fondo `REBELLION_HELL` (cuero borgoña `#1C090C` + carmesí `#E8223A` + magma `#FF9224` + gunmetal/marfil, costuras góticas, lomo DSD con guarda, fisura de magma, placa remachada con insignia **`SSS`** de alto contraste y dock con pistolas **Ebony & Ivory**), carátula `DEVIL_CREST` (cuernos SDT + garras), botones `DEVIL_TRIGGER` (medallón DSD), barra `STYLE_GAUGE` (espina flameante + diamante alado) y EQ `HELLFIRE_BARS`.
  - **Mejora en `Miku` + márgenes seguros de títulos**: añadido **mini puerro (*negi*)** en la esquina inferior derecha de la placa de Miku y márgenes derechos/izquierdos dedicados en `OverlayChromeRenderer` para que ningún título/artista se superponga con `SSS`, `V`/Concentration, `01`/puerro, `0401`/baguette, `BEEP`/Keitai ni estrellas/LEDs.
  - **Motor perceptual OKLab/OKLCH de tinte de carátulas (`ColorExtractor.java` + `OverlayRenderContext.java`)**: muestreo `48×48` con saliencia de contraste local, histograma circular OKLCH de 36 bins suavizado + K-Means ponderado de 4 iteraciones, extracción de rol `ambient` + detección acromática B&N, corrección de doble oscurecimiento en `effBaseRgb()` y restauración inmediata de paleta de carátula al activar `Tinte` tras cambiar de tema.
  - **Captura fiable de carátulas (`MediaListenerService.java`)**: huella rápida de 16 píxeles por carátula (`computeArtFingerprint`) + ventana de verificación post-cambio (`3.2 s`, reintentos a `750 ms` y `1400 ms`) y re-verificación en `onMetadataChanged` / `onNotificationPosted` para reemplazar carátulas viejas cuando Spotify/YT Music actualiza la portada tarde.
  - **Nuevo icono Liquid Glass (`res/drawable/ic_launcher.png`)**: actualizado a `256×256` desde el nuevo diseño `assets/icon.png`.
  - **Arquitectura modular limpia**: nuevos `BgVocaloidRenderer.java` y `BgDmc5Renderer.java` renderizando toda la decoración en la caché estática `bgCacheBitmap` (0 costo GPU/CPU por frame, 0 `clipPath`, 0 asignaciones por frame).

## Decisiones clave
- **Cero dependencias externas**: `javac --release 11` compatible con JDK 25 + `d8 --min-api 26`.
- **Exclusiones intencionales en móvil**: sin Editor de personalización de temas, sin `Cristal FX` óptico, y sin efectos reactivos de audio en los fondos (mantiene mínimo consumo de RAM, batería y 0 jank en juegos).
- **Cero `clipPath` / cero asignaciones por frame en `onDraw`**: `BitmapShader` + `Matrix` cacheados para carátulas, `drawRoundRect` analítico para rim/sheen, `bgCacheBitmap` offscreen para fondos arquitectónicos, y sombra de texto 1-pass sin `setShadowLayer`.
- **Sin `startForeground()`**: cero notificación propia; estabilidad mediante `MediaListenerService` + exclusión de batería.
- **Sin secretos en repo**: keystore local de desarrollo en `build\frost343.jks`.

## Archivos clave
- `AndroidManifest.xml`: v1.9.0 (`versionCode 18`), `stopWithTask="false"` en `OverlayService`, `<queries>` universales y gestores OEM.
- `build.ps1`: compilación, alineación, firma y verificación de `dist\GlassPlay-v1.9.0.apk`.
- `src/com/frost343/spotifyglass/`: `MainActivity.java` (pestañas `Ajustes | Temas | Sistema`, grilla dinámica de 26 temas), `OverlayService.java`, `MediaListenerService.java` (huella de carátula + verificación tardía), `LiquidGlassOverlayView.java`, `AppPrefs.java`, `AppTheme.java` (26 temas), `ColorExtractor.java` (extractor perceptual OKLab/OKLCH multi-rol), `MediaState.java` (incluye `ambient` e `isAchromatic`), `OemCompat.java`.
- `src/com/frost343/spotifyglass/media/`: `PlayerRegistry.java`, `MediaArtExtractor.java`.
- `src/com/frost343/spotifyglass/overlay/`: `OverlayRenderContext.java` (`Frost_343 · v1.9.0`), `OverlayDrawUtils.java`, `OverlayShaderCache.java`, `OverlayBackgroundRenderer.java`, `BgClassicRenderer.java`, `BgStylizedRenderer.java`, `BgGamingRenderer.java`, `BgVocaloidRenderer.java` (Miku + puerro, Teto + baguette, Neru + Keitai), `BgDmc5Renderer.java` (Vergil + Concentration + Yamato, Dante + SSS + Ebony & Ivory), `OverlayProgressRenderer.java`, `OverlayWarpProgressRenderer.java`, `OverlayArtworkRenderer.java`, `OverlayControlsRenderer.java`, `OverlayChromeRenderer.java`.
- `src/com/frost343/spotifyglass/ui/`: `AuroraBackdropView.java`, `PillPreviewView.java`, `HubUiKit.java`.

## Próximos pasos
1. Instalar `android\dist\GlassPlay-v1.9.0.apk` en dispositivo Android y verificar visualmente los 4 temas nuevos (`Teto`, `Neru`, `Vergil`, `Dante`), el puerro de `Miku`, el tinte OKLab y el nuevo icono de la app.
