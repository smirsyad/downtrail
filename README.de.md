<p align="center"><a href="README.md">English</a> · <a href="README.id.md">Bahasa Indonesia</a> · <a href="README.es.md">Español</a> · <b>Deutsch</b> · <a href="README.fr.md">Français</a> · <a href="README.zh-CN.md">简体中文</a> · <a href="README.ja.md">日本語</a></p>

<p align="center"><img src="assets/icon-256.png" width="112" alt="Downtrail-Logo"></p>

<h1 align="center">Downtrail</h1>
<p align="center">Ein schneller Download-Manager mit mehreren Verbindungen für den Desktop, mit animierter Oberfläche und passender Browser-Erweiterung.</p>

Downtrail ist in Rust geschrieben. Der Funktionsumfang orientiert sich am [AB Download Manager](https://github.com/amir1376/ab-download-manager), mit eigenem Design. Gebaut mit **egui/eframe** (Oberfläche) sowie **tokio** + **reqwest** (Netzwerk, TLS mit rustls).

Bis Version 0.3.0 hieß Downtrail **ByteRush**; beim Aktualisieren bleiben Downloadliste und Einstellungen erhalten.

## Download

Downtrail 0.4.0 für Windows 10 und 11 (x64).

<table>
  <tr>
    <td width="33%" align="center" valign="top">
      <a href="https://github.com/smirsyad/downtrail/releases/download/v0.4.0/Downtrail-0.4.0-setup-x64.exe"><img src="assets/readme/installer.svg" width="64" alt=""></a><br>
      <b><a href="https://github.com/smirsyad/downtrail/releases/download/v0.4.0/Downtrail-0.4.0-setup-x64.exe">Installer</a></b><br>
      <sub>7,8 MB. Trägt Downtrail ins Startmenü und in „Senden an“ ein. Aktualisiert sich über Einstellungen → Über.</sub>
    </td>
    <td width="33%" align="center" valign="top">
      <a href="https://github.com/smirsyad/downtrail/releases/download/v0.4.0/Downtrail-0.4.0-windows-x64.zip"><img src="assets/readme/portable.svg" width="64" alt=""></a><br>
      <b><a href="https://github.com/smirsyad/downtrail/releases/download/v0.4.0/Downtrail-0.4.0-windows-x64.zip">Portables ZIP</a></b><br>
      <sub>8,2 MB. Ohne Installation: entpacken und Downtrail.exe starten. Für einen USB-Stick eine leere Datei namens <code>portable</code> daneben anlegen.</sub>
    </td>
    <td width="33%" align="center" valign="top">
      <a href="https://addons.mozilla.org/firefox/addon/downtrail/"><img src="assets/readme/browser-extension.svg" width="64" alt=""></a><br>
      <b><a href="https://addons.mozilla.org/firefox/addon/downtrail/">Firefox-Add-on</a></b><br>
      <sub>Aus Firefox Add-ons. Für Chrome, Edge und andere Chromium-Browser gibt es das <a href="https://github.com/smirsyad/downtrail/releases/download/v0.4.0/downtrail-extension-chrome-0.1.10.zip">Erweiterungs-ZIP</a> (<a href="#install-unpacked">Installation</a>).</sub>
    </td>
  </tr>
</table>

Schon installiert? Einstellungen → Über → **Jetzt aktualisieren** installiert die neueste Version an derselben Stelle. Ältere Versionen und Prüfsummen stehen auf der [Release-Seite](https://github.com/smirsyad/downtrail/releases).

## Highlights

<p align="center"><a href="docs/video/downtrail-highlights.mp4"><img src="docs/video/preview.webp" alt="60-sekündiger Rundgang durch Downtrail: mehrere Verbindungen pro Datei, eine Verbindung gegen acht, der Detailbereich der Verbindungen, einen Download sofort oder zu einer festen Zeit starten, Warteschlangen und Zeitplaner, Designwechsel, Datenverbrauch sowie CPU- und Speicherbedarf. Die Texte im Video sind auf Englisch." width="800"></a></p>
<p align="center"><a href="docs/video/downtrail-highlights.mp4">Mit Ton ansehen (MP4, 60 s)</a></p>

## Screenshots

<p align="center"><img src="docs/screenshots/main-dark.png" alt="Hauptfenster von Downtrail im dunklen Design Graphite: drei Downloads mit je etwa 7,8 MB/s, die Liste mit fehlgeschlagenen, pausierten, wartenden und fertigen Downloads, die Seitenleiste mit Bibliothek, Kategorien, Tags, gespeicherten Ansichten und der Verbrauchskarte sowie der Detailbereich mit Geschwindigkeitsgrafik und 8 Verbindungen." width="100%"></p>

<table>
  <tr>
    <td width="50%"><img src="docs/screenshots/new-download.png" alt="Dialog „Neuer Download“: der geprüfte Link (3,19 GB, fortsetzbar, mehrere Verbindungen) mit der Auswahl, was danach passiert, Dateiname, optionaler Prüfsumme, Ordner, Verbindungen und Warteschlange."></td>
    <td width="50%"><img src="docs/screenshots/context-menu.png" alt="Kontextmenü eines fertigen Downloads, jeder Eintrag mit Symbol und Tastenkürzel."></td>
  </tr>
  <tr>
    <td align="center">Links werden vor dem Start geprüft; wähle, was nach dem Download passiert</td>
    <td align="center">Rechtsklick für jede Aktion, auch Tags und ein Tempolimit pro Download</td>
  </tr>
  <tr>
    <td width="50%"><img src="docs/screenshots/usage.png" alt="Download-Verbrauch der letzten 30 Tage: Summen, Tagesdurchschnitt, ein Balken pro Tag, die wichtigsten Seiten mit Durchschnittstempo, Dateitypen und aktivste Stunden."></td>
    <td width="50%"><img src="docs/screenshots/settings.png" alt="Einstellungen mit den Reitern Allgemein, Netzwerk, Darstellung, Integration, Regeln und Über; der Reiter Allgemein ist in Gruppen mit Überschriften geteilt: App (Sprache, Verhalten beim Schließen, Start mit Windows, kopierte Links), dann Dateien speichern."></td>
  </tr>
  <tr>
    <td align="center">Wie viel du heruntergeladen hast, woher, was und wann</td>
    <td align="center">Setzt nach Netzabbrüchen fort und wiederholt fehlgeschlagene Downloads; Seitenregeln haben einen eigenen Reiter</td>
  </tr>
  <tr>
    <td colspan="2"><img src="docs/screenshots/main-light.png" alt="Hauptfenster im hellen Design Daylight mit drei laufenden Downloads und dem Detailbereich."></td>
  </tr>
  <tr>
    <td colspan="2" align="center">8 helle und dunkle Designs; hier Daylight</td>
  </tr>
</table>

## Marke

Das Logo ist ein schnell fallender Download-Pfeil mit Geschwindigkeitsstreifen, der auf einer Ablage landet, in einem Verlauf von Violett → Blau → Cyan (`#8B5CFF → #5B7CFF → #17C3F2`).

- Quelle: [assets/icon.svg](assets/icon.svg)
- In der App zeigt es im Ruhezustand die Symbolgrafik und wechselt während Downloads zu einer Vektorzeichnung ([src/ui/widgets.rs](src/ui/widgets.rs) `paint_logo`), deren Streifen nach unten strömen. Während des Downloads läuft hinter Logo und Schriftzug ein Warp-Sternenfeld: Sterne fliegen aus dem Pfeil, schneller mit mehr Tempo und zahlreicher mit mehr Verbindungen.
- Der Schriftzug ist „Down“ in der Textfarbe und „trail“ in der Akzentfarbe, folgt also dem in den Einstellungen gewählten Akzent; der Markenverlauf steht nur im Logo.
- Sonst bleibt die Oberfläche ruhig: Die Symbole der Seitenleiste sind einfarbig (der Akzent markiert das ausgewählte), Farbe steht für Zustände: Fortschritt, der Live-Punkt, Statusmarken.
- Die Standard-Akzentfarbe ist „Downtrail“-Indigo (`#6270FF`).

Alle Symbole (Fenster, `.exe`, Erweiterung) nach einer Änderung am SVG neu erzeugen:

```sh
cargo run --example gen_icons --features icons
```

## Funktionen

| Bereich | Was es tut |
|---|---|
| **Herunterladen** | |
| Downloads mit mehreren Verbindungen | Teilt eine Datei in bis zu 32 Teile, die parallel über getrennte HTTP/1.1-Verbindungen geladen werden (HTTP/2 würde sie in eine einzige zwängen), und schreibt sie direkt an ihre Position in einer vorab dimensionierten Sparse-Datei, sodass ein großer Download nicht auf die Festplatte wartet |
| Dynamisches Aufteilen | Ist eine Verbindung fertig, übernimmt sie die Hälfte des größten verbleibenden Teils, sodass gegen Ende keine Verbindung untätig bleibt |
| Rücksicht auf Limits | Bei `429`/`503` reduziert die App die Zahl der Verbindungen, statt abzubrechen; der abgelehnte Teil wird von einer freien Verbindung übernommen |
| Pausieren / Fortsetzen | Der Fortschritt wird pro Teil gespeichert; jeder Teil macht dort weiter, wo er aufgehört hat, auch nach einem Neustart der App. Hat sich die Datei auf dem Server inzwischen geändert, beginnt der Download neu, statt zwei Versionen zu mischen |
| Wiederholungen | Exponentielles Warten pro Verbindung; eine Verbindung, die weiter vorankommt, setzt ihren Zähler zurück |
| Fortsetzen, wenn das Netz zurück ist | Downloads, die wegen eines Netzausfalls gestoppt sind, laufen von selbst weiter, sobald es wieder da ist (standardmäßig an) |
| Fehlgeschlagene Downloads wiederholen | Ein durch einen Serverfehler (5xx, Ratenlimit) gestoppter Download wird nach 2, 5 und 10 Minuten erneut versucht, bis zu 3-mal, auch über einen Neustart hinweg (standardmäßig an). Die Liste zeigt, wann, und die Statusleiste zählt sie |
| Schutz bei voller Festplatte | Hat ein Laufwerk nur noch 300 MB frei, pausieren Downloads mit einer Benachrichtigung, statt mittendrin abzubrechen |
| Getaktete Verbindungen und Akku | Einstellungen → Allgemein: weiterlaufen, auf 1 MB/s drosseln oder pausieren; pausierte Downloads laufen weiter, sobald du wieder im unbegrenzten WLAN oder am Netzteil bist. Die Statusleiste zeigt, wann das gilt |
| PC wach halten | Solange ein Download läuft, wechselt Windows nicht von selbst in den Energiesparmodus; der Bildschirm schaltet sich trotzdem ab (Einstellungen → Allgemein, standardmäßig an) |
| Server ohne Range-Unterstützung | Werden automatisch erkannt; dann wird über eine einzige Verbindung geladen |
| FTP | `ftp://`-Links (anonym oder mit Anmeldung im Link): Größe und Fortsetzbarkeit werden zuerst geprüft, und die Datei kommt über mehrere Verbindungen, wenn der Server es erlaubt |
| Browser-Sitzungen | Von der Erweiterung gesendete Downloads nutzen Cookies, Referrer und User-Agent der Seite; lehnt ein Server diese Header ab, versucht die App es nur mit dem Cookie erneut |
| **Steuerung** | |
| Tempolimits | Ein globales Limit (Klick auf das Tempo in der Statusleiste oder Einstellungen → Netzwerk), ein Limit für bestimmte Stunden und Tage (zum Beispiel während der Arbeit; Einstellungen → Netzwerk), ein Limit pro Warteschlange, geteilt von ihren laufenden Downloads (Warteschlangen; die Statusleiste zeigt, wann es gilt), und ein Limit pro Download (Rechtsklick → Tempolimit) |
| Warteschlangen und Zeitplan | Beliebig viele Warteschlangen, jede mit Limit für „gleichzeitige Downloads“, Start-/Stoppzeiten und Wochentagen |
| Start zur Uhrzeit | Ein einzelner Download kann auf seine eigene Uhrzeit warten (Neuer Download → Zur Uhrzeit); eine Zeit, die bei ausgeschaltetem PC verstrichen ist, startet beim nächsten Programmstart |
| Nach einem Fehler | Alle fehlgeschlagenen Downloads auf einmal wiederholen, über die Statusleiste oder Strg+K |
| Öffnen mit… | Rechtsklick auf eine fertige Datei, um sie über die Windows-Auswahl mit einem anderen Programm zu öffnen |
| Wenn alle Downloads fertig sind | Taskleistenmenü: nichts tun, Energie sparen oder herunterfahren, sobald alles fertig ist |
| Vorhandene Dateien | Beide behalten (die neue wird umbenannt) oder ersetzen; pro Download im Dialog „Neuer Download“ wählbar, mit Standard unter Einstellungen → Allgemein |
| Seitenregeln und Anmeldungen | Einstellungen → Regeln: eigener Ordner, Verbindungen, Tempolimit und Warteschlange für eine Website, angewendet im Dialog „Neuer Download“ (der anzeigt, wenn eine Regel gilt). Eine Regel kann eine Anmeldung für Seiten und FTP-Server speichern, die eine verlangen; das Passwort liegt in der Windows-Anmeldeinformationsverwaltung und wird nur an diese Seite gesendet |
| Löschen | „Mit Datei löschen“ verschiebt Dateien in den Papierkorb (Einstellungen → Allgemein kann endgültig löschen); das Entfernen aus der Liste lässt sich rückgängig machen |
| Prüfsummen | Downtrail findet die Prüfsumme, die die Seite eines Downloads veröffentlicht (Server-Header, Dateien im Stil von `SHA256SUMS` neben dem Download, das SHA-256 pro Asset bei GitHub oder den Hash, den die Downloadseite neben dem Link zeigt, gelesen von der Erweiterung), oder nimmt eine eingefügte, und prüft die fertige Datei. Liste, Detailbereich und eine Benachrichtigung zeigen das Ergebnis und die Herkunft; bei Abweichung gibt es erneutes Herunterladen oder Löschen; per Rechtsklick erneut prüfen oder die Prüfsumme kopieren. Schaltbar unter Einstellungen → Allgemein |
| Virenscan | Optional: Microsoft Defender scannt jede fertige Datei, und Downtrail warnt bei einem Fund. Der Scan läuft auf deinem PC |
| Mark of the Web | Fertige Dateien werden wie im Browser als aus dem Internet stammend markiert, sodass SmartScreen und die geschützte Ansicht von Office sie prüfen, bevor sie laufen oder sich öffnen. Aus einem markierten Archiv entpackte Dateien bekommen die Markierung auch |
| Archive entpacken | Optional (Einstellungen → Allgemein): eine fertige `.zip`, `.7z`, `.rar`, `.tar` oder `.tar.gz` wird in einen gleichnamigen Ordner entpackt und auf Wunsch danach gelöscht; ein Archiv mit falscher Prüfsumme wird nicht entpackt, und nichts wird außerhalb des neuen Ordners geschrieben |
| **Downloads hinzufügen** | |
| Dateiinfos vorab | Der Dialog „Neuer Download“ holt Name, Größe und Fortsetzbarkeit vor dem Start und warnt vor Duplikaten |
| Mehrere auf einmal | Viele Links auf einmal einfügen, Links oder Linkdateien aufs Fenster ziehen oder Downtrail in anderen Apps kopierte Links anbieten lassen. Mehrere Links erscheinen als Liste zum Ankreuzen, mit der Größe jeder Datei, einem Filterfeld, Filtern nach Typ und bereits vorhandenen Links als „Schon hinzugefügt“ markiert |
| Links aus einem Bereich | `photo[001-120].jpg` (oder `[a-z]`) wird zu allen Links im Bereich, im Dialog gezählt (bis zu 1.000 auf einmal) |
| Namensvorlagen | Einstellungen → Allgemein: benennt Downloads, die du nicht selbst benennst, aus `{name}`, `{ext}`, `{date}`, `{site}` und `{n}`, mit Vorschau im Dialog |
| Wenn er fertig ist | Pro Download: öffnen, im Ordner zeigen oder einen eigenen Befehl ausführen (`{file}`, `{folder}`, `{name}`; nur wenn Befehle in den Einstellungen erlaubt sind) |
| Befehlszeile und „Senden an“ | `Downtrail.exe --add <Link>`, Linklisten und `.url`-Verknüpfungen sowie **Senden an → Downtrail** im Explorer (siehe [Die App benutzen](#using-the-app)) |
| Kategorien | Archive, Dokumente, Musik, Programme, Video, Bilder, Sonstiges; auf Wunsch landet jeder Typ in einem eigenen Unterordner, mit änderbaren Ordnernamen (Einstellungen → Allgemein) |
| **Video** | |
| Streams (HLS und DASH) | Der Link zu einer `.m3u8`- oder `.mpd`-Playlist wird von Downtrail selbst heruntergeladen, mit eigenen Verbindungen, Tempolimits, Pause und Fortsetzen: Qualität wählen, dann werden die Teile mehrere gleichzeitig geholt und der Reihe nach geschrieben. Verschlüsselte (AES-128) und fMP4-Streams funktionieren. HLS-Teile ergeben eine einzelne `.ts`-Datei; eine getrennte Tonspur fügt das ffmpeg des Videopakets hinzu. Ein Livestream oder ein geschützter Stream (DRM) wird in klaren Worten abgelehnt. Es braucht nichts Zusätzliches, und die Browser-Erweiterung listet die Streams einer Seite in ihrem Popup |
| Videoseiten (Videopaket) | Optional und standardmäßig aus (Einstellungen → Video). Beim Einschalten zeigt Downtrail, was geladen wird, und holt dann [yt-dlp](https://github.com/yt-dlp/yt-dlp), einen LGPL-Build von [ffmpeg](https://github.com/BtbN/FFmpeg-Builds) und [Deno](https://github.com/denoland/deno) (etwa 150 MB), jeweils geprüft mit dem SHA-256, das die Version veröffentlicht; Programme, die schon auf dem PC sind, lassen sich stattdessen nutzen. Den Link einer Videoseite von YouTube, Vimeo oder anderswo einfügen, und „Neuer Download“ zeigt Titel, Länge und eine Qualitätsliste mit Größen (MP4 bevorzugt); das Video wird zu einer normalen Zeile mit Fortschritt, Pause, Fortsetzen, Warteschlangen, Zeitplaner, Tempolimits und „Wenn fertig“. Playlists und Kanäle öffnen sich als Liste zum Ankreuzen, je 200 mit **200 weitere laden**. Ist das Paket aus, wird nichts geladen, und der Link einer Videoseite bekommt nur eine ruhige Zeile dazu. Die Programme laufen für sich, ohne Konsolenfenster, und enden mit Downtrail. Beim Ausschalten bleiben sie, bis du **Heruntergeladene Programme entfernen** wählst |
| Grenzen | DRM-geschützte Dienste (Netflix, Disney+, Spotify und ähnliche) lassen sich nicht herunterladen, und Livestreams werden nicht unterstützt. Beachte die Bedingungen der Seite und das Recht an deinem Wohnort |
| **Im Alltag** | |
| Die Liste | Nach Hinzufügedatum sortiert und gruppiert in Heute, Gestern, Diese Woche und Älter (Klick auf eine Überschrift klappt sie ein). Fertige Dateien zeigen ihr Windows-Symbol, die Suche hebt Treffer hervor, und mehrere ausgewählte Zeilen zeigen eine Leiste mit Gesamtgröße und Aktionen für alle |
| Verbrauchsseite | Klick auf die Verbrauchskarte unten in der Seitenleiste oder über Strg+K: wie viel in den letzten 7 Tagen, 30 Tagen oder 12 Monaten geladen wurde, die wichtigsten Seiten (mit Durchschnittstempo), Dateitypen und aktivste Stunden. Wird nur auf deinem PC gezählt |
| Detailbereich | Öffnet sich unter der Liste für den ausgewählten Download (`Strg+D` blendet ihn ein und aus; am Rand ziehen ändert die Höhe), mit Größe und Fortschritt oder Endzeit neben dem Status. **Info** (Tempografik mit Spitzenwert, Größen, Restzeit oder Endzeit, Verbindungskarte), **Verbindungen** (Bereich, Fortschritt und Zustand jedes Teils) und **Protokoll** (was mit dem Download geschah: Wiederholungen, Drosselung, Prüfsummen- und Scanergebnisse; unfertige Downloads behalten ihre letzten 50 Zeilen über Neustarts hinweg). Lange Links und Pfade werden in der Mitte gekürzt, damit der Dateiname sichtbar bleibt. Fehlerbenachrichtigungen und das Kontextmenü bieten **Protokoll zeigen** |
| Seitenleiste | Bibliothek, Kategorien und Warteschlangen, jeweils mit Anzahl (Nullen verblassen). Tags und gespeicherte Ansichten haben eigene Abschnitte. Warteschlangen zeigen, was sie tun („Läuft · 2 von 3“, „Startet 02:00“, ein Limit); Downloads darauf ziehen verschiebt sie; **+** legt eine neue an. Ein Ring um *Lädt herunter* füllt sich mit dem Gesamtfortschritt. Pfeiltasten wechseln zwischen Einträgen, `Enter` öffnet einen |
| Obere Leiste | Hinzufügen, fortsetzen / pausieren / entfernen (ohne Auswahl: **Alle fortsetzen** und **Alle pausieren**), die aktuelle Warteschlange mit Namen, Suche mit Trefferzahl („3 von 120“), Filter, der Schalter für den Detailbereich, Warteschlangen (`Strg+Q`) und Einstellungen |
| Tags | Downloads über das Kontextmenü taggen („Arbeit“, „Kurs“); Tags erscheinen in der Seitenleiste und im Detailbereich, und die Suche findet sie (`#Arbeit` sucht nur den Tag) |
| Filter und Ansichten | Der Trichter neben dem Suchfeld filtert nach Größe, Hinzufügedatum und Seite, kombiniert mit Seitenleiste und Suche; **Ansicht speichern** legt die Kombination unter einem Namen in der Seitenleiste ab |
| Befehlspalette | **Strg+K**: einen Teil eines Befehls, eines Orts (Warteschlange, Kategorie, Tag, Ansicht), ein Design oder einen Dateinamen eingeben und Enter drücken |
| Statusleiste | Gesamttempo und Limit (Klick zum Ändern; ein Zeitlimit zeigt, bis wann), aktive, wartende und fertige Downloads (Klick filtert die Liste), Restzeit, die nächste geplante Warteschlange, freier Speicher (Klick öffnet den Ordner) und der Zustand der Browser-Integration |
| Export und Import | Einstellungen → Allgemein: Downloadliste, Warteschlangen und Einstellungen in einer Datei, als Sicherung oder für einen anderen PC |
| Designs | 8 Designs (Graphite, Midnight, Abyss, Ember, Daylight, Paper, Frost, Hoher Kontrast) plus *System folgen* und sechs Akzentfarben; beim Wechsel blendet die ganze Oberfläche über. `Strg +` / `Strg −` ändern die Größe der Oberfläche |
| Sprachen | English, Bahasa Indonesia, Español, Deutsch, Français, 简体中文, 日本語; folgt standardmäßig der Systemsprache |
| Infobereich | Beim Schließen des Fensters wird einmal gefragt, ob in den Infobereich minimiert (Downloads laufen weiter, Browser-Links kommen weiter an) oder beendet werden soll; die Wahl wird gespeichert und ist unter Einstellungen → Allgemein änderbar. Das Menü im Infobereich bietet alle pausieren/fortsetzen, letzte Downloads und *Wenn alle Downloads fertig sind*, und die Taskleistenschaltfläche zeigt Gesamtfortschritt und Anzahl laufender Downloads. Ihre Vorschau hat Schaltflächen **Alle pausieren** / **Alle fortsetzen**, und per Rechtsklick gibt es Neuer Download, Kopierten Link herunterladen und Downloadordner öffnen |
| Mit Windows starten | Optional (Einstellungen → Allgemein): Downtrail öffnet sich bei der Anmeldung, standardmäßig direkt im Infobereich (*Minimiert starten*). Nutzt den Run-Eintrag des Benutzers, erscheint daher auch unter Autostart im Task-Manager, und ein Ausschalten dort wird respektiert |
| Bildschirmleser | Liste, Symbolleiste, Seitenleiste, Statusleiste, Detailbereich, Dialoge und Einstellungen haben Namen und Zustände für die Sprachausgabe und NVDA, und Benachrichtigungen werden beim Erscheinen vorgelesen |
| Portabler Modus | Eine leere Datei namens `portable` neben `Downtrail.exe` legen, dann landen alle Daten in einem Ordner `data` daneben (für USB-Sticks) |
| Updates | Einstellungen → Über zeigt, wenn eine neuere Version auf GitHub ist (beim Start und einmal täglich, abschaltbar). **Jetzt aktualisieren** lädt den Installer, prüft ihn, installiert ihn und startet Downtrail neu; **Änderungen** zeigt die Versionshinweise |
| Kompakte Titelleiste | Standardmäßig an: Die Titelleiste des Systems wird durch eine eigene mit Minimieren/Maximieren/Schließen ersetzt, Ziehen zum Verschieben, Doppelklick zum Maximieren und Ränder zum Ändern der Größe |

Bewegung zeigt Ursache und Wirkung: Sterne strömen hinter dem Logo, während du lädst, Dialoge wachsen aus der Stelle, an der du geklickt hast, eine Karte fliegt von **Herunterladen** in die neue Zeile, entfernte Zeilen fliegen in den Papierkorb, Abspielen und Pause gehen ineinander über, ein Prüfsummenergebnis erscheint wie ein Stempel, ein neues Höchsttempo bekommt ein „Neuer Rekord“-Glitzern, und Symbole reagieren leicht auf Zeiger und Klicks. Jede Animation läuft über [src/ui/anim.rs](src/ui/anim.rs), daher steuert **Einstellungen → Darstellung → Animationstempo / Bewegung reduzieren** alle. Sind die Animationseffekte in Windows ausgeschaltet, ist „Bewegung reduzieren“ von selbst an.

<a id="browser-extension"></a>
## Browser-Erweiterung

Der Ordner [extension/](extension) enthält eine Manifest-V3-Erweiterung für Chrome, Edge, Brave, Opera und andere Chromium-Browser. Firefox (ab 140) nutzt ein Paket mit Hintergrundskripten statt eines Service Workers (siehe unten).

Was sie tut:

- **Fängt Downloads ab.** Klickst du einen Downloadlink, dessen Typ in der Liste steht (zip, exe, mp4, pdf …) oder der größer als 25 MB ist, wird der Browser-Download abgebrochen und der Link im Dialog *Neuer Download* von Downtrail geöffnet, samt Cookies der Seite. Läuft die App nicht, lädt der Browser wie gewohnt.
- **Kontextmenü.** *Link mit Downtrail herunterladen*, *Medien mit Downtrail herunterladen* (Bilder, Video, Audio) und *Alle Links dieser Seite herunterladen …*
- **Popup.** Zeigt den Verbindungsstatus, einen Schalter fürs Abfangen, ein Feld zum Senden eines Links und eine Schaltfläche, die alle herunterladbaren Links der aktuellen Seite sendet.
- **Videos und Streams auf dieser Seite.** Das Popup listet die Videodateien, die die Seite abspielt (auch in eingebetteten Playern), und die Streams, die sie in Stücken lädt (HLS und DASH), jeweils mit einer Download-Schaltfläche; Downtrail holt Streams selbst. Bei eingeschaltetem Videopaket schickt **Video dieser Seite senden** den Link der Seite, damit Downtrail das Video findet. Chromium-Browser blenden diese Schaltfläche auf YouTube aus; Firefox zeigt sie.
- **Links in der Auswahl.** Text mit Links markieren, rechtsklicken und *Links in der Auswahl herunterladen* wählen.
- **Prüfsummen von der Seite.** Beim Senden eines Links oder aller Links einer Seite sucht sie auf der Seite nach der Prüfsumme neben jedem Link oder in einer Zeile mit dem Dateinamen und gibt nur diese Hashes weiter, damit Downtrail die fertigen Dateien prüfen kann. Ist unklar, welcher Hash zu einer Datei gehört (mehrere daneben oder einer für zwei Links), bekommt die Datei keinen.
- **Optionsseite.** Port der App, Dateitypen, Größenschwelle, ausgenommene Seiten und Cookie-Weitergabe.

<a id="install-unpacked"></a>
### Installieren (entpackt)

**Chrome / Edge / Brave**
1. `chrome://extensions` (oder `edge://extensions`) öffnen.
2. Den **Entwicklermodus** einschalten.
3. **Entpackte Erweiterung laden** klicken und den Ordner wählen: vorher das [Erweiterungs-ZIP](https://github.com/smirsyad/downtrail/releases/download/v0.4.0/downtrail-extension-chrome-0.1.10.zip) aus dem Release entpacken, oder den Ordner `extension` des Repositorys nehmen.
4. Das Downtrail-Symbol an die Symbolleiste anheften.

**Firefox**

Aus [Firefox Add-ons](https://addons.mozilla.org/firefox/addon/downtrail/) installieren. Um stattdessen einen Build aus dem Quellcode auszuprobieren:
1. `about:debugging#/runtime/this-firefox` öffnen.
2. `scripts\package-extension.ps1` ausführen (siehe [Paketieren](#packaging-for-the-stores)), dann **Load Temporary Add-on…** klicken und `dist\downtrail-extension-firefox-<Version>.zip` wählen.
3. Firefox fragt vor dem Zugriff auf Seiten nach; erlaube ihn, damit die Erweiterung die App erreicht und Cookies lesen kann.

Die Erweiterung spricht mit der App über `http://127.0.0.1:15160`. Wenn du den Port in der App änderst (Einstellungen → Integration), ändere ihn auch in den Optionen der Erweiterung.

<a id="packaging-for-the-stores"></a>
### Paketieren für die Stores

```powershell
powershell -ExecutionPolicy Bypass -File scripts\package-extension.ps1
```

Das schreibt zwei ZIPs nach `dist\`, jedes mit dem Manifest, das sein Store erwartet:

| Datei | Hochladen bei | Unterschiede im Manifest |
|---|---|---|
| `downtrail-extension-chrome-<Version>.zip` | Chrome Web Store, Microsoft Edge Add-ons | Nur `background.service_worker`; Firefox-Schlüssel entfernt |
| `downtrail-extension-firefox-<Version>.zip` | addons.mozilla.org | `background.scripts`, Add-on-ID, `data_collection_permissions: none` |

Vor jedem Hochladen `version` in `extension/manifest.json` erhöhen; die Stores lehnen eine schon bekannte Version ab.

### Store-Eintrag

[store/](store) enthält alles für die Einreichung: [Eintragstext, Begründungen der Berechtigungen und Angaben zur Datennutzung](store/listing.md), die [Datenschutzerklärung](store/privacy-policy.md) (plus eine [HTML-Fassung](store/privacy-policy.html)) und die Bilder in `store/assets` (fünf Screenshots in 1280×800, Promo-Kacheln in 440×280 und 1400×560 sowie Store-Symbole). Die Bilder entstehen aus `store/src/*.html` mit `scripts\render-store-assets.ps1`.

### Datenschutz

- Links und Cookies gehen nur an die App auf deinem eigenen Computer (`127.0.0.1`).
- Cookies werden nur beim Senden eines einzelnen Links gesendet, nur für die Seite dieses Links, und lassen sich in den Optionen abschalten.
- Von der Seite selbst werden nur die Prüfsummen der gesendeten Links weitergegeben, nie ihr Text.
- Die App entfernt das Cookie eines Downloads aus ihren gespeicherten Daten, sobald er fertig ist.
- Nichts wird ohne deine Bestätigung in der App heruntergeladen.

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
- **Inkrementelle Zeilen:** Die Liste hält einen Cache der Anzeigezeilen und liest nur laufende oder geänderte Downloads neu ([src/ui/rows.rs](src/ui/rows.rs)); ein app-weiter Änderungszähler meldet, wenn sich nichts geändert hat, sodass eine lange Historie pro Frame nichts kostet. Filter, Sortierung und Zähler der Seitenleiste werden nur neu berechnet, wenn sich etwas ändert, wovon sie abhängen, und nur sichtbare Zeilen werden animiert.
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

Die Texte der Oberfläche liegen in [locales/](locales), eine JSON-Datei pro Sprache, beim Bauen eingebettet. So kommt eine Sprache hinzu:

1. `locales/en.json` nach `locales/<Code>.json` kopieren und die Werte übersetzen. Jeden `{Platzhalter}` beibehalten.
2. In [src/i18n.rs](src/i18n.rs) eine Variante zu `Language` hinzufügen (`ALL`, `native_name`, `source` und `detect`).
3. `cargo test` ausführen. Ein Test schlägt fehl, wenn ein Schlüssel fehlt, überzählig oder leer ist oder andere Platzhalter als Englisch hat.

Chinesisch und Japanisch nutzen Windows-eigene Schriften (Microsoft YaHei, Yu Gothic) als Rückfall, sodass Dateinamen in diesen Schriften in jeder Sprache dargestellt werden.

<a id="using-the-app"></a>
## Die App benutzen

- **Hinzufügen**: `Strg+N`, die Schaltfläche **Hinzufügen**, einen Link irgendwo im Fenster einfügen (`Strg+V`) oder Links bzw. Linkdateien aufs Fenster ziehen
- **Im Dialog starten**: `Strg+Enter`
- **Suchen**: `Strg+F`
- **Auswahl**: Klick, `Strg`+Klick, `Umschalt`+Klick, `Strg+A`; Pfeiltasten, `Pos1`, `Ende`, `Bild↑`, `Bild↓` bewegen, `Umschalt` + Pfeile erweitern
- **Enter** oder **Doppelklick** öffnet eine fertige Datei (oder pausiert und setzt eine laufende fort), **Leertaste** pausiert oder setzt die Auswahl fort, **Strg+C** kopiert ihre Links
- **Entf** entfernt die Auswahl aus der Liste (Dateien bleiben), **Umschalt+Entf** löscht auch die Dateien
- **Strg+K** öffnet die Befehlspalette, **Strg+D** blendet den Detailbereich ein und aus, **Strg+Q** öffnet die Warteschlangen, **Strg+,** die Einstellungen; **Strg +**, **Strg −**, **Strg 0** ändern die Größe der Oberfläche
- Zeilen auf eine Warteschlange in der Seitenleiste **ziehen**, um sie dorthin zu verschieben; eine fertige Datei, die aus dem Fenster gezogen wird, landet im Explorer oder einer anderen App
- **Rechtsklick** auf eine Zeile für Öffnen, Im Ordner zeigen, Protokoll zeigen, Fortsetzen, Pausieren, Link erneuern, Erneut herunterladen, In Warteschlange verschieben, Tempolimit, Link kopieren, Datei erneut prüfen, Prüfsumme kopieren und Löschen
- **F1** (oder `?`) listet alle Tastenkürzel

Von der Befehlszeile oder aus Skripten:

```sh
Downtrail.exe --add https://example.com/file.zip      # ein Link (für mehr --add wiederholen)
Downtrail.exe links.txt                               # alle Links einer Textdatei oder .url-Verknüpfung
curl -X POST http://127.0.0.1:15160/add -d '{"url":"https://example.com/file.zip"}'
```

Läuft Downtrail schon, gehen die Links dorthin; sonst startet es mit ihnen im Dialog „Neuer Download“. Der Installer fügt Downtrail außerdem dem Explorer-Menü **Senden an** hinzu (`.url`-Verknüpfungen oder Linklisten markieren → Senden an → Downtrail).

## Bauen

```sh
cargo run --release
cargo test
```

Mit der Standard-Toolchain MSVC (Visual Studio Build Tools installiert) ist nichts weiter nötig. Mit der Toolchain `x86_64-pc-windows-gnu` MinGW-w64 installieren (zum Beispiel `winget install BrechtSanders.WinLibs.POSIX.MSVCRT`), [.cargo/config.example.toml](.cargo/config.example.toml) nach `.cargo/config.toml` kopieren und die Pfade eintragen.

App-Daten (Downloadliste, Warteschlangen, Einstellungen) liegen in `%APPDATA%\Downtrail\Downtrail\data\state.json` (oder im portablen Modus in `data\` neben der exe). Während Downloads laufen, wird ihr Fortschritt alle 15 s in eine kleine `progress.json` daneben geschrieben, damit nicht jedes Mal die ganze Historie neu geschrieben wird.

### Installer

```powershell
winget install JRSoftware.InnoSetup   # einmalig; benötigt Inno Setup 6.7 oder neuer
scripts\build-installer.ps1           # baut die Release-exe, dann dist\Downtrail-<Version>-setup-x64.exe
```

Der Installer ([installer/downtrail.iss](installer/downtrail.iss)):

- installiert für den aktuellen Benutzer ohne Administratorabfrage (`%LOCALAPPDATA%\Programs\Downtrail`) oder, wenn gewählt, für alle Benutzer unter Programme;
- legt eine Startmenü-Verknüpfung an (optional auch auf dem Desktop), die die Benachrichtigungs-ID der App trägt, damit Windows-Benachrichtigungen und die Gruppierung in der Taskleiste funktionieren;
- gibt es in 7 Sprachen, und er folgt dem hellen oder dunklen Modus von Windows;
- bittet ein laufendes Downtrail vor einem Update oder einer Deinstallation, zu speichern und sich zu beenden;
- fragt bei der Deinstallation, ob auch Downloadliste und Einstellungen gelöscht werden sollen (heruntergeladene Dateien werden nie angerührt).

Stille Installation: `Downtrail-<Version>-setup-x64.exe /VERYSILENT /CURRENTUSER`. Installer und portables ZIP enthalten [THIRD-PARTY-LICENSES.txt](THIRD-PARTY-LICENSES.txt) (geöffnet über Einstellungen → Über); bei geänderten Abhängigkeiten mit `python scripts/gen-third-party-licenses.py` neu erzeugen. Die Grafiken des Assistenten entstehen aus dem Logo mit `scripts\render-installer-art.ps1`.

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

## Lizenz

[MIT](LICENSE)
