<p align="center"><a href="README.md">English</a> · <a href="README.id.md">Bahasa Indonesia</a> · <b>Español</b> · <a href="README.de.md">Deutsch</a> · <a href="README.fr.md">Français</a> · <a href="README.zh-CN.md">简体中文</a> · <a href="README.ja.md">日本語</a></p>

<p align="center"><img src="assets/icon-256.png" width="112" alt="Logotipo de Downtrail"></p>

<h1 align="center">Downtrail</h1>
<p align="center">Un gestor de descargas rápido y multiconexión para el escritorio, con una interfaz animada y una extensión de navegador complementaria.</p>

Downtrail está escrito en Rust. Sus funciones siguen a [AB Download Manager](https://github.com/amir1376/ab-download-manager), con un diseño propio. Hecho con **egui/eframe** (interfaz) y **tokio** + **reqwest** (red, TLS con rustls).

Hasta la versión 0.3.0, Downtrail se llamaba **ByteRush**; al actualizar se conservan la lista de descargas y la configuración.

## Descarga

Downtrail 0.4.0 para Windows 10 y 11 (x64).

<table>
  <tr>
    <td width="33%" align="center" valign="top">
      <a href="https://github.com/smirsyad/downtrail/releases/download/v0.4.0/Downtrail-0.4.0-setup-x64.exe"><img src="assets/readme/installer.svg" width="64" alt=""></a><br>
      <b><a href="https://github.com/smirsyad/downtrail/releases/download/v0.4.0/Downtrail-0.4.0-setup-x64.exe">Instalador</a></b><br>
      <sub>7,8 MB. Añade Downtrail al menú Inicio y a Enviar a. Se actualiza desde Configuración → Acerca de.</sub>
    </td>
    <td width="33%" align="center" valign="top">
      <a href="https://github.com/smirsyad/downtrail/releases/download/v0.4.0/Downtrail-0.4.0-windows-x64.zip"><img src="assets/readme/portable.svg" width="64" alt=""></a><br>
      <b><a href="https://github.com/smirsyad/downtrail/releases/download/v0.4.0/Downtrail-0.4.0-windows-x64.zip">Zip portable</a></b><br>
      <sub>8,2 MB. Sin instalación: descomprime y ejecuta Downtrail.exe. Para una memoria USB, añade junto a él un archivo vacío llamado <code>portable</code>.</sub>
    </td>
    <td width="33%" align="center" valign="top">
      <a href="https://addons.mozilla.org/firefox/addon/downtrail/"><img src="assets/readme/browser-extension.svg" width="64" alt=""></a><br>
      <b><a href="https://addons.mozilla.org/firefox/addon/downtrail/">Complemento de Firefox</a></b><br>
      <sub>Desde Firefox Add-ons. Para Chrome, Edge y otros navegadores Chromium, descarga el <a href="https://github.com/smirsyad/downtrail/releases/download/v0.4.0/downtrail-extension-chrome-0.1.10.zip">zip de la extensión</a> (<a href="#install-unpacked">cómo instalarla</a>).</sub>
    </td>
  </tr>
</table>

¿Ya está instalado? Configuración → Acerca de → **Actualizar ahora** instala la última versión en el mismo lugar. Las versiones anteriores y las sumas de comprobación están en la [página de versiones](https://github.com/smirsyad/downtrail/releases).

## Funciones destacadas

<p align="center"><a href="docs/video/downtrail-highlights.mp4"><img src="docs/video/preview.webp" alt="Recorrido de 60 segundos por Downtrail: varias conexiones por archivo, una conexión frente a ocho, el panel de detalles de las conexiones, iniciar una descarga ahora o a una hora fija, colas y programador, cambio de tema, consumo de descargas y uso de CPU y memoria. Los textos del vídeo están en inglés." width="800"></a></p>
<p align="center"><a href="docs/video/downtrail-highlights.mp4">Ver con sonido (MP4, 60 s)</a></p>

## Capturas de pantalla

<p align="center"><img src="docs/screenshots/main-dark.png" alt="Ventana principal de Downtrail con el tema oscuro Graphite: tres descargas a unos 7,8 MB/s cada una, la lista con descargas fallidas, en pausa, en cola y terminadas, la barra lateral con biblioteca, categorías, etiquetas, vistas guardadas y la tarjeta de uso, y el panel de detalles con la gráfica de velocidad y 8 conexiones." width="100%"></p>

<table>
  <tr>
    <td width="50%"><img src="docs/screenshots/new-download.png" alt="Diálogo Nueva descarga: el enlace ya comprobado (3,19 GB, reanudable, multiconexión), con la opción de qué hacer al terminar, el nombre del archivo, una suma de comprobación opcional, la carpeta, las conexiones y la cola."></td>
    <td width="50%"><img src="docs/screenshots/context-menu.png" alt="Menú contextual de una descarga terminada, cada elemento con su icono y su atajo."></td>
  </tr>
  <tr>
    <td align="center">Los enlaces se comprueban antes de empezar; elige qué pasa al terminar</td>
    <td align="center">Clic derecho para cada acción, incluidas etiquetas y un límite de velocidad por descarga</td>
  </tr>
  <tr>
    <td width="50%"><img src="docs/screenshots/usage.png" alt="Uso de descargas de los últimos 30 días: totales, media diaria, una barra por día, los sitios principales con su velocidad media, tipos de archivo y horas de más actividad."></td>
    <td width="50%"><img src="docs/screenshots/settings.png" alt="Configuración con las pestañas General, Red, Apariencia, Integración, Reglas y Acerca de; la pestaña General está agrupada con encabezados: Aplicación (idioma, qué hace al cerrar, inicio con Windows, enlaces copiados) y Guardado de archivos."></td>
  </tr>
  <tr>
    <td align="center">Cuánto descargaste, de dónde, qué y cuándo</td>
    <td align="center">Reanuda tras perder la red y reintenta las descargas fallidas; las reglas por sitio tienen su propia pestaña</td>
  </tr>
  <tr>
    <td colspan="2"><img src="docs/screenshots/main-light.png" alt="Ventana principal con el tema claro Daylight, tres descargas en curso y el panel de detalles."></td>
  </tr>
  <tr>
    <td colspan="2" align="center">8 temas claros y oscuros; aquí, Daylight</td>
  </tr>
</table>

## Marca

El logotipo es una flecha de descarga que cae rápido, con estelas de velocidad, sobre una bandeja, con un degradado violeta → azul → cian (`#8B5CFF → #5B7CFF → #17C3F2`).

- Fuente: [assets/icon.svg](assets/icon.svg)
- Dentro de la aplicación se muestra la imagen del icono en reposo y, mientras hay descargas, pasa a un dibujo vectorial ([src/ui/widgets.rs](src/ui/widgets.rs) `paint_logo`) cuyas estelas fluyen hacia abajo. Mientras se descarga, un campo de estrellas en "velocidad warp" corre detrás del logotipo y el nombre: las estrellas salen de la flecha, más rápido con más velocidad y en mayor número con más conexiones.
- El nombre se escribe "Down" en el color del texto y "trail" en el color de acento, así que sigue el acento elegido en Configuración; el degradado de la marca solo está en el logotipo.
- El resto de la interfaz es sobrio: los iconos de la barra lateral son monocromos (el acento marca el seleccionado) y el color se reserva para el estado: progreso, el punto activo, las etiquetas de estado.
- El color de acento predeterminado es el índigo "Downtrail" (`#6270FF`).

Para regenerar todos los iconos (ventana, `.exe`, extensión) tras editar el SVG:

```sh
cargo run --example gen_icons --features icons
```

## Funciones

| Área | Qué hace |
|---|---|
| **Descarga** | |
| Descargas multiconexión | Divide un archivo en hasta 32 partes descargadas en paralelo por conexiones HTTP/1.1 separadas (HTTP/2 las comprimiría en una sola), escritas directamente en su posición dentro de un archivo disperso con el tamaño ya reservado, así una descarga grande no espera al disco |
| División dinámica de segmentos | Cuando una conexión termina, toma la mitad de la parte restante más grande, así ninguna conexión queda ociosa al final |
| Respeta los límites del servidor | Ante un `429`/`503`, la aplicación reduce el número de conexiones en lugar de fallar; la parte rechazada la recoge una conexión libre |
| Pausar / reanudar | El progreso se guarda por parte; al reanudar, cada parte sigue donde se quedó, incluso tras reiniciar la aplicación. Si el archivo del servidor cambió entretanto, la descarga empieza de nuevo en lugar de mezclar dos versiones |
| Reintentos | Espera exponencial por conexión; una conexión que sigue avanzando reinicia su contador de reintentos |
| Reanudar al volver la conexión | Las descargas que se detuvieron porque se perdió la red continúan solas cuando vuelve (activado por defecto) |
| Reintentar descargas fallidas | Una descarga detenida por un error del servidor (5xx, límite de peticiones) se reintenta a los 2, 5 y 10 minutos, hasta 3 veces, incluso tras reiniciar (activado por defecto). La lista indica cuándo y la barra de estado las cuenta |
| Protección de disco lleno | Cuando a una unidad le quedan los últimos 300 MB, las descargas se pausan con un aviso en lugar de fallar a medias |
| Conexiones de uso medido y batería | Configuración → General: seguir, reducir a 1 MB/s o pausar; las descargas en pausa continúan al volver a una Wi-Fi sin límite o al conectar el cargador. La barra de estado indica cuándo se aplica |
| Mantener el PC despierto | Mientras una descarga está en curso, Windows no entra en suspensión por sí solo; la pantalla se sigue apagando (Configuración → General, activado por defecto) |
| Servidores sin soporte de rangos | Se detectan automáticamente; se usa una sola conexión |
| FTP | Enlaces `ftp://` (anónimos o con usuario en el enlace): se comprueban el tamaño y la reanudación, y el archivo llega por varias conexiones cuando el servidor lo permite |
| Sesiones del navegador | Las descargas enviadas desde la extensión usan las cookies, el referer y el agente de usuario de la página; si un servidor rechaza esas cabeceras, la aplicación reintenta solo con la cookie |
| **Control** | |
| Límites de velocidad | Un límite global (clic en la velocidad de la barra de estado, o Configuración → Red), un límite para horas y días concretos (por ejemplo, mientras trabajas; Configuración → Red), un límite por cola compartido por sus descargas activas (Colas; la barra de estado indica cuándo se aplica) y un límite por descarga (clic derecho → Límite de velocidad) |
| Colas y programador | Tantas colas como quieras, cada una con un límite de "descargas a la vez", horas de inicio y fin y días de la semana |
| Empezar a una hora | Una descarga puede esperar su propia hora (Nueva descarga → A una hora); si la hora pasó con el PC apagado, empieza en el siguiente arranque |
| Tras un fallo | Reintenta todas las descargas fallidas a la vez desde la barra de estado o con Ctrl+K |
| Abrir con… | Clic derecho en un archivo terminado para abrirlo con otro programa, con el selector de Windows |
| Al terminar las descargas | Menú de la bandeja: no hacer nada, suspender o apagar cuando todo termine |
| Archivos existentes | Conservar ambos (el nuevo se renombra) o reemplazar; se elige por descarga en el diálogo Nueva descarga, con un valor por defecto en Configuración → General |
| Reglas por sitio e inicios de sesión | Configuración → Reglas: carpeta, conexiones, límite de velocidad y cola propios de un sitio web, que usa el diálogo Nueva descarga (y avisa cuando se aplica una regla). Una regla puede guardar un inicio de sesión para sitios y servidores FTP que lo pidan; la contraseña se guarda en el Administrador de credenciales de Windows y solo se envía a ese sitio |
| Eliminar | "Eliminar con archivo" envía los archivos a la Papelera de reciclaje (Configuración → General puede eliminarlos definitivamente); quitar de la lista se puede deshacer |
| Sumas de comprobación | Downtrail encuentra la suma que publica el sitio de la descarga (cabeceras del servidor, archivos tipo `SHA256SUMS` junto a la descarga, el SHA-256 por recurso de GitHub, o el hash que la página muestra junto al enlace, leído por la extensión) o acepta una que pegues, y comprueba el archivo terminado. La lista, el panel de detalles y una notificación muestran el resultado y su origen; si no coincide, se ofrece volver a descargar o eliminar el archivo; clic derecho para comprobarlo de nuevo o copiar la suma. Se activa en Configuración → General |
| Análisis antivirus | Opcional: Microsoft Defender analiza cada archivo terminado y Downtrail avisa si encuentra una amenaza. El análisis se hace en tu PC |
| Mark of the Web | Los archivos terminados se marcan como procedentes de internet, como hacen los navegadores, para que SmartScreen y la Vista protegida de Office los revisen antes de ejecutarse o abrirse. Los archivos descomprimidos de un archivo marcado también reciben la marca |
| Descomprimir archivos | Opcional (Configuración → General): un `.zip`, `.7z`, `.rar`, `.tar` o `.tar.gz` terminado se descomprime en una carpeta con su nombre y, si quieres, se elimina después; un archivo cuya suma no coincide no se descomprime, y nada se escribe fuera de la nueva carpeta |
| **Añadir descargas** | |
| Información previa | El diálogo Nueva descarga obtiene el nombre, el tamaño y si se puede reanudar antes de empezar, y avisa de duplicados |
| Añadir en lote | Pega muchos enlaces a la vez, arrastra enlaces o archivos de enlaces a la ventana, o deja que Downtrail ofrezca los enlaces que copias en otras aplicaciones. Varios enlaces se muestran como una lista para marcar, con el tamaño de cada archivo, un cuadro de filtro, filtros por tipo y los enlaces que ya tienes marcados como "Añadido antes" |
| Enlaces de un rango | `photo[001-120].jpg` (o `[a-z]`) se convierte en todos los enlaces del rango, contados en el diálogo (hasta 1.000 a la vez) |
| Plantillas de nombre | Configuración → General: nombra las descargas que no nombras tú con `{name}`, `{ext}`, `{date}`, `{site}` y `{n}`, con vista previa en el diálogo |
| Al terminar | Por descarga: abrirla, mostrarla en su carpeta o ejecutar tu propio comando (`{file}`, `{folder}`, `{name}`; solo si permites comandos en Configuración) |
| Línea de comandos y Enviar a | `Downtrail.exe --add <enlace>`, listas de enlaces y accesos `.url`, y **Enviar a → Downtrail** en el Explorador (consulta [Uso de la aplicación](#using-the-app)) |
| Categorías | Comprimidos, Documentos, Música, Programas, Vídeo, Imágenes, Otros; opcionalmente cada tipo se guarda en su propia subcarpeta, con nombres de carpeta modificables (Configuración → General) |
| **Vídeo** | |
| Flujos (HLS y DASH) | Un enlace a una lista `.m3u8` o `.mpd` lo descarga el propio Downtrail, con sus conexiones, límites de velocidad, pausa y reanudación: eliges una calidad y los fragmentos se piden varios a la vez y se escriben en orden. Funcionan los flujos cifrados (AES-128) y fMP4. Los fragmentos HLS salen como un solo archivo `.ts`; una pista de sonido aparte la une el ffmpeg del paquete de vídeo. Un directo o un flujo protegido (DRM) se rechaza con palabras claras. No necesita nada más, y la extensión del navegador lista los flujos de la página en su ventana emergente |
| Sitios de vídeo (paquete de vídeo) | Opcional y desactivado de forma predeterminada (Configuración → Vídeo). Al activarlo muestra lo que va a descargar y luego baja [yt-dlp](https://github.com/yt-dlp/yt-dlp), una compilación LGPL de [ffmpeg](https://github.com/BtbN/FFmpeg-Builds) y [Deno](https://github.com/denoland/deno) (unos 150 MB), cada uno comprobado con el SHA-256 que publica su versión; se pueden usar los programas que ya tengas en el PC. Pega el enlace de una página de vídeo de YouTube, Vimeo u otro sitio y Nueva descarga muestra el título, la duración y una lista de calidades con tamaños (se prefiere MP4); el vídeo pasa a ser una fila normal con progreso, pausa, reanudación, colas, programador, límites de velocidad y "Al terminar". Las listas de reproducción y los canales se abren como una lista para marcar, de 200 en 200 con **Cargar 200 más**. Con el paquete desactivado no se descarga nada y el enlace de un sitio de vídeo recibe una sola línea discreta que lo dice. Los programas se ejecutan por separado, sin ventana de consola, y terminan cuando termina Downtrail. Al desactivar el paquete se conservan hasta que elijas **Quitar los programas descargados** |
| Límites | Los servicios con DRM (Netflix, Disney+, Spotify y similares) no se pueden descargar, y los directos no son compatibles. Respeta las condiciones del sitio y la ley del lugar donde vives |
| **En el día a día** | |
| La lista | Ordenadas por fecha, las descargas se agrupan en Hoy, Ayer, Esta semana y Anteriores (clic en un encabezado para plegarlo). Los archivos terminados muestran el icono de Windows, la búsqueda resalta las coincidencias y al seleccionar varias filas aparece una barra con su tamaño total y acciones para todas |
| Página de uso | Clic en la tarjeta de uso al pie de la barra lateral, o búscala con Ctrl+K: cuánto descargaste en los últimos 7 días, 30 días o 12 meses, los sitios principales (con su velocidad media), tipos de archivo y horas de más actividad. Se cuenta solo en tu PC |
| Panel de detalles | Se abre bajo la lista para la descarga seleccionada (`Ctrl+D` lo muestra u oculta; arrastra su borde para cambiar su tamaño), con su tamaño y progreso o la hora de fin junto al estado. **Info** (gráfica de velocidad con su pico, tamaños, tiempo restante o fin, mapa de conexiones), **Conexiones** (rango, progreso y estado de cada parte) y **Registro** (lo que le pasó a la descarga: reintentos, limitaciones, resultados de suma y análisis; las descargas sin terminar conservan sus últimas 50 líneas tras reiniciar). Los enlaces y rutas largos se acortan por el medio para que el nombre del archivo se vea. Las notificaciones de fallo y el menú contextual tienen **Mostrar registro** |
| Barra lateral | Biblioteca, categorías y colas, cada una con su número (los ceros se atenúan). Las etiquetas y las vistas guardadas tienen sus propias secciones. Las colas indican qué hacen ("En curso · 2 de 3", "Empieza a las 02:00", un límite); arrastra descargas a una para moverlas; **+** crea una cola nueva. Un anillo alrededor de *Descargando* se llena con el progreso total. Las flechas se mueven entre elementos y `Enter` abre uno |
| Barra superior | Añadir, reanudar / pausar / quitar (sin selección: **Reanudar todo** y **Pausar todo**), la cola actual por nombre, búsqueda con número de coincidencias ("3 de 120"), filtros, el botón del panel de detalles, Colas (`Ctrl+Q`) y Configuración |
| Etiquetas | Etiqueta descargas ("trabajo", "curso") desde el menú contextual; las etiquetas aparecen en la barra lateral y en el panel de detalles, y la búsqueda las encuentra (`#trabajo` solo busca la etiqueta) |
| Filtros y vistas | El embudo junto a la búsqueda filtra por tamaño, fecha y sitio, combinado con la barra lateral y la búsqueda; **Guardar vista** guarda la combinación en la barra lateral con un nombre |
| Paleta de comandos | **Ctrl+K**: escribe parte de un comando, un lugar (cola, categoría, etiqueta, vista), un tema o un nombre de archivo y pulsa Enter |
| Barra de estado | Velocidad total y límite (clic para cambiarlo; un límite programado indica hasta cuándo), descargas activas, en cola y terminadas (clic para filtrar la lista), tiempo restante, la próxima cola programada, espacio libre (clic para abrir la carpeta) y el estado de la integración con el navegador |
| Exportar e importar | Configuración → General: lista de descargas, colas y configuración en un archivo, como copia de seguridad o para pasar a otro PC |
| Temas | 8 temas (Graphite, Midnight, Abyss, Ember, Daylight, Paper, Frost, Alto contraste) más *Seguir al sistema*, y seis colores de acento; al cambiar, toda la interfaz se funde suavemente. `Ctrl +` / `Ctrl −` cambian el tamaño de la interfaz |
| Idiomas | English, Bahasa Indonesia, Español, Deutsch, Français, 简体中文, 日本語; sigue el idioma del sistema por defecto |
| Bandeja del sistema | Al cerrar la ventana se pregunta una vez si minimizar a la bandeja (las descargas siguen y los enlaces del navegador siguen llegando) o salir; la elección se recuerda y se cambia en Configuración → General. El menú de la bandeja tiene pausar/reanudar todo, descargas recientes y *Al terminar las descargas*, y el botón de la barra de tareas muestra el progreso total y cuántas descargas hay en curso. Su vista previa tiene botones **Pausar todo** / **Reanudar todo**, y con clic derecho ofrece Nueva descarga, Descargar el enlace copiado y Abrir la carpeta de descargas |
| Iniciar con Windows | Opcional (Configuración → General): Downtrail se abre al iniciar sesión, por defecto directamente en la bandeja (*Iniciar minimizado*). Usa la entrada Run del usuario, así que también aparece en las aplicaciones de inicio del Administrador de tareas, y se respeta si la desactivas allí |
| Lectores de pantalla | La lista, la barra de herramientas, la barra lateral, la barra de estado, el panel de detalles, los diálogos y la configuración tienen nombres y estados para Narrador y NVDA, y las notificaciones se leen en voz alta al aparecer |
| Modo portable | Pon un archivo vacío llamado `portable` junto a `Downtrail.exe` y todos los datos se guardan en una carpeta `data` a su lado (para memorias USB) |
| Actualizaciones | Configuración → Acerca de avisa cuando hay una versión nueva en GitHub (al iniciar y una vez al día, desactivable). **Actualizar ahora** descarga el instalador, lo comprueba, lo instala y reinicia Downtrail; **Novedades** muestra las notas de la versión |
| Barra de título compacta | Activada de forma predeterminada: la barra de título del sistema se sustituye por una propia con minimizar/maximizar/cerrar, arrastrar para mover, doble clic para maximizar y bordes para cambiar el tamaño |

El movimiento sirve para mostrar causa y efecto: las estrellas fluyen tras el logotipo mientras descargas, los diálogos crecen desde donde hiciste clic, una tarjeta vuela de **Descargar** a la fila nueva, las filas eliminadas vuelan a la papelera, reproducir y pausar se transforman entre sí, el resultado de la suma aparece como un sello, una nueva velocidad máxima recibe un destello "Nuevo récord" y los iconos reaccionan un poco al cursor y a los clics. Todas las animaciones pasan por [src/ui/anim.rs](src/ui/anim.rs), así que **Configuración → Apariencia → Velocidad de animación / Reducir movimiento** las controla todas. Si los efectos de animación están desactivados en Windows, Reducir movimiento se activa solo.

<a id="browser-extension"></a>
## Extensión de navegador

La carpeta [extension/](extension) contiene una extensión Manifest V3 para Chrome, Edge, Brave, Opera y otros navegadores Chromium. Firefox (140 o posterior) usa un paquete con scripts de fondo en lugar de un service worker (ver abajo).

Qué hace:

- **Captura descargas.** Al hacer clic en un enlace de descarga cuyo tipo está en la lista (zip, exe, mp4, pdf…) o que pesa más de 25 MB, se cancela la descarga del navegador y el enlace se abre en el diálogo *Nueva descarga* de Downtrail, con las cookies de la página. Si la aplicación no está abierta, el navegador descarga como siempre.
- **Menú contextual.** *Descargar enlace con Downtrail*, *Descargar contenido multimedia con Downtrail* (imágenes, vídeo, audio) y *Descargar todos los enlaces de esta página…*
- **Ventana emergente.** Muestra el estado de la conexión, un interruptor de captura, un cuadro para enviar un enlace y un botón para enviar todos los enlaces descargables de la página actual.
- **Vídeos y flujos de esta página.** La ventana emergente lista los archivos de vídeo que reproduce la página (también en reproductores incrustados) y los flujos que carga por fragmentos (HLS y DASH), cada uno con un botón Descargar; Downtrail descarga los flujos por sí mismo. Con el paquete de vídeo activado, **Enviar el vídeo de esta página** manda el enlace de la página para que Downtrail busque el vídeo. Los navegadores Chromium ocultan ese botón en YouTube; Firefox lo muestra.
- **Enlaces de la selección.** Selecciona texto que contenga enlaces, haz clic derecho y elige *Descargar enlaces de la selección*.
- **Sumas de comprobación de la página.** Al enviar un enlace, o todos los de una página, busca en esa página la suma que aparece junto a cada enlace o en una línea con el nombre del archivo, y solo envía esos hashes para que Downtrail compruebe los archivos terminados. Si no puede saber qué hash corresponde a un archivo (varios junto a él, o uno compartido por dos enlaces), ese archivo se queda sin suma.
- **Página de opciones.** Puerto de la aplicación, tipos de archivo, tamaño mínimo, sitios excluidos y uso compartido de cookies.

<a id="install-unpacked"></a>
### Instalar (sin empaquetar)

**Chrome / Edge / Brave**
1. Abre `chrome://extensions` (o `edge://extensions`).
2. Activa el **Modo de desarrollador**.
3. Haz clic en **Cargar extensión sin empaquetar** y elige la carpeta: descomprime antes el [zip de la extensión](https://github.com/smirsyad/downtrail/releases/download/v0.4.0/downtrail-extension-chrome-0.1.10.zip) de la versión, o usa la carpeta `extension` del repositorio.
4. Fija el icono de Downtrail en la barra de herramientas.

**Firefox**

Instálalo desde [Firefox Add-ons](https://addons.mozilla.org/firefox/addon/downtrail/). Para probar una compilación desde el código fuente:
1. Abre `about:debugging#/runtime/this-firefox`.
2. Ejecuta `scripts\package-extension.ps1` (consulta [Empaquetado](#packaging-for-the-stores)), luego haz clic en **Load Temporary Add-on…** y elige `dist\downtrail-extension-firefox-<versión>.zip`.
3. Firefox pide permiso antes de dar acceso a los sitios; acéptalo para que la extensión llegue a la aplicación y lea las cookies.

La extensión se comunica con la aplicación en `http://127.0.0.1:15160`. Si cambias el puerto en la aplicación (Configuración → Integración), cámbialo también en las opciones de la extensión.

<a id="packaging-for-the-stores"></a>
### Empaquetado para las tiendas

```powershell
powershell -ExecutionPolicy Bypass -File scripts\package-extension.ps1
```

Esto genera dos zips en `dist\`, cada uno con el manifiesto que espera su tienda:

| Archivo | Subir a | Diferencias del manifiesto |
|---|---|---|
| `downtrail-extension-chrome-<versión>.zip` | Chrome Web Store, Microsoft Edge Add-ons | Solo `background.service_worker`; sin claves de Firefox |
| `downtrail-extension-firefox-<versión>.zip` | addons.mozilla.org | `background.scripts`, id del complemento, `data_collection_permissions: none` |

Sube el `version` de `extension/manifest.json` antes de cada envío; las tiendas rechazan una versión ya recibida.

### Ficha de la tienda

[store/](store) contiene todo lo necesario para el envío: [texto de la ficha, justificación de permisos y respuestas sobre uso de datos](store/listing.md), la [política de privacidad](store/privacy-policy.md) (y una [versión HTML](store/privacy-policy.html)), y las imágenes de `store/assets` (cinco capturas de 1280×800, mosaicos promocionales de 440×280 y 1400×560, e iconos). Las imágenes se generan desde `store/src/*.html` con `scripts\render-store-assets.ps1`.

### Privacidad

- Los enlaces y las cookies solo se envían a la aplicación de tu propio equipo (`127.0.0.1`).
- Las cookies solo se envían al mandar un único enlace, solo para el sitio de ese enlace, y se pueden desactivar en las opciones.
- De la página solo se envían las sumas de los enlaces que se mandan, nunca su texto.
- La aplicación borra la cookie de una descarga de sus datos guardados cuando termina.
- Nada se descarga sin tu confirmación en la aplicación.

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
- **Filas incrementales:** la lista guarda en caché las filas y solo vuelve a leer las descargas en curso o modificadas ([src/ui/rows.rs](src/ui/rows.rs)); un contador de cambios global indica cuándo no cambió nada, así un historial largo no cuesta nada por fotograma. Filtrado, orden y contadores se recalculan solo cuando cambia algo de lo que dependen, y solo se animan las filas visibles.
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

Los textos de la interfaz están en [locales/](locales), un archivo JSON por idioma, incrustado al compilar. Para añadir un idioma:

1. Copia `locales/en.json` a `locales/<código>.json` y traduce los valores. Conserva cada `{marcador}`.
2. Añade una variante a `Language` en [src/i18n.rs](src/i18n.rs) (`ALL`, `native_name`, `source` y `detect`).
3. Ejecuta `cargo test`. Una prueba falla si falta alguna clave, sobra, está vacía o tiene marcadores distintos del inglés.

El chino y el japonés usan las fuentes de Windows (Microsoft YaHei, Yu Gothic) como respaldo, así que los nombres de archivo en esas escrituras se ven en cualquier idioma.

<a id="using-the-app"></a>
## Uso de la aplicación

- **Añadir**: `Ctrl+N`, el botón **Añadir**, pegar un enlace en cualquier parte de la ventana (`Ctrl+V`), o arrastrar enlaces o archivos de enlaces
- **Empezar desde el diálogo**: `Ctrl+Enter`
- **Buscar**: `Ctrl+F`
- **Selección**: clic, `Ctrl`+clic, `Shift`+clic, `Ctrl+A`; flechas, `Inicio`, `Fin`, `RePág`, `AvPág` para moverse, `Shift` + flechas para ampliar
- **Enter** o **doble clic** abre un archivo terminado (o pausa y reanuda uno en curso), **Espacio** pausa o reanuda la selección, **Ctrl+C** copia sus enlaces
- **Supr** quita la selección de la lista (los archivos se quedan), **Shift+Supr** también elimina los archivos
- **Ctrl+K** abre la paleta de comandos, **Ctrl+D** muestra u oculta el panel de detalles, **Ctrl+Q** abre Colas, **Ctrl+,** abre Configuración; **Ctrl +**, **Ctrl −**, **Ctrl 0** cambian el tamaño de la interfaz
- **Arrastra** filas a una cola de la barra lateral para moverlas; un archivo terminado arrastrado fuera de la ventana va al Explorador u otra aplicación
- **Clic derecho** en una fila para abrir, mostrar en carpeta, mostrar registro, reanudar, pausar, actualizar enlace, volver a descargar, mover a una cola, límite de velocidad, copiar enlace, comprobar de nuevo, copiar suma y eliminar
- **F1** (o `?`) muestra todos los atajos

Desde la línea de comandos o desde scripts:

```sh
Downtrail.exe --add https://example.com/file.zip      # un enlace (repite --add para más)
Downtrail.exe links.txt                               # todos los enlaces de un archivo de texto o acceso .url
curl -X POST http://127.0.0.1:15160/add -d '{"url":"https://example.com/file.zip"}'
```

Si Downtrail ya está abierto, los enlaces van a él; si no, arranca con ellos en el diálogo Nueva descarga. El instalador también añade Downtrail al menú **Enviar a** del Explorador (selecciona accesos `.url` o listas de enlaces → Enviar a → Downtrail).

## Compilar

```sh
cargo run --release
cargo test
```

Con la cadena de herramientas MSVC predeterminada (con Visual Studio Build Tools instalado) no hace falta nada más. Con la cadena `x86_64-pc-windows-gnu`, instala MinGW-w64 (por ejemplo `winget install BrechtSanders.WinLibs.POSIX.MSVCRT`), copia [.cargo/config.example.toml](.cargo/config.example.toml) a `.cargo/config.toml` y completa sus rutas.

Los datos de la aplicación (lista de descargas, colas, configuración) se guardan en `%APPDATA%\Downtrail\Downtrail\data\state.json` (o en `data\` junto al exe en modo portable). Mientras hay descargas, su progreso se escribe cada 15 s en un pequeño `progress.json` al lado, para no reescribir todo el historial cada vez.

### Instalador

```powershell
winget install JRSoftware.InnoSetup   # una vez; requiere Inno Setup 6.7 o posterior
scripts\build-installer.ps1           # compila el exe de la versión y luego dist\Downtrail-<versión>-setup-x64.exe
```

El instalador ([installer/downtrail.iss](installer/downtrail.iss)):

- instala para el usuario actual sin pedir permisos de administrador (`%LOCALAPPDATA%\Programs\Downtrail`), o para todos los usuarios en Archivos de programa si lo eliges;
- añade un acceso en el menú Inicio (y opcionalmente en el escritorio) con el identificador de notificaciones de la aplicación, para que funcionen las notificaciones de Windows y la agrupación en la barra de tareas;
- está en 7 idiomas y sigue el modo claro u oscuro de Windows;
- pide a un Downtrail abierto que guarde y se cierre antes de actualizar o desinstalar;
- al desinstalar, pregunta si también borrar la lista de descargas y la configuración (los archivos descargados nunca se tocan).

Instalación silenciosa: `Downtrail-<versión>-setup-x64.exe /VERYSILENT /CURRENTUSER`. El instalador y el zip portable incluyen [THIRD-PARTY-LICENSES.txt](THIRD-PARTY-LICENSES.txt) (se abre desde Configuración → Acerca de); se regenera con `python scripts/gen-third-party-licenses.py` cuando cambian las dependencias. Las imágenes del asistente se generan a partir del logotipo con `scripts\render-installer-art.ps1`.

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

## Licencia

[MIT](LICENSE)
