# Desarrollo

[← README](../README.es.md)

## Compilar

```sh
cargo run --release
cargo test
node scripts/check.js   # todo: cargo test y las comprobaciones de la extensión y las traducciones
```

Con la cadena de herramientas MSVC predeterminada (con Visual Studio Build Tools instalado) no hace falta nada más. Con la cadena `x86_64-pc-windows-gnu`, instala MinGW-w64 (por ejemplo `winget install BrechtSanders.WinLibs.POSIX.MSVCRT`), copia [.cargo/config.example.toml](../.cargo/config.example.toml) a `.cargo/config.toml` y completa sus rutas.

Los datos de la aplicación (lista de descargas, colas, configuración) se guardan en `%APPDATA%\Downtrail\Downtrail\data\state.json` (o en `data\` junto al exe en modo portable). Mientras hay descargas, su progreso se escribe cada 15 s en un pequeño `progress.json` al lado, para no reescribir todo el historial cada vez.

### Instalador

```powershell
winget install JRSoftware.InnoSetup   # una vez; requiere Inno Setup 6.7 o posterior
scripts\build-installer.ps1           # compila el exe de la versión y luego dist\Downtrail-<versión>-setup-x64.exe
```

El instalador ([installer/downtrail.iss](../installer/downtrail.iss)):

- instala para el usuario actual sin pedir permisos de administrador (`%LOCALAPPDATA%\Programs\Downtrail`), o para todos los usuarios en Archivos de programa si lo eliges;
- añade un acceso en el menú Inicio (y opcionalmente en el escritorio) con el identificador de notificaciones de la aplicación, para que funcionen las notificaciones de Windows y la agrupación en la barra de tareas;
- está en 8 idiomas y sigue el modo claro u oscuro de Windows;
- pide a un Downtrail abierto que guarde y se cierre antes de actualizar o desinstalar;
- al desinstalar, pregunta si también borrar la lista de descargas y la configuración (los archivos descargados nunca se tocan).

Instalación silenciosa: `Downtrail-<versión>-setup-x64.exe /VERYSILENT /CURRENTUSER`. El instalador y el zip portable incluyen [THIRD-PARTY-LICENSES.txt](../THIRD-PARTY-LICENSES.txt) (se abre desde Configuración → Acerca de); se regenera con `python scripts/gen-third-party-licenses.py` cuando cambian las dependencias. Las imágenes del asistente se generan a partir del logotipo con `scripts\render-installer-art.ps1`.

## Estructura del código

```
assets/            logo (SVG source, window PNG, .exe ICO)
build.rs           embeds the icon and version info into the .exe
examples/
  gen_icons.rs     renders the SVG into every icon size
extension/         browser extension (manifest, background, popup, options, icons)
installer/         Inno Setup script, wizard artwork, Indonesian and Chinese installer translations
docs/              GitHub Pages site (privacy policy) and README screenshots
locales/           UI text, one JSON file per language
scripts/           installer, extension packaging, store art and third-party license scripts
store/             browser store listing, privacy policy, store images
winget/            winget package manifests
src/
  main.rs          start-up: renderer choice and fallback, single instance, command-line links
  engine.rs        download engine: segments, splitting, scheduling, retries, limiters, queues,
                   network/disk/power guards, updates, persistence, export/import, per-download log
  engine_tests.rs  end-to-end tests against a local HTTP server
  integration.rs   localhost endpoint used by the extension and the command line
  checksum.rs      finding a download's published checksum (headers, checksum files, GitHub)
  ftp.rs           minimal FTP client for downloads (login, size, resume, passive data)
  logins.rs        saved site logins (Windows Credential Manager)
  model.rs         records, segments, queues, settings, categories, site rules
  dropzone.rs      links from dropped files, .url shortcuts and text
  notify.rs        Windows notifications
  autostart.rs     Start with Windows (per-user Run entry)
  win32.rs         Windows calls: tray window, taskbar progress and buttons, jump list, file icons,
                   disk space, metered/battery state
  i18n.rs          languages and translation lookup
  perf.rs          BYTERUSH_PERF timing log
  util.rs          formatting, file names, positional writes
  ui/              animation system, theme, widgets, list, sidebar, details panel, dialogs, toasts, tray
```

(La estructura del código se deja en inglés, igual que los comentarios del código.)

<a id="packaging-for-the-stores"></a>
## Empaquetado para las tiendas

```powershell
powershell -ExecutionPolicy Bypass -File scripts\package-extension.ps1
```

Esto genera dos zips en `dist\`, cada uno con el manifiesto que espera su tienda:

| Archivo | Subir a | Diferencias del manifiesto |
|---|---|---|
| `downtrail-extension-chrome-<versión>.zip` | Chrome Web Store, Microsoft Edge Add-ons | Solo `background.service_worker`; sin claves de Firefox |
| `downtrail-extension-firefox-<versión>.zip` | addons.mozilla.org | `background.scripts`, id del complemento, `data_collection_permissions: none` |

Sube el `version` de `extension/manifest.json` antes de cada envío; las tiendas rechazan una versión ya recibida.

## Ficha de la tienda

[store/](../store) contiene todo lo necesario para el envío: [texto de la ficha, justificación de permisos y respuestas sobre uso de datos](../store/listing.md), la [política de privacidad](../store/privacy-policy.md) (y una [versión HTML](../store/privacy-policy.html)), y las imágenes de `store/assets` (cinco capturas de 1280×800, mosaicos promocionales de 440×280 y 1400×560, e iconos). Las imágenes se generan desde `store/src/*.html` con `scripts\render-store-assets.ps1`.

<a id="performance"></a>
## Rendimiento

Downtrail está pensado para seguir siendo rápido con un historial largo. Medido con 6–12 meses simulados de uso intensivo (10.000 y 30.000 descargas, con registros de las no terminadas) en Windows 11, después de la 0.2.8:

| | 10.000 descargas | 30.000 descargas |
|---|---|---|
| Inicio hasta la ventana | ~0,3 s | ~0,3–1,0 s |
| Trabajo de la aplicación por fotograma | 0,7–1,1 ms | 0,9–1,5 ms |
| CPU en reposo (en primer plano / minimizada) | ~0–1 % / 0 % | ~0–1 % / 0 % |
| CPU con 3 descargas activas (primer plano / segundo plano) | ~22–25 % / ~7 % de un núcleo | ~25 % / ~6 % |
| Archivo de estado / tiempo de guardado | 3,9 MB / 18 ms | 11,8 MB / 49 ms |

Cómo:
- **Filas incrementales:** la lista guarda en caché las filas y solo vuelve a leer las descargas en curso o modificadas ([src/ui/rows.rs](../src/ui/rows.rs)); un contador de cambios global indica cuándo no cambió nada, así un historial largo no cuesta nada por fotograma. Filtrado, orden y contadores se recalculan solo cuando cambia algo de lo que dependen, y solo se animan las filas visibles.
- **Ritmo de fotogramas:** se redibuja de forma continua solo mientras algo se mueve, con un máximo de 60 fps en primer plano y 30 fps en segundo plano. Una ventana minimizada o en la bandeja no dibuja nada; las descargas siguen y la ventana se pone al día al restaurarla (0,3 % de CPU medido en la bandeja con una descarga en curso).
- **Bandeja sin espera activa:** "minimizar a la bandeja" minimiza la ventana y quita su botón de la barra de tareas en lugar de ocultarla. eframe esperaría activamente al 100 % de CPU unos redibujados que Windows nunca envía a ventanas ocultas.
- **Renderizador:** wgpu con Vulkan cuando la GPU lo admite, si no Direct3D 12 (incluido WARP, el renderizador por software de Windows, en PC y máquinas virtuales sin GPU utilizable), y OpenGL en último lugar. Los controladores OpenGL de Windows esperan activamente a la pantalla (medido: ~100 % frente a 22 % de un núcleo a 120 fps), así que solo es la última opción. Si un renderizador no arranca, Downtrail se reinicia con el siguiente. En portátiles con dos chips gráficos pide el integrado, para que la GPU dedicada siga dormida.
- **Memoria:** unos 200 MB con la ventana abierta (Administrador de tareas; unos 260 MB con 30.000 descargas) y 2–20 MB minimizada o en la bandeja, donde devuelve a Windows la memoria inactiva. Las fuentes se leen del disco cuando hacen falta en lugar de copiarse en memoria.
- **Escrituras en disco:** cada conexión acumula hasta 256 KB y escribe al menos cada 150 ms, fuera de los hilos asíncronos, así muchas conexiones rápidas no se convierten en miles de escrituras pequeñas.
- **Guardado:** las descargas terminadas descartan su mapa de partes, el archivo de estado es JSON compacto y el guardado se hace fuera de los hilos asíncronos. El progreso de las descargas en curso se guarda cada 15 s, así un cierre inesperado pierde poco.

Diagnóstico (variables de entorno):
- `BYTERUSH_PERF=<archivo>` añade cada 5 s tiempos por sección (media, p95, máximo) y las causas de redibujado a `<archivo>`.
- `BYTERUSH_RENDERER=glow|vulkan|dx12` fuerza un renderizador; `BYTERUSH_SOFTWARE=1` usa el renderizador por software de Windows.
- `BYTERUSH_DATA_DIR=<carpeta>` ejecuta una copia aislada con sus datos en esa carpeta, junto a un Downtrail instalado sin tocarlo (sin traspaso de instancia única ni cambios en Iniciar con Windows). Útil para pruebas y mediciones.
- Con `BYTERUSH_PERF`, el registro también incluye los pasos de arranque, el tiempo entre fotogramas (`ui.frame_gap`) y los fotogramas tardíos ("hitch").
- `BYTERUSH_BENCH_STATE=<state.json> cargo test --release bench_history -- --ignored --nocapture` mide los tiempos de carga y guardado de un historial dado.

## Idiomas

Los textos de la interfaz están en [locales/](../locales), un archivo JSON por idioma, incrustado al compilar. Para añadir un idioma:

1. Copia `locales/en.json` a `locales/<código>.json` y traduce los valores. Conserva cada `{marcador}`.
2. Añade una variante a `Language` en [src/i18n.rs](../src/i18n.rs) (`ALL`, `native_name`, `source` y `detect`).
3. Ejecuta `cargo test`. Una prueba falla si falta alguna clave, sobra, está vacía o tiene marcadores distintos del inglés.

El chino y el japonés usan las fuentes de Windows (Microsoft YaHei, Yu Gothic) como respaldo, así que los nombres de archivo en esas escrituras se ven en cualquier idioma.

## Marca

El logotipo es una flecha de descarga que cae rápido, con estelas de velocidad, sobre una bandeja, con un degradado violeta → azul → cian (`#8B5CFF → #5B7CFF → #17C3F2`).

- Fuente: [assets/icon.svg](../assets/icon.svg)
- Dentro de la aplicación se muestra la imagen del icono en reposo y, mientras hay descargas, pasa a un dibujo vectorial ([src/ui/widgets.rs](../src/ui/widgets.rs) `paint_logo`) cuyas estelas fluyen hacia abajo. Mientras se descarga, un campo de estrellas en "velocidad warp" corre detrás del logotipo y el nombre: las estrellas salen de la flecha, más rápido con más velocidad y en mayor número con más conexiones.
- El nombre se escribe "Down" en el color del texto y "trail" en el color de acento, así que sigue el acento elegido en Configuración; el degradado de la marca solo está en el logotipo.
- El resto de la interfaz es sobrio: los iconos de la barra lateral son monocromos (el acento marca el seleccionado) y el color se reserva para el estado: progreso, el punto activo, las etiquetas de estado.
- El color de acento predeterminado es el índigo "Downtrail" (`#6270FF`).

Para regenerar todos los iconos (ventana, `.exe`, extensión) tras editar el SVG:

```sh
cargo run --example gen_icons --features icons
```
