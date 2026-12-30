<p align="center"><a href="README.md">English</a> · <a href="README.id.md">Bahasa Indonesia</a> · <a href="README.es.md">Español</a> · <b>Deutsch</b> · <a href="README.fr.md">Français</a> · <a href="README.zh-CN.md">简体中文</a> · <a href="README.ja.md">日本語</a></p>

<h1 align="center"><img src="assets/readme/banner.svg" width="800" alt="Downtrail"></h1>
<p align="center">Ein kostenloser Open-Source-Download-Manager für Windows 10 und 11, der veröffentlichte Prüfsummen kontrolliert und sich ohne Konto vom Handy aus steuern lässt. Schnelle Downloads über mehrere Verbindungen, HLS/DASH und Videoseiten, eine Browser-Erweiterung für Firefox, Chrome und Edge und eine Android-Fernbedienung.</p>

<p align="center"><a href="#download"><b>Download</b></a> · <a href="#deine-downloads-auf-dem-handy"><b>Handy-Fernbedienung</b></a> · <a href="#highlights"><b>Highlights</b></a> · <a href="#screenshots"><b>Screenshots</b></a> · <a href="#browser-erweiterung"><b>Browser-Erweiterung</b></a> · <a href="#die-app-benutzen"><b>Die App benutzen</b></a></p>

<p><img src="assets/readme/route.svg" width="100%" alt=""></p>

## Download

Downtrail 0.6.3 für Windows 10 und 11. Die Schaltflächen unten sind für x64-PCs; für ARM64 gibt es ein [Installationsprogramm](https://github.com/smirsyad/downtrail/releases/download/v0.6.3/Downtrail-0.6.3-setup-arm64.exe) und ein [portables ZIP](https://github.com/smirsyad/downtrail/releases/download/v0.6.3/Downtrail-0.6.3-windows-arm64.zip). Die ARM64-Versionen wurden nicht auf ARM-Hardware getestet.

<table>
  <tr>
    <td width="33%" align="center" valign="top">
      <a href="https://github.com/smirsyad/downtrail/releases/download/v0.6.3/Downtrail-0.6.3-setup-x64.exe"><img src="assets/readme/installer.svg" width="64" alt=""></a><br>
      <b><a href="https://github.com/smirsyad/downtrail/releases/download/v0.6.3/Downtrail-0.6.3-setup-x64.exe">Installer</a></b><br>
      <sub>8,7 MB. Trägt Downtrail ins Startmenü und in „Senden an“ ein. Aktualisiert sich über Einstellungen → Über.</sub>
    </td>
    <td width="33%" align="center" valign="top">
      <a href="https://github.com/smirsyad/downtrail/releases/download/v0.6.3/Downtrail-0.6.3-windows-x64.zip"><img src="assets/readme/portable.svg" width="64" alt=""></a><br>
      <b><a href="https://github.com/smirsyad/downtrail/releases/download/v0.6.3/Downtrail-0.6.3-windows-x64.zip">Portables ZIP</a></b><br>
      <sub>9,8 MB. Ohne Installation: entpacken und Downtrail.exe starten. Für einen USB-Stick eine leere Datei namens <code>portable</code> daneben anlegen.</sub>
    </td>
    <td width="33%" align="center" valign="top">
      <a href="https://addons.mozilla.org/firefox/addon/downtrail/"><img src="assets/readme/browser-extension.svg" width="64" alt=""></a><br>
      <b><a href="https://addons.mozilla.org/firefox/addon/downtrail/">Firefox-Add-on</a></b><br>
      <sub>Aus Firefox Add-ons. Für Chrome, Edge und andere Chromium-Browser gibt es das <a href="https://github.com/smirsyad/downtrail/releases/download/v0.6.3/downtrail-extension-chrome-0.1.18.zip">Erweiterungs-ZIP</a> (<a href="#installieren-entpackt">Installation</a>).</sub>
    </td>
  </tr>
</table>

Schon installiert? Einstellungen → Über → **Jetzt aktualisieren** installiert die neueste Version an derselben Stelle. Ältere Versionen und Prüfsummen stehen auf der [Release-Seite](https://github.com/smirsyad/downtrail/releases).

Mit [Scoop](https://scoop.sh), das die portable Version installiert und mit `scoop update` aktualisiert:

```sh
scoop bucket add downtrail https://github.com/smirsyad/scoop-bucket
scoop install downtrail
```

<p align="center"><a href="docs/video/downtrail-highlights.mp4"><img src="docs/video/preview.webp" alt="Ein 71-sekündiger Rundgang durch Downtrail, gezeichnet wie ein Liniennetzplan: Link hinzufügen, bis zu 32 Verbindungen, die Liste, Warteschlangen, Videoqualität und die Browser-Erweiterung. Außerdem die Prüfsummen-Kontrolle und die Handy-Fernbedienung; am Ende Proxy, Sortierregeln und Verlauf." width="800"></a></p>
<p align="center"><a href="docs/video/downtrail-highlights.mp4">Mit Ton ansehen (MP4, 71 s)</a></p>

<p><img src="assets/readme/route.svg" width="100%" alt=""></p>

## Deine Downloads auf dem Handy

<p align="center"><img src="assets/readme/remote.svg" width="800" alt="Illustration: dieselbe Downloadliste auf einem PC und einem Handy, verbunden durch eine verschlüsselte Leitung."></p>

**Downtrail für Android**, neu in 0.6.0, ist eine Fernbedienung für Downtrail auf deinem PC. Die Dateien landen auf dem PC, nicht auf dem Handy.

- **Live mitverfolgen.** Tempo, Restzeit und die Teile jeder Datei, während sie laden.
- **Selbst steuern.** Downloads von überall im Zimmer pausieren, fortsetzen, wiederholen oder entfernen. Entfernen am Handy löscht nie eine Datei.
- **Links schicken.** Teile einen Link aus dem Handy-Browser oder einer anderen App, und der PC lädt ihn.
- **Meldet sich, wenn es fertig ist.** Eine Benachrichtigung, wenn ein Download fertig ist oder fehlschlägt. Außerdem kannst du den PC pausieren und seine Warteschlangen starten und stoppen.
- **Findet den PC wieder.** Gibt der Router dem PC eine neue Adresse, findet die App ihn ohne erneutes Koppeln. Eine Kachel in den Schnelleinstellungen pausiert den PC für eine Stunde.
- **Bleibt zu Hause.** Per QR-Code gekoppelt, verschlüsselt, im eigenen Netzwerk. Ohne Konto und ohne Server. Am PC lässt sich ein Handy auf reines Zuschauen setzen.

<p align="center"><a href="https://github.com/smirsyad/downtrail/releases/download/v0.6.3/Downtrail-0.6.2-android.apk"><b>Android-APK herunterladen</b></a> (1,8 MB, ab Android 8) · <a href="#android-app">In drei Schritten einrichten</a></p>

<p><img src="assets/readme/route.svg" width="100%" alt=""></p>

## Highlights

<p align="center"><img src="assets/readme/journey.de.svg" width="800" alt="Die Stationen eines Downloads: Wartend, Verbinde, Lädt, Wird geprüft, Fertig."></p>

- **Schnell.** Bis zu 32 Verbindungen pro Datei. Eine Verbindung, die fertig ist, übernimmt die Hälfte des größten verbleibenden Teils, sodass keine leer läuft. Downloads setzen nach einem Neustart und nach einem Netzausfall fort.
- **Video.** HLS- und DASH-Streams lädt Downtrail ohne Zusatz herunter. Ein optionales Videopaket bringt YouTube und andere Videoseiten dazu, mit Qualitäten und Größen in der Liste und Playlists, die du in einer Liste abhakst.
- **Browser-Erweiterung.** Chrome, Edge und Firefox senden Downloads mit den Cookies der Seite, zeigen die Videos und Streams einer Seite und senden die Links aus markiertem Text.
- **Warteschlangen und Zeitplan.** Beliebig viele Warteschlangen mit eigenen Zeiten, Tempolimits pro Warteschlange oder pro Download, ein Limit für bestimmte Stunden und eine Startzeit für einen einzelnen Download.
- **Prüft, was es speichert.** Findet die Prüfsumme, die eine Seite veröffentlicht, und prüft die Datei. Optional ein Scan mit Microsoft Defender und die Mark of the Web, damit SmartScreen sie weiter prüft.
- **Auf einen Blick.** Die Linie neben der Liste zeigt, was jeder Download gerade tut: prüfen oder entpacken, auf den nächsten Versuch warten, auf die Startzeit herunterzählen oder außerhalb der Ansicht laufen. Fertige zeigen die Dauer und das Durchschnittstempo. Kurze Töne sagen, was passiert ist: ein Download oder eine Warteschlange ist fertig, einer ist fehlgeschlagen, eine Datei wirkt unsicher; sie lassen sich abschalten.
- **Nimmt deine Liste mit.** Importiere aus einer Sitzungsdatei von aria2 oder Motrix, einer IDM-Exportdatei, der Datenbank von Gopeed, dem kopierten JSON aus AB Download Manager einer Textdatei mit Links oder aus der Download-Liste deines Browsers. Du wählst aus, was dazukommt; fertige Dateien erscheinen als fertig, der Rest pausiert.
- **Passt zu deinem Rechner.** Sortierregeln legen Dateien nach Namen in Ordner, Downloads können über einen HTTP- oder SOCKS5-Proxy laufen, und im Verlauf findest du Entferntes wieder und lädst es erneut. Zusammen hinzugefügte Links lassen sich als benannte Gruppe in einer Zeile halten, und `ftps://`-Links laden wie `ftp://`-Links, nur verschlüsselt.
- **Behält den Überblick.** Die Suche findet einen Download über den Titel der Seite, von der er stammt, und kann diese Seite wieder öffnen. Dateien aus GitHub-Releases lassen sich beobachten, mit einer Meldung, sobald eine neue Version erscheint.
- **Handy-Fernbedienung.** Downtrail für Android zeigt die Downloads des PCs live, pausiert und setzt sie fort und schickt Links über dein eigenes Netzwerk an den PC.

Alle Funktionen stehen unter [Funktionen](docs/features.de.md).

<p><img src="assets/readme/route.svg" width="100%" alt=""></p>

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
    <td width="50%"><img src="docs/screenshots/settings.png" alt="Einstellungen mit Suchfeld; die Seiten stehen als Haltestellen links, die Seite „Allgemein“ ist geöffnet."></td>
  </tr>
  <tr>
    <td align="center">Wie viel du heruntergeladen hast, woher, was und wann</td>
    <td align="center">Jede Einstellungsseite ist eine Haltestelle am Rand, und die Suche findet jede Option</td>
  </tr>
  <tr>
    <td width="50%"><img src="docs/screenshots/proxy.png" alt="Netzwerkeinstellungen: die Proxy-Wahl als drei Haltestellen auf einer Linie (wie Windows, kein Proxy, selbst eingetragen), mit Proxy-Adresse, optionaler Anmeldung und Seiten ohne Proxy."></td>
    <td width="50%"><img src="docs/screenshots/sorting-rules.png" alt="Einstellungsseite Regeln mit drei Sortierregeln, jede mit einem Dateinamenmuster und dem Zielordner."></td>
  </tr>
  <tr>
    <td align="center">Ein HTTP- oder SOCKS5-Proxy, mit Ausnahmen für einzelne Seiten</td>
    <td align="center">Sortierregeln legen Dateien nach Namen in Ordner</td>
  </tr>
  <tr>
    <td colspan="2"><img src="docs/screenshots/history.png" alt="Verlaufsfenster: entfernte Downloads mit Seite, Datum und Größe, jeweils mit einer Schaltfläche zum erneuten Laden, dazu ein Suchfeld."></td>
  </tr>
  <tr>
    <td colspan="2" align="center">Der Verlauf findet Entferntes und lädt es erneut</td>
  </tr>
  <tr>
    <td colspan="2"><img src="docs/screenshots/main-light.png" alt="Hauptfenster im hellen Design Daylight mit drei laufenden Downloads und dem Detailbereich."></td>
  </tr>
  <tr>
    <td colspan="2" align="center">8 helle und dunkle Designs; hier Daylight</td>
  </tr>
</table>

<p align="center"><img src="assets/readme/themes.svg" width="800" alt="Die acht Designs: Graphite, Midnight, Abyss, Ember, Daylight, Paper, Frost und High contrast."></p>

<p align="center"><a href="docs/video/downtrail-rebrand.mp4"><img src="docs/video/rebrand-preview.webp" alt="Von ByteRush zu Downtrail: neuer Name, neues Symbol und das neue Liniennetz-Design, vorher und nachher." width="800"></a></p>
<p align="center"><a href="docs/video/downtrail-rebrand.mp4">Neuer Name und neues Design, mit Ton (MP4, 48 s)</a></p>

<p><img src="assets/readme/route.svg" width="100%" alt=""></p>

<a id="android-app"></a>

## Android-App

Downtrail für Android zeigt und steuert die Downloads auf deinem PC. Aufs Handy lädt es nichts herunter.

1. Lade die [APK](https://github.com/smirsyad/downtrail/releases/download/v0.6.3/Downtrail-0.6.2-android.apk) auf dem Handy und öffne sie. Android fragt, ob dein Browser Apps installieren darf. Benötigt Android 8 oder neuer.
2. Schalte am PC **Einstellungen → Browser-Integration → Vom Handy steuern** ein und wähle **Handy koppeln**. Fragt die Windows-Firewall, erlaube Downtrail in privaten Netzwerken.
3. Scanne in der App den QR-Code. Das Handy muss im selben Netzwerk wie der PC sein.

Das Handy spricht nur mit dem PC, mit dem es gekoppelt ist, über eine verschlüsselte Verbindung und ohne Server dazwischen. Was es empfängt, steht in der [Datenschutzerklärung](https://smirsyad.github.io/downtrail/privacy-policy.html) (Englisch).

<p><img src="assets/readme/route.svg" width="100%" alt=""></p>

<a id="browser-extension"></a>

## Browser-Erweiterung

Der Ordner [extension/](extension) enthält eine Manifest-V3-Erweiterung für Chrome, Edge, Brave, Opera und andere Chromium-Browser. Firefox (ab 140) nutzt ein Paket mit Hintergrundskripten statt eines Service Workers (siehe unten).

### Installieren (entpackt)

**Chrome / Edge / Brave**
1. `chrome://extensions` (oder `edge://extensions`) öffnen.
2. Den **Entwicklermodus** einschalten.
3. **Entpackte Erweiterung laden** klicken und den Ordner wählen: vorher das [Erweiterungs-ZIP](https://github.com/smirsyad/downtrail/releases/download/v0.6.3/downtrail-extension-chrome-0.1.18.zip) aus dem Release entpacken, oder den Ordner `extension` des Repositorys nehmen.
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

<p><img src="assets/readme/route.svg" width="100%" alt=""></p>

## Die App benutzen

- **Hinzufügen**: `Strg+N`, die Schaltfläche **Hinzufügen**, einen Link irgendwo im Fenster einfügen (`Strg+V`) oder Links bzw. Linkdateien aufs Fenster ziehen
- **Im Dialog starten**: `Strg+Enter`
- **Suchen**: `Strg+F`
- **Auswahl**: Klick, `Strg`+Klick, `Umschalt`+Klick, `Strg+A`; Pfeiltasten, `Pos1`, `Ende`, `Bild↑`, `Bild↓` bewegen, `Umschalt` + Pfeile erweitern
- **Enter** oder **Doppelklick** öffnet eine fertige Datei (oder pausiert und setzt eine laufende fort), **Leertaste** pausiert oder setzt die Auswahl fort, **Strg+C** kopiert ihre Links
- **Entf** entfernt die Auswahl aus der Liste (Dateien bleiben), **Umschalt+Entf** löscht auch die Dateien, **Strg+Z** holt gerade Entferntes zurück
- **Strg+Enter** zeigt die gewählte Datei im Ordner
- **Strg+K** öffnet die Befehlspalette, **Strg+D** blendet den Detailbereich ein und aus, **Strg+Q** öffnet die Warteschlangen, **Strg+,** die Einstellungen; **Strg +**, **Strg −**, **Strg 0** ändern die Größe der Oberfläche
- Zeilen auf eine Warteschlange in der Seitenleiste **ziehen**, um sie dorthin zu verschieben; eine fertige Datei, die aus dem Fenster gezogen wird, landet im Explorer oder einer anderen App
- **Rechtsklick** auf eine Zeile für Öffnen, Im Ordner zeigen, Protokoll zeigen, Fortsetzen, Pausieren, Link erneuern, Erneut herunterladen, In Warteschlange verschieben, Tempolimit, Link kopieren, Datei erneut prüfen, Prüfsumme kopieren und Löschen
- **F1** (oder `?`) listet alle Tastenkürzel

Von der Befehlszeile oder aus Skripten:

```sh
Downtrail.exe --add https://example.com/file.zip      # ein Link (für mehr --add wiederholen)
Downtrail.exe links.txt                               # alle Links einer Textdatei oder .url-Verknüpfung
curl -X POST http://127.0.0.1:15160/add -d '{"url":"https://example.com/file.zip"}'
Downtrail.exe https://example.com/file.zip --start --folder D:\Backups --name nightly.zip
Downtrail.exe --pause-all                             # oder --resume-all
```

Optionen für die Links: `--folder`, `--name`, `--queue`, `--connections` (1 bis 32), `--checksum` und `--start`. `--start` überspringt den Dialog „Neuer Download“, sobald du **Einstellungen → Integration → Befehlszeile darf Downloads ohne Nachfrage starten** einschaltest. Eine falsche Option beendet mit Code 2.

Läuft Downtrail schon, gehen die Links dorthin; sonst startet es mit ihnen im Dialog „Neuer Download“. Der Installer fügt Downtrail außerdem dem Explorer-Menü **Senden an** hinzu (`.url`-Verknüpfungen oder Linklisten markieren → Senden an → Downtrail).

<p><img src="assets/readme/route.svg" width="100%" alt=""></p>

## Mehr

- [Funktionen](docs/features.de.md): alles, was Downtrail kann, nach Bereichen
- [Entwicklung](docs/development.de.md): aus dem Quellcode bauen, der Installer, Code-Aufbau, die Erweiterung verpacken, Leistungszahlen, eine Sprache hinzufügen, die Marke
- [Design-Leitfaden (PDF, Englisch)](docs/Downtrail-design-guideline.pdf): das Leitsystem, Symbole, Farben, Schrift und Bewegung

Downtrail ist in Rust geschrieben. Der Funktionsumfang orientiert sich am [AB Download Manager](https://github.com/amir1376/ab-download-manager), mit eigenem Design. Gebaut mit **egui/eframe** (Oberfläche) sowie **tokio** + **reqwest** (Netzwerk, TLS mit rustls).

Bis Version 0.3.0 hieß Downtrail **ByteRush**; beim Aktualisieren bleiben Downloadliste und Einstellungen erhalten.

<p><img src="assets/readme/route.svg" width="100%" alt=""></p>

## Lizenz

[MIT](LICENSE)
