# Spotify Glass — Edición Móvil / Gaming

## Descripción breve

`spotify-glass-android` es un widget flotante estilo Liquid Glass diseñado para ser ultra-pequeño y no estorbar en juegos en pantalla completa horizontal. Utiliza `MediaSessionManager` y `NotificationListenerService` para acceder a la música sin login ni API key de Spotify.

## Modos y tamaños pensados para jugar

- **Pestaña lateral tipo Game Turbo (`10 × 44 dp`)**: se pliega al arrastrar al borde izquierdo o derecho de la pantalla.
- **Mini Pill `Nano` (`108 × 24 dp`)**, **Mini (`126 × 28 dp`, por defecto)** y **Normal (`154 × 32 dp`)**.
- **Tarjeta compacta (`234 × 108 dp`)** con controles (`Anterior`, `Play/Pausa`, `Siguiente`), barra de progreso interactiva y volumen multimedia (`STREAM_MUSIC`).
- **Panel de ajustes (`234 × 216 dp`)** con opacidad (`10%–95%`), `Tinte`, `Claro`, `Borde`, `Fijar pos.`, `Auto-ocultar`, `Fantasma`, `Ocultar` y marca de agua `Frost_343 · v1.1.0` visible solo en ajustes.

## Gestos útiles

- **Doble tap en la pill**: Play / Pausa instantáneo sin expandir.
- **Arrastrar al borde**: pliega a pestaña lateral tipo Game Turbo.
- **Tocar título en tarjeta**: copia `"Canción — Artista"`.
- **Modo Fantasma (`FLAG_NOT_TOUCHABLE`)**: los toques atraviesan el widget hacia el juego; activable desde la tarjeta o desde la app `Spotify Glass`.
- **Cero notificación de la app**: funciona sin notificación persistente propia (y trae acceso directo en la app para silenciar también el aviso del sistema Android *"se muestra sobre otras apps"*).
- **Posición guardada independiente para orientación horizontal y vertical**.

## Compatibilidad multi-marca (Android 8–15)

- Detección automática de marca y accesos directos de configuración en la app para **Xiaomi / Redmi / POCO (MIUI / HyperOS)**, **Samsung (One UI)**, **OPPO / Realme (ColorOS / Realme UI)**, **OnePlus (OxygenOS)**, **Huawei / Honor (EMUI / MagicOS)**, **Vivo / iQOO (FuntouchOS / OriginOS)**, **Motorola** y **Google Pixel / AOSP / otros**.
- **Modo Fantasma compatible con Android 12–15**: ajusta automáticamente la opacidad al límite seguro de `InputManager.getMaximumObscuringOpacityForTouch()` para que los toques atraviesen al juego en todas las marcas.
- **Pantallas con notch, punch-hole y plegables**: respeta `DisplayCutout` y recalcula límites en tiempo real.
- Guía integrada para **Ajustes restringidos** en Android 13–15 (APKs instalados fuera de Play Store) y **Batería sin restricciones**.

## Compilación e instalación

### Compilar APK

```powershell
powershell -ExecutionPolicy Bypass -File build.ps1
```

### Salida

```plaintext
dist\GlassPlay-v1.1.0.apk
```

### Instalar vía ADB (opcional)

```bash
adb install -r dist\GlassPlay-v1.1.0.apk
```

## Permisos en el teléfono

- **Superponer sobre otras apps (`SYSTEM_ALERT_WINDOW`)**.
- **Acceso a notificaciones / multimedia para leer Spotify (`BIND_NOTIFICATION_LISTENER_SERVICE`)**.
