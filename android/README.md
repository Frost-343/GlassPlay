# GlassPlay — Edición Android (`v1.7.3`)

<p>
  <img src="https://img.shields.io/badge/Android-v1.7.3-0b101b?style=flat-square&labelColor=0284c7" alt="Android v1.7.3" />
  <img src="https://img.shields.io/badge/SDK-8.0%20--%2015-0b101b?style=flat-square&labelColor=059669" alt="Android 8.0 a 15" />
  <img src="https://img.shields.io/badge/Temas-22-0b101b?style=flat-square&labelColor=0d9488" alt="22 Temas" />
  <img src="https://img.shields.io/badge/APK-~225%20KB-0b101b?style=flat-square&labelColor=334155" alt="APK ~225 KB" />
</p>

> Edición móvil nativa y ultraligera de **GlassPlay** para Android 8.0–15 (`minSdk 26`, `targetSdk 34`), compilada sin Gradle ni WebView (`aapt2` + `javac --release 11` + `d8` + `zipalign` + `apksigner`). Diseñada para ocupar lo mínimo en juegos a pantalla completa con compatibilidad universal de reproductores.

---

## Modos y tamaños

| Modo | Dimensiones | Detalles |
| :--- | :--- | :--- |
| **Pestaña lateral** | `10 × 44 dp` | Se pliega automáticamente al arrastrar la Pill a cualquier borde lateral. |
| **Pill (4 tamaños)** | `Nano` (`108×24`), `Mini` (`126×28`), `Normal` (`154×32`), `Grande` (`192×32` dp) | Todos incluyen **botones inline** (`Play/Pausa` y `Siguiente`) opcionales y **mini barra de progreso temática** en vivo. |
| **Card redimensionable 2D** | `216–320 × 108–166 dp` (defecto `234×114 dp`) | Asa discreta inferior derecha (doble toque restablece el tamaño base), controles centrados, barra interactiva, volumen `STREAM_MUSIC` y botón dedicado de **Modo Fantasma**. |
| **Hub y panel de ajustes** | Pestañas `Ajustes` · `Temas` · `Sistema` | Opacidad real (`10%–95%`), selector de **22 temas** (incluyendo **Miku**), **Tinte v2** (`OFF / Sutil / Medio / Vivo`) y vista previa viva de la Pill. |

---

## Gestos, rendimiento y compatibilidad

- **Doble toque en la Pill:** Play / Pausa instantáneo sin expandir la tarjeta.
- **Modo Fantasma selectivo (`FLAG_NOT_TOUCHABLE`):** los toques atraviesan el widget hacia el juego con opacidad segura en Android 12–15; con botones inline activos en la Pill, una ventana proxy transparente mantiene únicamente `Play/Pausa` y `Siguiente` pulsables.
- **Pipeline GPU sin stencil:** renderizado con `BitmapShader` y sombras de 1 pasada (`0` `clipPath` / `StencilAttachment` por frame, `0.00%` jank y `0%` CPU en pausa).
- **Control de FPS:** tres modos persistentes (**Eco**, **Equilibrado**, **Alto**).
- **Botón `Centrar`:** devuelve la Pill al centro superior debajo de la barra de estado con límite seguro anti-atrapamiento.
- **Sin notificación persistente propia** y con posiciones guardadas por separado para orientación vertical y horizontal.
- **Soporte multi-marca (15+ OEM):** accesos directos de batería, autoinicio y ventanas en segundo plano para Xiaomi/MIUI/HyperOS, Samsung, OPPO/Realme, OnePlus, Honor, Huawei, Transsion, Vivo/iQOO, Nubia/ZTE, ASUS, Nothing, Motorola, Lenovo, Meizu y AOSP.

---

## Compilación e instalación

Requiere **JDK 11+** y **Android SDK Build-Tools 35 / Platform 34**.

```powershell
powershell -ExecutionPolicy Bypass -File build.ps1
adb install -r dist\GlassPlay-v1.7.3.apk
```

---

## Permisos

- **Superponer sobre otras apps** (`SYSTEM_ALERT_WINDOW`)
- **Acceso multimedia / notificaciones** (`BIND_NOTIFICATION_LISTENER_SERVICE`)
