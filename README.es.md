<p align="center"><a href="README.md">English</a> · <a href="README.id.md">Bahasa Indonesia</a> · <b>Español</b> · <a href="README.de.md">Deutsch</a> · <a href="README.fr.md">Français</a> · <a href="README.zh-CN.md">简体中文</a> · <a href="README.ja.md">日本語</a></p>

<p align="center"><img src="assets/readme/logo.svg" width="112" alt="Logotipo de Downtrail"></p>

<h1 align="center">Downtrail</h1>
<p align="center">Un gestor de descargas rápido y multiconexión para el escritorio, con una interfaz animada y una extensión de navegador complementaria.</p>

Downtrail está escrito en Rust. Sus funciones siguen a [AB Download Manager](https://github.com/amir1376/ab-download-manager), con un diseño propio. Hecho con **egui/eframe** (interfaz) y **tokio** + **reqwest** (red, TLS con rustls).

Hasta la versión 0.3.0, Downtrail se llamaba **ByteRush**; al actualizar se conservan la lista de descargas y la configuración.

## Descarga

Downtrail 0.4.3 para Windows 10 y 11 (x64).

<table>
  <tr>
    <td width="33%" align="center" valign="top">
      <a href="https://github.com/smirsyad/downtrail/releases/download/v0.4.3/Downtrail-0.4.3-setup-x64.exe"><img src="assets/readme/installer.svg" width="64" alt=""></a><br>
      <b><a href="https://github.com/smirsyad/downtrail/releases/download/v0.4.3/Downtrail-0.4.3-setup-x64.exe">Instalador</a></b><br>
      <sub>8,2 MB. Añade Downtrail al menú Inicio y a Enviar a. Se actualiza desde Configuración → Acerca de.</sub>
    </td>
    <td width="33%" align="center" valign="top">
      <a href="https://github.com/smirsyad/downtrail/releases/download/v0.4.3/Downtrail-0.4.3-windows-x64.zip"><img src="assets/readme/portable.svg" width="64" alt=""></a><br>
      <b><a href="https://github.com/smirsyad/downtrail/releases/download/v0.4.3/Downtrail-0.4.3-windows-x64.zip">Zip portable</a></b><br>
      <sub>8,8 MB. Sin instalación: descomprime y ejecuta Downtrail.exe. Para una memoria USB, añade junto a él un archivo vacío llamado <code>portable</code>.</sub>
    </td>
    <td width="33%" align="center" valign="top">
      <a href="https://addons.mozilla.org/firefox/addon/downtrail/"><img src="assets/readme/browser-extension.svg" width="64" alt=""></a><br>
      <b><a href="https://addons.mozilla.org/firefox/addon/downtrail/">Complemento de Firefox</a></b><br>
      <sub>Desde Firefox Add-ons. Para Chrome, Edge y otros navegadores Chromium, descarga el <a href="https://github.com/smirsyad/downtrail/releases/download/v0.4.3/downtrail-extension-chrome-0.1.12.zip">zip de la extensión</a> (<a href="#install-unpacked">cómo instalarla</a>).</sub>
    </td>
  </tr>
</table>

¿Ya está instalado? Configuración → Acerca de → **Actualizar ahora** instala la última versión en el mismo lugar. Las versiones anteriores y las sumas de comprobación están en la [página de versiones](https://github.com/smirsyad/downtrail/releases).

## Funciones destacadas

- **Rápido.** Hasta 32 conexiones por archivo. La conexión que termina se queda con la mitad de la parte más grande que queda, así que ninguna espera sin trabajo. Las descargas continúan tras reiniciar y tras una caída de la red.
- **Vídeo.** Los flujos HLS y DASH se descargan sin nada adicional. Un paquete de vídeo opcional añade YouTube y otros sitios de vídeo, con calidades y tamaños a la vista, y listas de reproducción que marcas en una lista.
- **Extensión del navegador.** Chrome, Edge y Firefox envían las descargas con las cookies de la página, muestran los vídeos y flujos que reproduce una página y envían los enlaces del texto seleccionado.
- **Colas y programador.** Tantas colas como quieras, cada una con sus horas, límites de velocidad por cola o por descarga, un límite para ciertas horas y una hora de inicio para una sola descarga.
- **Comprueba lo que guarda.** Busca la suma de comprobación que publica el sitio y verifica el archivo. Análisis opcional con Microsoft Defender y Mark of the Web, para que SmartScreen lo siga revisando.
- **Añade lo que sea.** Pega muchos enlaces, indica un rango (`photo[001-120].jpg`), usa FTP o enlaces para compartir de Google Drive, Dropbox y SharePoint. Marca lo que quieras en una lista con tamaños y un cuadro de filtro.
- **Ordenado después.** Descomprime `.zip`, `.7z`, `.rar` y `.tar`. Categorías, etiquetas, vistas guardadas, una acción «Al terminar» por descarga y `Ctrl+K` para encontrar cualquier comando.
- **Privado.** Sin cuenta ni analítica. Las estadísticas de uso se quedan en tu PC, las contraseñas de los sitios van al Administrador de credenciales de Windows y el paquete de vídeo sigue desactivado hasta que lo actives.
- **Ligero.** Unos 200 MB con la ventana abierta, de 2 a 20 MB en la bandeja y sigue ágil con 30.000 descargas en la lista ([las cifras](docs/development.es.md#performance)).
- **Pensado para el uso diario.** 8 temas, un movimiento que explica lo que pasó (y se detiene con Reducir movimiento), 7 idiomas, compatibilidad con lectores de pantalla y modo portátil.
- **De un vistazo.** La línea junto a la lista muestra qué hace cada descarga: comprobar o descomprimir, esperar para reintentar, contar hacia su hora de inicio o avanzar fuera de la vista. Las terminadas muestran el tiempo empleado y la velocidad media, con un sonido opcional.

Todas las funciones están en [Funciones](docs/features.es.md).

<p align="center"><a href="docs/video/downtrail-highlights.mp4"><img src="docs/video/preview.webp" alt="Recorrido de 60 segundos por Downtrail: una conexión frente a ocho, la lista sobre su estela, el panel de detalles, elegir la calidad de un vídeo, todos los archivos de una página, colas y programador, consumo de descargas y el cambio entre tema oscuro y claro. Los textos del vídeo están en inglés." width="800"></a></p>
<p align="center"><a href="docs/video/downtrail-highlights.mp4">Ver con sonido (MP4, 60 s)</a></p>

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
    <td width="50%"><img src="docs/screenshots/settings.png" alt="Configuración con un cuadro de búsqueda y las pestañas General, Red, Apariencia, Integración, Reglas, Vídeo y Acerca de; la pestaña General está agrupada con encabezados: Aplicación (idioma, qué hace al cerrar, inicio con Windows, enlaces copiados) y Guardado de archivos."></td>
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

<a id="browser-extension"></a>
## Extensión de navegador

La carpeta [extension/](extension) contiene una extensión Manifest V3 para Chrome, Edge, Brave, Opera y otros navegadores Chromium. Firefox (140 o posterior) usa un paquete con scripts de fondo en lugar de un service worker (ver abajo).

Qué hace:

- **Captura descargas.** Al hacer clic en un enlace de descarga cuyo tipo está en la lista (zip, exe, mp4, pdf…) o que pesa más de 25 MB, se cancela la descarga del navegador y el enlace se abre en el diálogo *Nueva descarga* de Downtrail, con las cookies de la página. Si la aplicación no está abierta, el navegador descarga como siempre.
- **Menú contextual.** *Descargar enlace con Downtrail*, *Descargar contenido multimedia con Downtrail* (imágenes, vídeo, audio) y *Descargar todos los enlaces de esta página…*
- **Ventana emergente.** Muestra el estado de la conexión, un interruptor de captura, un cuadro para enviar un enlace y un botón para enviar todos los enlaces descargables de la página actual.
- **Vídeos y flujos de esta página.** La ventana emergente lista los archivos de vídeo que reproduce la página (también en reproductores incrustados) y los flujos que carga por fragmentos (HLS y DASH), cada uno con un botón Descargar; Downtrail descarga los flujos por sí mismo. Con el paquete de vídeo activado, **Enviar el vídeo de esta página** manda el enlace de la página para que Downtrail busque el vídeo. Los navegadores Chromium ocultan ese botón en YouTube; Firefox lo muestra.
- **Botón Descargar vídeo.** Junto a cada reproductor de vídeo de la página, nunca encima, con los colores de la página; × lo oculta y en las opciones se puede desactivar. Los navegadores Chromium no lo muestran en YouTube.
- **Enlaces de la selección.** Selecciona texto que contenga enlaces, haz clic derecho y elige *Descargar enlaces de la selección*.
- **Sumas de comprobación de la página.** Al enviar un enlace, o todos los de una página, busca en esa página la suma que aparece junto a cada enlace o en una línea con el nombre del archivo, y solo envía esos hashes para que Downtrail compruebe los archivos terminados. Si no puede saber qué hash corresponde a un archivo (varios junto a él, o uno compartido por dos enlaces), ese archivo se queda sin suma.
- **Página de opciones.** Puerto de la aplicación, tipos de archivo, tamaño mínimo, sitios excluidos y uso compartido de cookies.

<a id="install-unpacked"></a>
### Instalar (sin empaquetar)

**Chrome / Edge / Brave**
1. Abre `chrome://extensions` (o `edge://extensions`).
2. Activa el **Modo de desarrollador**.
3. Haz clic en **Cargar extensión sin empaquetar** y elige la carpeta: descomprime antes el [zip de la extensión](https://github.com/smirsyad/downtrail/releases/download/v0.4.3/downtrail-extension-chrome-0.1.12.zip) de la versión, o usa la carpeta `extension` del repositorio.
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

## Más

- [Funciones](docs/features.es.md): todo lo que hace Downtrail, por áreas
- [Desarrollo](docs/development.es.md): compilar desde el código, el instalador, estructura del código, empaquetado de la extensión, cifras de rendimiento, añadir un idioma, la marca

## Licencia

[MIT](LICENSE)
