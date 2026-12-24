<p align="center"><a href="README.md">English</a> · <a href="README.id.md">Bahasa Indonesia</a> · <a href="README.es.md">Español</a> · <b>Deutsch</b> · <a href="README.fr.md">Français</a> · <a href="README.zh-CN.md">简体中文</a> · <a href="README.ja.md">日本語</a></p>

<p align="center"><img src="assets/readme/logo.svg" width="112" alt="Downtrail-Logo"></p>

<h1 align="center">Downtrail</h1>
<p align="center">Ein schneller Download-Manager mit mehreren Verbindungen für den Desktop, mit animierter Oberfläche und passender Browser-Erweiterung.</p>

Downtrail ist in Rust geschrieben. Der Funktionsumfang orientiert sich am [AB Download Manager](https://github.com/amir1376/ab-download-manager), mit eigenem Design. Gebaut mit **egui/eframe** (Oberfläche) sowie **tokio** + **reqwest** (Netzwerk, TLS mit rustls).

Bis Version 0.3.0 hieß Downtrail **ByteRush**; beim Aktualisieren bleiben Downloadliste und Einstellungen erhalten.

## Download

Downtrail 0.4.3 für Windows 10 und 11 (x64).

<table>
  <tr>
    <td width="33%" align="center" valign="top">
      <a href="https://github.com/smirsyad/downtrail/releases/download/v0.4.3/Downtrail-0.4.3-setup-x64.exe"><img src="assets/readme/installer.svg" width="64" alt=""></a><br>
      <b><a href="https://github.com/smirsyad/downtrail/releases/download/v0.4.3/Downtrail-0.4.3-setup-x64.exe">Installer</a></b><br>
      <sub>8,2 MB. Trägt Downtrail ins Startmenü und in „Senden an“ ein. Aktualisiert sich über Einstellungen → Über.</sub>
    </td>
    <td width="33%" align="center" valign="top">
      <a href="https://github.com/smirsyad/downtrail/releases/download/v0.4.3/Downtrail-0.4.3-windows-x64.zip"><img src="assets/readme/portable.svg" width="64" alt=""></a><br>
      <b><a href="https://github.com/smirsyad/downtrail/releases/download/v0.4.3/Downtrail-0.4.3-windows-x64.zip">Portables ZIP</a></b><br>
      <sub>8,8 MB. Ohne Installation: entpacken und Downtrail.exe starten. Für einen USB-Stick eine leere Datei namens <code>portable</code> daneben anlegen.</sub>
    </td>
    <td width="33%" align="center" valign="top">
      <a href="https://addons.mozilla.org/firefox/addon/downtrail/"><img src="assets/readme/browser-extension.svg" width="64" alt=""></a><br>
      <b><a href="https://addons.mozilla.org/firefox/addon/downtrail/">Firefox-Add-on</a></b><br>
      <sub>Aus Firefox Add-ons. Für Chrome, Edge und andere Chromium-Browser gibt es das <a href="https://github.com/smirsyad/downtrail/releases/download/v0.4.3/downtrail-extension-chrome-0.1.12.zip">Erweiterungs-ZIP</a> (<a href="#install-unpacked">Installation</a>).</sub>
    </td>
  </tr>
</table>

Schon installiert? Einstellungen → Über → **Jetzt aktualisieren** installiert die neueste Version an derselben Stelle. Ältere Versionen und Prüfsummen stehen auf der [Release-Seite](https://github.com/smirsyad/downtrail/releases).

## Highlights

- **Schnell.** Bis zu 32 Verbindungen pro Datei. Eine Verbindung, die fertig ist, übernimmt die Hälfte des größten verbleibenden Teils, sodass keine leer läuft. Downloads setzen nach einem Neustart und nach einem Netzausfall fort.
- **Video.** HLS- und DASH-Streams lädt Downtrail ohne Zusatz herunter. Ein optionales Videopaket bringt YouTube und andere Videoseiten dazu, mit Qualitäten und Größen in der Liste und Playlists, die du in einer Liste abhakst.
- **Browser-Erweiterung.** Chrome, Edge und Firefox senden Downloads mit den Cookies der Seite, zeigen die Videos und Streams einer Seite und senden die Links aus markiertem Text.
- **Warteschlangen und Zeitplan.** Beliebig viele Warteschlangen mit eigenen Zeiten, Tempolimits pro Warteschlange oder pro Download, ein Limit für bestimmte Stunden und eine Startzeit für einen einzelnen Download.
- **Prüft, was es speichert.** Findet die Prüfsumme, die eine Seite veröffentlicht, und prüft die Datei. Optional ein Scan mit Microsoft Defender und die Mark of the Web, damit SmartScreen sie weiter prüft.
- **Alles hinzufügen.** Viele Links einfügen, einen Bereich angeben (`photo[001-120].jpg`), FTP nutzen oder Freigabelinks von Google Drive, Dropbox und SharePoint. In einer Liste mit Größen und Filterfeld hakst du ab, was du willst.
- **Aufgeräumt danach.** Entpackt `.zip`, `.7z`, `.rar` und `.tar`. Kategorien, Tags, gespeicherte Ansichten, pro Download eine Aktion für „Wenn fertig“ und `Strg+K`, um jeden Befehl zu finden.
- **Privat.** Kein Konto, keine Analyse. Nutzungsstatistiken bleiben auf deinem PC, Passwörter für Seiten landen in der Windows-Anmeldeinformationsverwaltung, und das Videopaket bleibt aus, bis du es einschaltest.
- **Leicht.** Etwa 200 MB bei offenem Fenster, 2 bis 20 MB im Infobereich, und mit 30.000 Downloads in der Liste immer noch flott ([die Zahlen](docs/development.de.md#performance)).
- **Für den Alltag gemacht.** 8 Designs, Bewegung, die erklärt, was passiert ist (und mit „Bewegung reduzieren“ aufhört), 7 Sprachen, Unterstützung für Screenreader und ein portabler Modus.
- **Auf einen Blick.** Die Linie neben der Liste zeigt, was jeder Download gerade tut: prüfen oder entpacken, auf den nächsten Versuch warten, auf die Startzeit herunterzählen oder außerhalb der Ansicht laufen. Fertige zeigen die Dauer und das Durchschnittstempo, auf Wunsch mit Ton.

Alle Funktionen stehen unter [Funktionen](docs/features.de.md).

<p align="center"><a href="docs/video/downtrail-highlights.mp4"><img src="docs/video/preview.webp" alt="60-sekündiger Rundgang durch Downtrail: eine Verbindung gegen acht, die Liste an ihrer Spur, der Detailbereich, die Wahl der Videoqualität, alle Dateien einer Seite, Warteschlangen und Zeitplaner, Datenverbrauch und der Wechsel zwischen dunkel und hell. Die Texte im Video sind auf Englisch." width="800"></a></p>
<p align="center"><a href="docs/video/downtrail-highlights.mp4">Mit Ton ansehen (MP4, 60 s)</a></p>

## Screenshots

<p align="center"><img src="docs/screenshots/main-dark.png" alt="Hauptfenster von Downtrail im dunklen Design Graphite: drei Downloads mit je etwa 8,1 MB/s, die Liste mit fehlgeschlagenen, pausierten, wartenden und fertigen Downloads, die Seitenleiste mit Bibliothek, Kategorien, Tags, gespeicherten Ansichten und der Verbrauchskarte sowie der Detailbereich mit Geschwindigkeitsgrafik und 8 Verbindungen." width="100%"></p>

<table>
  <tr>
    <td width="50%"><img src="docs/screenshots/new-download.png" alt="Dialog „Neuer Download“: der geprüfte Link (3,19 GB, fortsetzbar, mehrere Verbindungen) mit Dateiname, Ordner und „Weitere Optionen“ für Verbindungen, Startzeit und Warteschlange."></td>
    <td width="50%"><img src="docs/screenshots/context-menu.png" alt="Kontextmenü eines fertigen Downloads, jeder Eintrag mit Symbol und Tastenkürzel."></td>
  </tr>
  <tr>
    <td align="center">Links werden vor dem Start geprüft; wähle, was nach dem Download passiert</td>
    <td align="center">Rechtsklick zeigt, was für diesen Download gilt, mit den Kopieraktionen an einer Stelle</td>
  </tr>
  <tr>
    <td width="50%"><img src="docs/screenshots/usage.png" alt="Download-Verbrauch der letzten 30 Tage: Summen, Tagesdurchschnitt, ein Balken pro Tag, die wichtigsten Seiten, Dateitypen und aktivste Stunden."></td>
    <td width="50%"><img src="docs/screenshots/settings.png" alt="Einstellungen mit Suchfeld und den Reitern Allgemein, Netzwerk, Darstellung, Integration, Regeln, Video und Über; der Reiter Allgemein ist in Gruppen mit Überschriften geteilt: App (Sprache, Verhalten beim Schließen, Start mit Windows, kopierte Links), dann Dateien speichern."></td>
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

<a id="browser-extension"></a>
## Browser-Erweiterung

Der Ordner [extension/](extension) enthält eine Manifest-V3-Erweiterung für Chrome, Edge, Brave, Opera und andere Chromium-Browser. Firefox (ab 140) nutzt ein Paket mit Hintergrundskripten statt eines Service Workers (siehe unten).

Was sie tut:

- **Fängt Downloads ab.** Klickst du einen Downloadlink, dessen Typ in der Liste steht (zip, exe, mp4, pdf …) oder der größer als 25 MB ist, wird der Browser-Download abgebrochen und der Link im Dialog *Neuer Download* von Downtrail geöffnet, samt Cookies der Seite. Läuft die App nicht, lädt der Browser wie gewohnt.
- **Kontextmenü.** *Link mit Downtrail herunterladen*, *Medien mit Downtrail herunterladen* (Bilder, Video, Audio) und *Alle Links dieser Seite herunterladen …*
- **Popup.** Zeigt den Verbindungsstatus, einen Schalter fürs Abfangen, ein Feld zum Senden eines Links und eine Schaltfläche, die alle herunterladbaren Links der aktuellen Seite sendet.
- **Videos und Streams auf dieser Seite.** Das Popup listet die Videodateien, die die Seite abspielt (auch in eingebetteten Playern), und die Streams, die sie in Stücken lädt (HLS und DASH), jeweils mit einer Download-Schaltfläche; Downtrail holt Streams selbst. Bei eingeschaltetem Videopaket schickt **Video dieser Seite senden** den Link der Seite, damit Downtrail das Video findet. Chromium-Browser blenden diese Schaltfläche auf YouTube aus; Firefox zeigt sie.
- **Schaltfläche „Video herunterladen“.** Neben jedem Videoplayer einer Seite, nie darüber, in den Farben der Seite; × blendet sie aus, in den Optionen lässt sie sich abschalten. Chromium-Browser zeigen sie auf YouTube nicht.
- **Links in der Auswahl.** Text mit Links markieren, rechtsklicken und *Links in der Auswahl herunterladen* wählen.
- **Prüfsummen von der Seite.** Beim Senden eines Links oder aller Links einer Seite sucht sie auf der Seite nach der Prüfsumme neben jedem Link oder in einer Zeile mit dem Dateinamen und gibt nur diese Hashes weiter, damit Downtrail die fertigen Dateien prüfen kann. Ist unklar, welcher Hash zu einer Datei gehört (mehrere daneben oder einer für zwei Links), bekommt die Datei keinen.
- **Optionsseite.** Port der App, Dateitypen, Größenschwelle, ausgenommene Seiten und Cookie-Weitergabe.

<a id="install-unpacked"></a>
### Installieren (entpackt)

**Chrome / Edge / Brave**
1. `chrome://extensions` (oder `edge://extensions`) öffnen.
2. Den **Entwicklermodus** einschalten.
3. **Entpackte Erweiterung laden** klicken und den Ordner wählen: vorher das [Erweiterungs-ZIP](https://github.com/smirsyad/downtrail/releases/download/v0.4.3/downtrail-extension-chrome-0.1.12.zip) aus dem Release entpacken, oder den Ordner `extension` des Repositorys nehmen.
4. Das Downtrail-Symbol an die Symbolleiste anheften.

**Firefox**

Aus [Firefox Add-ons](https://addons.mozilla.org/firefox/addon/downtrail/) installieren. Um stattdessen einen Build aus dem Quellcode auszuprobieren:
1. `about:debugging#/runtime/this-firefox` öffnen.
2. `scripts\package-extension.ps1` ausführen (siehe [Paketieren](docs/development.de.md#packaging-for-the-stores)), dann **Load Temporary Add-on…** klicken und `dist\downtrail-extension-firefox-<Version>.zip` wählen.
3. Firefox fragt vor dem Zugriff auf Seiten nach; erlaube ihn, damit die Erweiterung die App erreicht und Cookies lesen kann.

Die Erweiterung spricht mit der App über `http://127.0.0.1:15160`. Wenn du den Port in der App änderst (Einstellungen → Integration), ändere ihn auch in den Optionen der Erweiterung.

### Datenschutz

- Links und Cookies gehen nur an die App auf deinem eigenen Computer (`127.0.0.1`).
- Cookies werden nur beim Senden eines einzelnen Links gesendet, nur für die Seite dieses Links, und lassen sich in den Optionen abschalten.
- Von der Seite selbst werden nur die Prüfsummen der gesendeten Links weitergegeben, nie ihr Text.
- Die App entfernt das Cookie eines Downloads aus ihren gespeicherten Daten, sobald er fertig ist.
- Nichts wird ohne deine Bestätigung in der App heruntergeladen.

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

## Mehr

- [Funktionen](docs/features.de.md): alles, was Downtrail kann, nach Bereichen
- [Entwicklung](docs/development.de.md): aus dem Quellcode bauen, der Installer, Code-Aufbau, die Erweiterung verpacken, Leistungszahlen, eine Sprache hinzufügen, die Marke

## Lizenz

[MIT](LICENSE)
