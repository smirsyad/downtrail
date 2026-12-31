<p align="center"><a href="README.md">English</a> · <a href="README.id.md">Bahasa Indonesia</a> · <b>Español</b> · <a href="README.de.md">Deutsch</a> · <a href="README.fr.md">Français</a> · <a href="README.zh-CN.md">简体中文</a> · <a href="README.ja.md">日本語</a></p>

<h1 align="center"><img src="assets/readme/banner.svg" width="800" alt="Downtrail"></h1>
<p align="center">Un gestor de descargas gratuito y de código abierto para Windows 10 y 11 que verifica las sumas de comprobación publicadas y que controlas desde el teléfono sin cuenta. Descargas rápidas con varias conexiones, HLS/DASH y sitios de vídeo, una extensión para Firefox, Chrome y Edge, y un mando para Android.</p>

<p align="center"><a href="#descarga"><b>Descarga</b></a> · <a href="#tus-descargas-en-el-teléfono"><b>Mando en el teléfono</b></a> · <a href="#funciones-destacadas"><b>Funciones destacadas</b></a> · <a href="#capturas-de-pantalla"><b>Capturas de pantalla</b></a> · <a href="#extensión-de-navegador"><b>Extensión de navegador</b></a> · <a href="#uso-de-la-aplicación"><b>Uso de la aplicación</b></a></p>

<p><img src="assets/readme/route.svg" width="100%" alt=""></p>

## Descarga

Downtrail 0.6.3 para Windows 10 y 11. Los botones de abajo son para PC x64; para ARM64 hay un [instalador](https://github.com/smirsyad/downtrail/releases/download/v0.6.3/Downtrail-0.6.3-setup-arm64.exe) y un [zip portable](https://github.com/smirsyad/downtrail/releases/download/v0.6.3/Downtrail-0.6.3-windows-arm64.zip). Las versiones ARM64 no se han probado en hardware ARM.

<table>
  <tr>
    <td width="33%" align="center" valign="top">
      <a href="https://github.com/smirsyad/downtrail/releases/download/v0.6.3/Downtrail-0.6.3-setup-x64.exe"><img src="assets/readme/installer.svg" width="64" alt=""></a><br>
      <b><a href="https://github.com/smirsyad/downtrail/releases/download/v0.6.3/Downtrail-0.6.3-setup-x64.exe">Instalador</a></b><br>
      <sub>8,7 MB. Añade Downtrail al menú Inicio y a Enviar a. Se actualiza desde Configuración → Acerca de.</sub>
    </td>
    <td width="33%" align="center" valign="top">
      <a href="https://github.com/smirsyad/downtrail/releases/download/v0.6.3/Downtrail-0.6.3-windows-x64.zip"><img src="assets/readme/portable.svg" width="64" alt=""></a><br>
      <b><a href="https://github.com/smirsyad/downtrail/releases/download/v0.6.3/Downtrail-0.6.3-windows-x64.zip">Zip portable</a></b><br>
      <sub>9,8 MB. Sin instalación: descomprime y ejecuta Downtrail.exe. Para una memoria USB, añade junto a él un archivo vacío llamado <code>portable</code>.</sub>
    </td>
    <td width="33%" align="center" valign="top">
      <a href="https://addons.mozilla.org/firefox/addon/downtrail/"><img src="assets/readme/browser-extension.svg" width="64" alt=""></a><br>
      <b><a href="https://addons.mozilla.org/firefox/addon/downtrail/">Complemento de Firefox</a></b><br>
      <sub>Desde Firefox Add-ons. Para Chrome, Edge y otros navegadores Chromium, descarga el <a href="https://github.com/smirsyad/downtrail/releases/download/v0.6.3/downtrail-extension-chrome-0.1.19.zip">zip de la extensión</a> (<a href="#instalar-sin-empaquetar">cómo instalarla</a>).</sub>
    </td>
  </tr>
</table>

¿Ya está instalado? Configuración → Acerca de → **Actualizar ahora** instala la última versión en el mismo lugar. Las versiones anteriores y las sumas de comprobación están en la [página de versiones](https://github.com/smirsyad/downtrail/releases).

Con [Scoop](https://scoop.sh), que instala la versión portátil y la actualiza con `scoop update`:

```sh
scoop bucket add downtrail https://github.com/smirsyad/scoop-bucket
scoop install downtrail
```

<p align="center"><a href="docs/video/downtrail-highlights.mp4"><img src="docs/video/preview.webp" alt="Un recorrido de 71 segundos por Downtrail dibujado como un plano de transporte: añadir un enlace, hasta 32 conexiones, la lista, las colas, la calidad del vídeo y la extensión de navegador. También muestra la comprobación de la suma y el mando desde el teléfono, y termina con el proxy, las reglas de clasificación y el historial." width="800"></a></p>
<p align="center"><a href="docs/video/downtrail-highlights.mp4">Ver con sonido (MP4, 71 s)</a></p>

<p><img src="assets/readme/route.svg" width="100%" alt=""></p>

## Tus descargas, en el teléfono

<p align="center"><img src="assets/readme/remote.svg" width="800" alt="Ilustración: la misma lista de descargas en un PC y en un teléfono, unidos por una línea cifrada."></p>

**Downtrail para Android**, nuevo en la 0.6.0, es un mando a distancia para Downtrail en tu PC. Los archivos se guardan en el PC, no en el teléfono.

- **Míralo en directo.** Velocidad, tiempo restante y las partes de cada archivo al momento.
- **Toma el control.** Pausa, reanuda, reintenta o quita una descarga desde la otra punta de la habitación. Quitar desde el teléfono nunca borra un archivo.
- **Envía un enlace.** Compártelo desde el navegador del teléfono u otra aplicación y el PC lo descarga.
- **Te avisa al terminar.** Una notificación cuando una descarga termina o falla, y puedes pausar el PC o iniciar y detener sus colas.
- **Vuelve a encontrar el PC.** Si el router le da al PC una dirección nueva, la aplicación lo encuentra sin volver a emparejar. Un mosaico de Ajustes rápidos pausa el PC durante una hora.
- **No sale de casa.** Se empareja con un código QR, va cifrado y usa tu propia red. Sin cuenta ni servidor. En el PC puedes dejar un teléfono en modo de solo lectura.

<p align="center"><a href="https://github.com/smirsyad/downtrail/releases/download/v0.6.3/Downtrail-0.6.2-android.apk"><b>Descargar el APK para Android</b></a> (1,8 MB, Android 8 o posterior) · <a href="#android-app">Configúralo en tres pasos</a></p>

<p><img src="assets/readme/route.svg" width="100%" alt=""></p>

## Funciones destacadas

<p align="center"><img src="assets/readme/journey.es.svg" width="800" alt="Las paradas de una descarga: En cola, Conectando, Descargando, Comprobando, Completada."></p>

- **Rápido.** Hasta 32 conexiones por archivo. La conexión que termina se queda con la mitad de la parte más grande que queda, así que ninguna espera sin trabajo. Las descargas continúan tras reiniciar y tras una caída de la red.
- **Vídeo.** Los flujos HLS y DASH se descargan sin nada adicional. Un paquete de vídeo opcional añade YouTube y otros sitios de vídeo, con calidades y tamaños a la vista, y listas de reproducción que marcas en una lista.
- **Extensión del navegador.** Chrome, Edge y Firefox envían las descargas con las cookies de la página, muestran los vídeos y flujos que reproduce una página y envían los enlaces del texto seleccionado.
- **Colas y programador.** Tantas colas como quieras, cada una con sus horas, límites de velocidad por cola o por descarga, un límite para ciertas horas y una hora de inicio para una sola descarga.
- **Comprueba lo que guarda.** Busca la suma de comprobación que publica el sitio y verifica el archivo. Análisis opcional con Microsoft Defender y Mark of the Web, para que SmartScreen lo siga revisando.
- **De un vistazo.** La línea junto a la lista muestra qué hace cada descarga: comprobar o descomprimir, esperar para reintentar, contar hacia su hora de inicio o avanzar fuera de la vista. Las terminadas muestran el tiempo empleado y la velocidad media. Unos sonidos cortos cuentan lo que ha pasado: terminó una descarga o una cola, una falló, un archivo parece peligroso; se pueden desactivar.
- **Trae tu lista.** Importa desde un archivo de sesión de aria2 o Motrix, un archivo de exportación de IDM, la base de datos de Gopeed, el JSON copiado de AB Download Manager un archivo de texto con enlaces o la lista de descargas de tu navegador. Eliges qué añadir; lo terminado llega como terminado y el resto en pausa.
- **Se adapta a tu equipo.** Las reglas de clasificación llevan los archivos a carpetas según su nombre, las descargas pueden pasar por un proxy HTTP o SOCKS5, y el historial permite encontrar y volver a descargar lo que quitaste. Los enlaces añadidos a la vez pueden quedar como un grupo con nombre en una sola fila, y los enlaces `ftps://` funcionan como los `ftp://`, pero cifrados.
- **No pierde el hilo.** La búsqueda encuentra una descarga por el título de la página de donde la sacaste y puede volver a abrirla. Los archivos de una versión de GitHub se pueden vigilar, con un aviso cuando sale una nueva.
- **Mando en el teléfono.** Downtrail para Android muestra en directo las descargas del PC, las pausa y reanuda, y envía enlaces al PC por tu propia red.

Todas las funciones están en [Funciones](docs/features.es.md).

<p><img src="assets/readme/route.svg" width="100%" alt=""></p>

## Capturas de pantalla

<p align="center"><img src="docs/screenshots/main-dark.png" alt="Ventana principal de Downtrail con el tema oscuro Graphite: tres descargas a unos 8,1 MB/s cada una, la lista con descargas fallidas, en pausa, en cola y terminadas, la barra lateral con biblioteca, categorías, etiquetas, vistas guardadas y la tarjeta de uso, y el panel de detalles con la gráfica de velocidad y 8 conexiones." width="100%"></p>

<table>
  <tr>
    <td width="50%"><img src="docs/screenshots/new-download.png" alt="Diálogo Nueva descarga: el enlace ya comprobado (3,19 GB, reanudable, multiconexión), con el nombre del archivo, la carpeta y «Más opciones» para las conexiones, la hora de inicio y la cola."></td>
    <td width="50%"><img src="docs/screenshots/context-menu.png" alt="Menú contextual de una descarga terminada, cada elemento con su icono y su atajo."></td>
  </tr>
  <tr>
    <td align="center">Los enlaces se comprueban antes de empezar; elige qué pasa al terminar</td>
    <td align="center">El clic derecho muestra lo que corresponde a esa descarga, con las acciones de copiar juntas</td>
  </tr>
  <tr>
    <td width="50%"><img src="docs/screenshots/usage.png" alt="Uso de descargas de los últimos 30 días: totales, media diaria, una barra por día, los sitios principales, tipos de archivo y horas de más actividad."></td>
    <td width="50%"><img src="docs/screenshots/settings.png" alt="Ajustes con un cuadro de búsqueda y sus páginas como paradas a la izquierda; está abierta la página General."></td>
  </tr>
  <tr>
    <td align="center">Cuánto descargaste, de dónde, qué y cuándo</td>
    <td align="center">Cada página de ajustes es una parada en el lateral, y la búsqueda encuentra cualquier opción</td>
  </tr>
  <tr>
    <td width="50%"><img src="docs/screenshots/proxy.png" alt="Ajustes de red: la elección de proxy como tres paradas en una línea (el de Windows, sin proxy, puesto a mano), con la dirección, el inicio de sesión opcional y los sitios que no usan el proxy."></td>
    <td width="50%"><img src="docs/screenshots/sorting-rules.png" alt="Página de reglas con tres reglas de clasificación, cada una con un patrón de nombre y su carpeta de destino."></td>
  </tr>
  <tr>
    <td align="center">Un proxy HTTP o SOCKS5, con sitios que lo evitan</td>
    <td align="center">Las reglas de clasificación llevan los archivos a carpetas según su nombre</td>
  </tr>
  <tr>
    <td colspan="2"><img src="docs/screenshots/history.png" alt="Ventana del historial: descargas quitadas con su sitio, fecha y tamaño, cada una con un botón para descargarla otra vez, y un cuadro de búsqueda."></td>
  </tr>
  <tr>
    <td colspan="2" align="center">El historial encuentra lo que quitaste y lo descarga otra vez</td>
  </tr>
  <tr>
    <td colspan="2"><img src="docs/screenshots/main-light.png" alt="Ventana principal con el tema claro Daylight, tres descargas en curso y el panel de detalles."></td>
  </tr>
  <tr>
    <td colspan="2" align="center">8 temas claros y oscuros; aquí, Daylight</td>
  </tr>
</table>

<p align="center"><img src="assets/readme/themes.svg" width="800" alt="Los ocho temas: Graphite, Midnight, Abyss, Ember, Daylight, Paper, Frost y High contrast."></p>

<p align="center"><a href="docs/video/downtrail-rebrand.mp4"><img src="docs/video/rebrand-preview.webp" alt="De ByteRush a Downtrail: el nuevo nombre, el nuevo icono y el diseño tipo plano de transporte, antes y después." width="800"></a></p>
<p align="center"><a href="docs/video/downtrail-rebrand.mp4">El cambio de nombre y de diseño, con sonido (MP4, 48 s)</a></p>

<p><img src="assets/readme/route.svg" width="100%" alt=""></p>

<a id="android-app"></a>

## Aplicación para Android

Downtrail para Android muestra y controla las descargas de tu PC. No descarga nada en el teléfono.

1. Descarga el [APK](https://github.com/smirsyad/downtrail/releases/download/v0.6.3/Downtrail-0.6.2-android.apk) en el teléfono y ábrelo. Android pide permiso para instalar desde tu navegador. Requiere Android 8 o posterior.
2. En el PC, activa **Configuración → Integración con el navegador → Controlar desde el teléfono** y elige **Emparejar un teléfono**. Si el Firewall de Windows pregunta, permite Downtrail en redes privadas.
3. En la aplicación, escanea el código QR. El teléfono debe estar en la misma red que el PC.

El teléfono solo habla con el PC con el que está emparejado, por una conexión cifrada y sin servidor en medio. Lo que recibe figura en la [política de privacidad](https://smirsyad.github.io/downtrail/privacy-policy.html) (en inglés).

<p><img src="assets/readme/route.svg" width="100%" alt=""></p>

<a id="browser-extension"></a>

## Extensión de navegador

La carpeta [extension/](extension) contiene una extensión Manifest V3 para Chrome, Edge, Brave, Opera y otros navegadores Chromium. Firefox (140 o posterior) usa un paquete con scripts de fondo en lugar de un service worker (ver abajo).

### Instalar (sin empaquetar)

**Chrome / Edge / Brave**
1. Abre `chrome://extensions` (o `edge://extensions`).
2. Activa el **Modo de desarrollador**.
3. Haz clic en **Cargar extensión sin empaquetar** y elige la carpeta: descomprime antes el [zip de la extensión](https://github.com/smirsyad/downtrail/releases/download/v0.6.3/downtrail-extension-chrome-0.1.19.zip) de la versión, o usa la carpeta `extension` del repositorio.
4. Fija el icono de Downtrail en la barra de herramientas.

**Firefox**

Instálalo desde [Firefox Add-ons](https://addons.mozilla.org/firefox/addon/downtrail/). Para probar una compilación desde el código fuente:
1. Abre `about:debugging#/runtime/this-firefox`.
2. Ejecuta `scripts\package-extension.ps1` (consulta [Empaquetado](docs/development.es.md#packaging-for-the-stores)), luego haz clic en **Load Temporary Add-on…** y elige `dist\downtrail-extension-firefox-<versión>.zip`.
3. Firefox pide permiso antes de dar acceso a los sitios; acéptalo para que la extensión llegue a la aplicación y lea las cookies.

La extensión se comunica con la aplicación en `http://127.0.0.1:15160`. Si cambias el puerto en la aplicación (Configuración → Integración), cámbialo también en las opciones de la extensión.

### Privacidad

- Los enlaces y las cookies solo se envían a la aplicación de tu propio equipo (`127.0.0.1`).
- Las cookies solo se envían al mandar un único enlace, solo para el sitio de ese enlace, y se pueden desactivar en las opciones.
- De la página solo se envían las sumas de los enlaces que se mandan, nunca su texto.
- La aplicación borra la cookie de una descarga de sus datos guardados cuando termina.
- Nada se descarga sin tu confirmación en la aplicación.

<a id="using-the-app"></a>

<p><img src="assets/readme/route.svg" width="100%" alt=""></p>

## Uso de la aplicación

- **Añadir**: `Ctrl+N`, el botón **Añadir**, pegar un enlace en cualquier parte de la ventana (`Ctrl+V`), o arrastrar enlaces o archivos de enlaces
- **Empezar desde el diálogo**: `Ctrl+Enter`
- **Buscar**: `Ctrl+F`
- **Selección**: clic, `Ctrl`+clic, `Shift`+clic, `Ctrl+A`; flechas, `Inicio`, `Fin`, `RePág`, `AvPág` para moverse, `Shift` + flechas para ampliar
- **Enter** o **doble clic** abre un archivo terminado (o pausa y reanuda uno en curso), **Espacio** pausa o reanuda la selección, **Ctrl+C** copia sus enlaces
- **Supr** quita la selección de la lista (los archivos se quedan), **Shift+Supr** también elimina los archivos, **Ctrl+Z** recupera lo recién quitado
- **Ctrl+Enter** muestra en su carpeta el archivo seleccionado
- **Ctrl+K** abre la paleta de comandos, **Ctrl+D** muestra u oculta el panel de detalles, **Ctrl+Q** abre Colas, **Ctrl+,** abre Configuración; **Ctrl +**, **Ctrl −**, **Ctrl 0** cambian el tamaño de la interfaz
- **Arrastra** filas a una cola de la barra lateral para moverlas; un archivo terminado arrastrado fuera de la ventana va al Explorador u otra aplicación
- **Clic derecho** en una fila para abrir, mostrar en carpeta, mostrar registro, reanudar, pausar, actualizar enlace, volver a descargar, mover a una cola, límite de velocidad, copiar enlace, comprobar de nuevo, copiar suma y eliminar
- **F1** (o `?`) muestra todos los atajos

Desde la línea de comandos o desde scripts:

```sh
Downtrail.exe --add https://example.com/file.zip      # un enlace (repite --add para más)
Downtrail.exe links.txt                               # todos los enlaces de un archivo de texto o acceso .url
curl -X POST http://127.0.0.1:15160/add -d '{"url":"https://example.com/file.zip"}'
Downtrail.exe https://example.com/file.zip --start --folder D:\Backups --name nightly.zip
Downtrail.exe --pause-all                             # o --resume-all
```

Opciones para los enlaces: `--folder`, `--name`, `--queue`, `--connections` (de 1 a 32), `--checksum` y `--start`. `--start` omite el diálogo Nueva descarga cuando activas **Configuración → Integración → Permitir que la línea de comandos inicie descargas sin preguntar**. Una opción errónea termina con el código 2.

Si Downtrail ya está abierto, los enlaces van a él; si no, arranca con ellos en el diálogo Nueva descarga. El instalador también añade Downtrail al menú **Enviar a** del Explorador (selecciona accesos `.url` o listas de enlaces → Enviar a → Downtrail).

<p><img src="assets/readme/route.svg" width="100%" alt=""></p>

## Más

- [Funciones](docs/features.es.md): todo lo que hace Downtrail, por áreas
- [Desarrollo](docs/development.es.md): compilar desde el código, el instalador, estructura del código, empaquetado de la extensión, cifras de rendimiento, añadir un idioma, la marca
- [Guía de diseño (PDF, en inglés)](docs/Downtrail-design-guideline.pdf): el sistema de señalización, iconos, colores, tipografía y movimiento

Downtrail está escrito en Rust. Sus funciones siguen a [AB Download Manager](https://github.com/amir1376/ab-download-manager), con un diseño propio. Hecho con **egui/eframe** (interfaz) y **tokio** + **reqwest** (red, TLS con rustls).

Hasta la versión 0.3.0, Downtrail se llamaba **ByteRush**; al actualizar se conservan la lista de descargas y la configuración.

<p><img src="assets/readme/route.svg" width="100%" alt=""></p>

## Licencia

[MIT](LICENSE)
