# GlassPlay — Edición Android (`v1.1.0`)

Widget flotante minimalista con estilo Liquid Glass diseñado para no estorbar en juegos a pantalla completa. Usa `MediaSessionManager` y `NotificationListenerService` para leer y controlar la música sin login ni API keys.

## Modos y tamaños

- **Pestaña lateral (`10 × 44 dp`)**: se pliega al arrastrar al borde izquierdo o derecho.
- **Mini Pill**: `Nano` (`108 × 24 dp`), `Mini` (`126 × 28 dp`, defecto) y `Normal` (`154 × 32 dp`).
- **Tarjeta compacta (`234 × 114 dp`)**: controles centrados (`Anterior`, `Play/Pausa`, `Siguiente`), barra de progreso interactiva y volumen multimedia (`STREAM_MUSIC`).
- **Panel de ajustes (`234 × 365 dp`)**: opacidad (`10%–95%`), cuadrícula 3×3 (`Pill`, `Tinte`, `Claro`, `Borde`, `Fijar pos.`, `Auto-ocultar`, `Fantasma`, `FPS`, `Ocultar`), selector de **21 temas** y marca `Frost_343 · v1.1.0`.

## Gestos y utilidades

- **Doble tap en la pill**: Play / Pausa instantáneo sin expandir.
- **Arrastrar al borde**: pliega a pestaña lateral.
- **Botón `Centrar`**: devuelve la Pill al centro superior debajo de la barra de notificaciones (con límite seguro para evitar que quede atrapada allí).
- **Modo Fantasma (`FLAG_NOT_TOUCHABLE`)**: los toques atraviesan el widget hacia el juego, ajustando automáticamente la opacidad segura en Android 12–15.
- **Control de FPS**: tres modos persistentes (**Eco**, **Equilibrado**, **Alto**).
- **Sin notificación persistente propia** y con posiciones guardadas por separado para orientación vertical y horizontal.

## Compatibilidad (Android 8–15)

- Detección de fabricante con accesos directos para ajustes de batería y ventanas en segundo plano.
- Soporte para pantallas con recorte (`DisplayCutout`) y cambios de orientación.
- Guía integrada para ajustes restringidos en Android 13–15 y batería sin restricciones.

## Compilación e instalación

```powershell
powershell -ExecutionPolicy Bypass -File build.ps1
adb install -r dist\GlassPlay-v1.1.0.apk
```

## Permisos

- **Superponer sobre otras apps** (`SYSTEM_ALERT_WINDOW`)
- **Acceso multimedia / notificaciones** (`BIND_NOTIFICATION_LISTENER_SERVICE`)
