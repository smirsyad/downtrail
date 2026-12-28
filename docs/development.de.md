# Entwicklung

[← README](../README.de.md)

## Bauen

```sh
cargo run --release
cargo test
node scripts/check.js   # alles: cargo test sowie die Prüfungen für Erweiterung und Übersetzungen
```

Mit der Standard-Toolchain MSVC (Visual Studio Build Tools installiert) ist nichts weiter nötig. Mit der Toolchain `x86_64-pc-windows-gnu` MinGW-w64 installieren (zum Beispiel `winget install BrechtSanders.WinLibs.POSIX.MSVCRT`), [.cargo/config.example.toml](../.cargo/config.example.toml) nach `.cargo/config.toml` kopieren und die Pfade eintragen.

App-Daten (Downloadliste, Warteschlangen, Einstellungen) liegen in `%APPDATA%\Downtrail\Downtrail\data\state.json` (oder im portablen Modus in `data\` neben der exe). Während Downloads laufen, wird ihr Fortschritt alle 15 s in eine kleine `progress.json` daneben geschrieben, damit nicht jedes Mal die ganze Historie neu geschrieben wird.

### Installer

```powershell
winget install JRSoftware.InnoSetup   # einmalig; benötigt Inno Setup 6.7 oder neuer
scripts\build-installer.ps1           # baut die Release-exe, dann dist\Downtrail-<Version>-setup-x64.exe
```

Der Installer ([installer/downtrail.iss](../installer/downtrail.iss)):

- installiert für den aktuellen Benutzer ohne Administratorabfrage (`%LOCALAPPDATA%\Programs\Downtrail`) oder, wenn gewählt, für alle Benutzer unter Programme;
- legt eine Startmenü-Verknüpfung an (optional auch auf dem Desktop), die die Benachrichtigungs-ID der App trägt, damit Windows-Benachrichtigungen und die Gruppierung in der Taskleiste funktionieren;
- gibt es in 8 Sprachen, und er folgt dem hellen oder dunklen Modus von Windows;
- bittet ein laufendes Downtrail vor einem Update oder einer Deinstallation, zu speichern und sich zu beenden;
- fragt bei der Deinstallation, ob auch Downloadliste und Einstellungen gelöscht werden sollen (heruntergeladene Dateien werden nie angerührt).

Stille Installation: `Downtrail-<Version>-setup-x64.exe /VERYSILENT /CURRENTUSER`. Installer und portables ZIP enthalten [THIRD-PARTY-LICENSES.txt](../THIRD-PARTY-LICENSES.txt) (geöffnet über Einstellungen → Über); bei geänderten Abhängigkeiten mit `python scripts/gen-third-party-licenses.py` neu erzeugen. Die Grafiken des Assistenten entstehen aus dem Logo mit `scripts\render-installer-art.ps1`.

## Code-Aufbau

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

(Der Code-Aufbau bleibt auf Englisch, wie die Kommentare im Code.)

<a id="packaging-for-the-stores"></a>
## Paketieren für die Stores

```powershell
powershell -ExecutionPolicy Bypass -File scripts\package-extension.ps1
```

Das schreibt zwei ZIPs nach `dist\`, jedes mit dem Manifest, das sein Store erwartet:

| Datei | Hochladen bei | Unterschiede im Manifest |
|---|---|---|
| `downtrail-extension-chrome-<Version>.zip` | Chrome Web Store, Microsoft Edge Add-ons | Nur `background.service_worker`; Firefox-Schlüssel entfernt |
| `downtrail-extension-firefox-<Version>.zip` | addons.mozilla.org | `background.scripts`, Add-on-ID, `data_collection_permissions: none` |

Vor jedem Hochladen `version` in `extension/manifest.json` erhöhen; die Stores lehnen eine schon bekannte Version ab.

## Store-Eintrag

[store/](../store) enthält alles für die Einreichung: [Eintragstext, Begründungen der Berechtigungen und Angaben zur Datennutzung](../store/listing.md), die [Datenschutzerklärung](../store/privacy-policy.md) (plus eine [HTML-Fassung](../store/privacy-policy.html)) und die Bilder in `store/assets` (fünf Screenshots in 1280×800, Promo-Kacheln in 440×280 und 1400×560 sowie Store-Symbole). Die Bilder entstehen aus `store/src/*.html` mit `scripts\render-store-assets.ps1`.

<a id="performance"></a>
## Leistung

Downtrail soll auch mit langer Historie schnell bleiben. Gemessen mit simulierten 6–12 Monaten intensiver Nutzung (10.000 und 30.000 Downloads, mit Protokollen der unfertigen) unter Windows 11, ab Version 0.2.8:

| | 10.000 Downloads | 30.000 Downloads |
|---|---|---|
| Start bis zum Fenster | ~0,3 s | ~0,3–1,0 s |
| Arbeit der App pro Frame | 0,7–1,1 ms | 0,9–1,5 ms |
| CPU im Leerlauf (im Vordergrund / minimiert) | ~0–1 % / 0 % | ~0–1 % / 0 % |
| CPU mit 3 aktiven Downloads (Vordergrund / Hintergrund) | ~22–25 % / ~7 % eines Kerns | ~25 % / ~6 % |
| Statusdatei / Speicherzeit | 3,9 MB / 18 ms | 11,8 MB / 49 ms |

Wie:
- **Inkrementelle Zeilen:** Die Liste hält einen Cache der Anzeigezeilen und liest nur laufende oder geänderte Downloads neu ([src/ui/rows.rs](../src/ui/rows.rs)); ein app-weiter Änderungszähler meldet, wenn sich nichts geändert hat, sodass eine lange Historie pro Frame nichts kostet. Filter, Sortierung und Zähler der Seitenleiste werden nur neu berechnet, wenn sich etwas ändert, wovon sie abhängen, und nur sichtbare Zeilen werden animiert.
- **Frame-Taktung:** Neu gezeichnet wird nur, solange sich etwas bewegt, höchstens 60 fps im Vordergrund und 30 fps im Hintergrund. Ein minimiertes Fenster oder eines im Infobereich zeichnet gar nichts; Downloads laufen weiter, und das Fenster holt beim Wiederherstellen auf (gemessen 0,3 % CPU im Infobereich mit einem laufenden Download).
- **Infobereich ohne aktives Warten:** „In den Infobereich minimieren“ minimiert das Fenster und entfernt seine Taskleistenschaltfläche, statt es zu verstecken. eframe würde sonst mit 100 % CPU auf Neuzeichnungen warten, die Windows versteckten Fenstern nie schickt.
- **Renderer:** wgpu mit Vulkan, wenn die GPU es unterstützt, sonst Direct3D 12 (einschließlich WARP, Windows' Software-Renderer, auf PCs und VMs ohne nutzbare GPU), zuletzt OpenGL. Windows-OpenGL-Treiber warten aktiv auf den Bildschirm (gemessen etwa 100 % gegenüber 22 % eines Kerns bei 120 fps), daher nur als Rückfall. Startet ein Renderer nicht, startet sich Downtrail mit dem nächsten neu. Auf Laptops mit zwei Grafikchips wird der integrierte angefordert, damit die dedizierte GPU schlafen kann.
- **Speicher:** etwa 200 MB bei offenem Fenster (Task-Manager; etwa 260 MB mit 30.000 Downloads) und 2–20 MB minimiert oder im Infobereich, wo ungenutzter Speicher an Windows zurückgegeben wird. Schriften werden bei Bedarf von der Festplatte gelesen statt in den Speicher kopiert.
- **Schreibzugriffe:** Jede Verbindung puffert bis zu 256 KB und schreibt mindestens alle 150 ms, außerhalb der asynchronen Threads, damit viele schnelle Verbindungen nicht zu Tausenden kleiner Schreibvorgänge werden.
- **Speichern:** Fertige Downloads verwerfen ihre Teilekarte, die Statusdatei ist kompaktes JSON, und gespeichert wird außerhalb der asynchronen Threads. Der Fortschritt laufender Downloads wird alle 15 s gesichert, damit ein Absturz wenig kostet.

Diagnose (Umgebungsvariablen):
- `BYTERUSH_PERF=<Datei>` hängt alle 5 s Zeiten pro Abschnitt (Mittel, p95, Max.) und Gründe fürs Neuzeichnen an `<Datei>` an.
- `BYTERUSH_RENDERER=glow|vulkan|dx12` erzwingt einen Renderer; `BYTERUSH_SOFTWARE=1` nutzt den Software-Renderer von Windows.
- `BYTERUSH_DATA_DIR=<Ordner>` startet eine isolierte Kopie mit ihren Daten in diesem Ordner, neben einem installierten Downtrail, ohne es zu berühren (keine Übergabe an die laufende Instanz, keine Änderungen an „Mit Windows starten“). Praktisch zum Testen und Messen.
- Mit `BYTERUSH_PERF` protokolliert das Log auch Startschritte, die Zeit zwischen Frames (`ui.frame_gap`) und verspätete Frames („hitch“).
- `BYTERUSH_BENCH_STATE=<state.json> cargo test --release bench_history -- --ignored --nocapture` misst Lade- und Speicherzeit für eine bestimmte Historie.

## Sprachen

Die Texte der Oberfläche liegen in [locales/](../locales), eine JSON-Datei pro Sprache, beim Bauen eingebettet. So kommt eine Sprache hinzu:

1. `locales/en.json` nach `locales/<Code>.json` kopieren und die Werte übersetzen. Jeden `{Platzhalter}` beibehalten.
2. In [src/i18n.rs](../src/i18n.rs) eine Variante zu `Language` hinzufügen (`ALL`, `native_name`, `source` und `detect`).
3. `cargo test` ausführen. Ein Test schlägt fehl, wenn ein Schlüssel fehlt, überzählig oder leer ist oder andere Platzhalter als Englisch hat.

Chinesisch und Japanisch nutzen Windows-eigene Schriften (Microsoft YaHei, Yu Gothic) als Rückfall, sodass Dateinamen in diesen Schriften in jeder Sprache dargestellt werden.

## Marke

Das Logo ist ein schnell fallender Download-Pfeil mit Geschwindigkeitsstreifen, der auf einer Ablage landet, in einem Verlauf von Violett → Blau → Cyan (`#8B5CFF → #5B7CFF → #17C3F2`).

- Quelle: [assets/icon.svg](../assets/icon.svg)
- In der App zeigt es im Ruhezustand die Symbolgrafik und wechselt während Downloads zu einer Vektorzeichnung ([src/ui/widgets.rs](../src/ui/widgets.rs) `paint_logo`), deren Streifen nach unten strömen. Während des Downloads läuft hinter Logo und Schriftzug ein Warp-Sternenfeld: Sterne fliegen aus dem Pfeil, schneller mit mehr Tempo und zahlreicher mit mehr Verbindungen.
- Der Schriftzug ist „Down“ in der Textfarbe und „trail“ in der Akzentfarbe, folgt also dem in den Einstellungen gewählten Akzent; der Markenverlauf steht nur im Logo.
- Sonst bleibt die Oberfläche ruhig: Die Symbole der Seitenleiste sind einfarbig (der Akzent markiert das ausgewählte), Farbe steht für Zustände: Fortschritt, der Live-Punkt, Statusmarken.
- Die Standard-Akzentfarbe ist „Downtrail“-Indigo (`#6270FF`).

Alle Symbole (Fenster, `.exe`, Erweiterung) nach einer Änderung am SVG neu erzeugen:

```sh
cargo run --example gen_icons --features icons
```
