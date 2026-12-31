<p align="center"><a href="README.md">English</a> · <a href="README.id.md">Bahasa Indonesia</a> · <a href="README.es.md">Español</a> · <a href="README.de.md">Deutsch</a> · <b>Français</b> · <a href="README.zh-CN.md">简体中文</a> · <a href="README.ja.md">日本語</a></p>

<h1 align="center"><img src="assets/readme/banner.svg" width="800" alt="Downtrail"></h1>
<p align="center">Un gestionnaire de téléchargements gratuit et open source pour Windows 10 et 11 qui vérifie les sommes de contrôle publiées et que vous commandez depuis votre téléphone sans compte. Téléchargements rapides à plusieurs connexions, HLS/DASH et sites vidéo, une extension pour Firefox, Chrome et Edge et une télécommande Android.</p>

<p align="center"><a href="#téléchargement"><b>Téléchargement</b></a> · <a href="#vos-téléchargements-sur-votre-téléphone"><b>Télécommande</b></a> · <a href="#points-forts"><b>Points forts</b></a> · <a href="#captures-décran"><b>Captures d'écran</b></a> · <a href="#extension-de-navigateur"><b>Extension de navigateur</b></a> · <a href="#utiliser-lapplication"><b>Utiliser l'application</b></a></p>

<p><img src="assets/readme/route.svg" width="100%" alt=""></p>

## Téléchargement

Downtrail 0.6.3 pour Windows 10 et 11. Les boutons ci-dessous sont pour les PC x64 ; pour ARM64, il y a un [installateur](https://github.com/smirsyad/downtrail/releases/download/v0.6.3/Downtrail-0.6.3-setup-arm64.exe) et un [zip portable](https://github.com/smirsyad/downtrail/releases/download/v0.6.3/Downtrail-0.6.3-windows-arm64.zip). Les versions ARM64 n'ont pas été testées sur du matériel ARM.

<table>
  <tr>
    <td width="33%" align="center" valign="top">
      <a href="https://github.com/smirsyad/downtrail/releases/download/v0.6.3/Downtrail-0.6.3-setup-x64.exe"><img src="assets/readme/installer.svg" width="64" alt=""></a><br>
      <b><a href="https://github.com/smirsyad/downtrail/releases/download/v0.6.3/Downtrail-0.6.3-setup-x64.exe">Installateur</a></b><br>
      <sub>8,7 Mo. Ajoute Downtrail au menu Démarrer et à Envoyer vers. Se met à jour depuis Paramètres → À propos.</sub>
    </td>
    <td width="33%" align="center" valign="top">
      <a href="https://github.com/smirsyad/downtrail/releases/download/v0.6.3/Downtrail-0.6.3-windows-x64.zip"><img src="assets/readme/portable.svg" width="64" alt=""></a><br>
      <b><a href="https://github.com/smirsyad/downtrail/releases/download/v0.6.3/Downtrail-0.6.3-windows-x64.zip">Zip portable</a></b><br>
      <sub>9,8 Mo. Sans installation : décompressez et lancez Downtrail.exe. Pour une clé USB, ajoutez à côté un fichier vide nommé <code>portable</code>.</sub>
    </td>
    <td width="33%" align="center" valign="top">
      <a href="https://addons.mozilla.org/firefox/addon/downtrail/"><img src="assets/readme/browser-extension.svg" width="64" alt=""></a><br>
      <b><a href="https://addons.mozilla.org/firefox/addon/downtrail/">Module Firefox</a></b><br>
      <sub>Sur Firefox Add-ons. Pour Chrome, Edge et les autres navigateurs Chromium, prenez le <a href="https://github.com/smirsyad/downtrail/releases/download/v0.6.3/downtrail-extension-chrome-0.1.19.zip">zip de l'extension</a> (<a href="#installer-non-empaquetée">installation</a>).</sub>
    </td>
  </tr>
</table>

Déjà installé ? Paramètres → À propos → **Mettre à jour** installe la dernière version au même endroit. Les versions précédentes et les sommes de contrôle sont sur la [page des versions](https://github.com/smirsyad/downtrail/releases).

Avec [Scoop](https://scoop.sh), qui installe la version portable et la met à jour avec `scoop update` :

```sh
scoop bucket add downtrail https://github.com/smirsyad/scoop-bucket
scoop install downtrail
```

<p align="center"><a href="docs/video/downtrail-highlights.mp4"><img src="docs/video/preview.webp" alt="Une visite de Downtrail en 71 secondes, dessinée comme un plan de transport : ajouter un lien, jusqu'à 32 connexions, la liste, les files d'attente, la qualité vidéo et l'extension de navigateur. Elle montre aussi la vérification de la somme de contrôle et la télécommande sur téléphone, et se termine par le proxy, les règles de tri et l'historique." width="800"></a></p>
<p align="center"><a href="docs/video/downtrail-highlights.mp4">Voir avec le son (MP4, 71 s)</a></p>

<p><img src="assets/readme/route.svg" width="100%" alt=""></p>

## Vos téléchargements sur votre téléphone

<p align="center"><img src="assets/readme/remote.svg" width="800" alt="Illustration : la même liste de téléchargements sur un PC et un téléphone, reliés par une ligne chiffrée."></p>

**Downtrail pour Android**, nouveau dans la 0.6.0, est une télécommande pour Downtrail sur votre PC. Les fichiers sont enregistrés sur le PC, pas sur le téléphone.

- **Suivez en direct.** Vitesse, temps restant et parties de chaque fichier au fil de l'eau.
- **Gardez la main.** Mettez en pause, reprenez, relancez ou retirez un téléchargement depuis l'autre bout de la pièce. Retirer depuis le téléphone ne supprime jamais un fichier.
- **Envoyez un lien.** Partagez-le depuis le navigateur du téléphone ou une autre application, et le PC le télécharge.
- **Vous prévient quand c’est fini.** Une notification quand un téléchargement se termine ou échoue, et vous pouvez mettre le PC en pause ou démarrer et arrêter ses files.
- **Retrouve le PC.** Si votre box donne au PC une nouvelle adresse, l'application le retrouve sans nouvelle association. Une tuile des Réglages rapides met le PC en pause pendant une heure.
- **Rien ne sort de chez vous.** Association par code QR, connexion chiffrée, sur votre réseau. Sans compte ni serveur. Sur le PC, un téléphone peut être limité à la consultation.

<p align="center"><a href="https://github.com/smirsyad/downtrail/releases/download/v0.6.3/Downtrail-0.6.2-android.apk"><b>Télécharger l'APK Android</b></a> (1,8 Mo, Android 8 ou plus récent) · <a href="#android-app">Installation en trois étapes</a></p>

<p><img src="assets/readme/route.svg" width="100%" alt=""></p>

## Points forts

<p align="center"><img src="assets/readme/journey.fr.svg" width="800" alt="Les arrêts d'un téléchargement : En file, Connexion, En cours, Vérification, Terminé."></p>

- **Rapide.** Jusqu'à 32 connexions par fichier. Une connexion qui termine reprend la moitié de la plus grande partie restante, donc aucune ne reste inactive. Les téléchargements reprennent après un redémarrage et après une coupure réseau.
- **Vidéo.** Les flux HLS et DASH se téléchargent sans rien d'autre. Un pack vidéo facultatif ajoute YouTube et d'autres sites de vidéo, avec les qualités et les tailles affichées, et des listes de lecture que vous cochez dans une liste.
- **Extension de navigateur.** Chrome, Edge et Firefox envoient les téléchargements avec les cookies de la page, listent les vidéos et les flux qu'une page lit, et envoient les liens du texte sélectionné.
- **Files d'attente et planificateur.** Autant de files que vous voulez, chacune avec ses horaires, des limites de vitesse par file ou par téléchargement, une limite pour certaines heures et une heure de départ pour un seul téléchargement.
- **Vérifie ce qu'il enregistre.** Trouve la somme de contrôle publiée par le site et vérifie le fichier. Analyse facultative avec Microsoft Defender, et Mark of the Web pour que SmartScreen le vérifie encore.
- **Lisible d'un coup d'œil.** La ligne le long de la liste montre ce que fait chaque téléchargement : vérification ou décompression, attente avant un nouvel essai, compte à rebours avant le départ, ou activité hors de la vue. Les téléchargements terminés affichent leur durée et leur vitesse moyenne. De courts sons disent ce qui s'est passé : un téléchargement ou une file terminés, un échec, un fichier qui semble dangereux ; ils peuvent être coupés.
- **Reprend votre liste.** Importez un fichier de session aria2 ou Motrix, un fichier d'export IDM, la base de données de Gopeed, le JSON copié depuis AB Download Manager un fichier texte de liens ou la liste de téléchargements de votre navigateur. Vous choisissez ce qu'il faut ajouter ; les fichiers terminés arrivent comme terminés, le reste en pause.
- **S'adapte à votre poste.** Les règles de tri rangent les fichiers selon leur nom, les téléchargements peuvent passer par un proxy HTTP ou SOCKS5, et l'historique permet de retrouver et relancer ce que vous avez retiré. Les liens ajoutés ensemble peuvent rester un groupe nommé sur une seule ligne, et les liens `ftps://` fonctionnent comme les `ftp://`, mais chiffrés.
- **Garde la trace.** La recherche retrouve un téléchargement par le titre de la page d'où il vient et peut rouvrir cette page. Les fichiers d'une version GitHub peuvent être surveillés, avec un message quand une nouvelle version sort.
- **Télécommande sur le téléphone.** Downtrail pour Android affiche en direct les téléchargements du PC, les met en pause et les reprend, et envoie des liens au PC par votre propre réseau.

Toutes les fonctionnalités sont listées dans [Fonctionnalités](docs/features.fr.md).

<p><img src="assets/readme/route.svg" width="100%" alt=""></p>

## Captures d'écran

<p align="center"><img src="docs/screenshots/main-dark.png" alt="Fenêtre principale de Downtrail avec le thème sombre Graphite : trois téléchargements à environ 8,1 Mo/s chacun, la liste avec des téléchargements en échec, en pause, en attente et terminés, la barre latérale avec bibliothèque, catégories, étiquettes, vues enregistrées et la carte d'utilisation, et le panneau de détails avec le graphique de vitesse et 8 connexions." width="100%"></p>

<table>
  <tr>
    <td width="50%"><img src="docs/screenshots/new-download.png" alt="Fenêtre Nouveau téléchargement : le lien déjà vérifié (3,19 Go, reprise possible, multi-connexions), avec le nom du fichier, le dossier et « Plus d'options » pour les connexions, l'heure de départ et la file."></td>
    <td width="50%"><img src="docs/screenshots/context-menu.png" alt="Menu contextuel d'un téléchargement terminé, chaque élément avec son icône et son raccourci."></td>
  </tr>
  <tr>
    <td align="center">Les liens sont vérifiés avant de commencer ; choisissez ce qui se passe à la fin</td>
    <td align="center">Le clic droit propose ce qui concerne ce téléchargement, avec les copies au même endroit</td>
  </tr>
  <tr>
    <td width="50%"><img src="docs/screenshots/usage.png" alt="Utilisation sur les 30 derniers jours : totaux, moyenne par jour, une barre par jour, les principaux sites, les types de fichiers et les heures les plus actives."></td>
    <td width="50%"><img src="docs/screenshots/settings.png" alt="Paramètres avec une zone de recherche et leurs pages en arrêts sur la gauche ; la page Général est ouverte."></td>
  </tr>
  <tr>
    <td align="center">Combien vous avez téléchargé, d'où, quoi et quand</td>
    <td align="center">Chaque page de réglages est un arrêt sur le côté, et la recherche trouve toute option</td>
  </tr>
  <tr>
    <td width="50%"><img src="docs/screenshots/proxy.png" alt="Réglages réseau : le choix du proxy en trois arrêts sur une ligne (celui de Windows, aucun, saisi à la main), avec l'adresse, l'identification facultative et les sites qui évitent le proxy."></td>
    <td width="50%"><img src="docs/screenshots/sorting-rules.png" alt="Page des règles avec trois règles de tri, chacune avec un modèle de nom et son dossier."></td>
  </tr>
  <tr>
    <td align="center">Un proxy HTTP ou SOCKS5, avec des sites qui le contournent</td>
    <td align="center">Les règles de tri rangent les fichiers selon leur nom</td>
  </tr>
  <tr>
    <td colspan="2"><img src="docs/screenshots/history.png" alt="Fenêtre de l'historique : les téléchargements retirés avec leur site, la date et la taille, chacun avec un bouton pour le relancer, et une zone de recherche."></td>
  </tr>
  <tr>
    <td colspan="2" align="center">L'historique retrouve ce que vous avez retiré et le retélécharge</td>
  </tr>
  <tr>
    <td colspan="2"><img src="docs/screenshots/main-light.png" alt="Fenêtre principale avec le thème clair Daylight, trois téléchargements en cours et le panneau de détails."></td>
  </tr>
  <tr>
    <td colspan="2" align="center">8 thèmes clairs et sombres ; ici, Daylight</td>
  </tr>
</table>

<p align="center"><img src="assets/readme/themes.svg" width="800" alt="Les huit thèmes : Graphite, Midnight, Abyss, Ember, Daylight, Paper, Frost et High contrast."></p>

<p align="center"><a href="docs/video/downtrail-rebrand.mp4"><img src="docs/video/rebrand-preview.webp" alt="De ByteRush à Downtrail : le nouveau nom, la nouvelle icône et le design façon plan de transport, avant et après." width="800"></a></p>
<p align="center"><a href="docs/video/downtrail-rebrand.mp4">Le nouveau nom et le nouveau design, avec le son (MP4, 48 s)</a></p>

<p><img src="assets/readme/route.svg" width="100%" alt=""></p>

<a id="android-app"></a>

## Application Android

Downtrail pour Android montre et contrôle les téléchargements de votre PC. Elle ne télécharge rien sur le téléphone.

1. Récupérez l'[APK](https://github.com/smirsyad/downtrail/releases/download/v0.6.3/Downtrail-0.6.2-android.apk) sur le téléphone et ouvrez-le. Android demande d'autoriser l'installation depuis votre navigateur. Nécessite Android 8 ou plus récent.
2. Sur le PC, activez **Paramètres → Intégration au navigateur → Contrôle depuis le téléphone** puis choisissez **Associer un téléphone**. Si le pare-feu Windows le demande, autorisez Downtrail sur les réseaux privés.
3. Dans l'application, scannez le code QR. Le téléphone doit être sur le même réseau que le PC.

Le téléphone ne parle qu'au PC auquel il est associé, par une connexion chiffrée et sans serveur intermédiaire. Ce qu'il reçoit est détaillé dans la [politique de confidentialité](https://smirsyad.github.io/downtrail/privacy-policy.html) (en anglais).

<p><img src="assets/readme/route.svg" width="100%" alt=""></p>

<a id="browser-extension"></a>

## Extension de navigateur

Le dossier [extension/](extension) contient une extension Manifest V3 pour Chrome, Edge, Brave, Opera et les autres navigateurs Chromium. Firefox (140 ou plus récent) utilise un paquet avec des scripts d'arrière-plan au lieu d'un service worker (voir plus bas).

### Installer (non empaquetée)

**Chrome / Edge / Brave**
1. Ouvrez `chrome://extensions` (ou `edge://extensions`).
2. Activez le **Mode développeur**.
3. Cliquez sur **Charger l'extension non empaquetée** et choisissez le dossier : décompressez d'abord le [zip de l'extension](https://github.com/smirsyad/downtrail/releases/download/v0.6.3/downtrail-extension-chrome-0.1.19.zip) de la version, ou prenez le dossier `extension` du dépôt.
4. Épinglez l'icône Downtrail dans la barre d'outils.

**Firefox**

Installez-le depuis [Firefox Add-ons](https://addons.mozilla.org/firefox/addon/downtrail/). Pour essayer une version compilée depuis les sources :
1. Ouvrez `about:debugging#/runtime/this-firefox`.
2. Lancez `scripts\package-extension.ps1` (voir [Empaquetage](docs/development.fr.md#packaging-for-the-stores)), puis cliquez sur **Load Temporary Add-on…** et choisissez `dist\downtrail-extension-firefox-<version>.zip`.
3. Firefox demande l'autorisation avant d'accéder aux sites ; acceptez pour que l'extension joigne l'application et lise les cookies.

L'extension communique avec l'application sur `http://127.0.0.1:15160`. Si vous changez le port dans l'application (Paramètres → Intégration), changez-le aussi dans les options de l'extension.

### Confidentialité

- Les liens et les cookies ne sont envoyés qu'à l'application sur votre propre ordinateur (`127.0.0.1`).
- Les cookies ne sont envoyés que pour un lien isolé, uniquement pour le site de ce lien, et peuvent être désactivés dans les options.
- De la page elle-même, seules les sommes des liens envoyés sont transmises, jamais son texte.
- L'application efface le cookie d'un téléchargement de ses données enregistrées une fois celui-ci terminé.
- Rien n'est téléchargé sans votre confirmation dans l'application.

<a id="using-the-app"></a>

<p><img src="assets/readme/route.svg" width="100%" alt=""></p>

## Utiliser l'application

- **Ajouter** : `Ctrl+N`, le bouton **Ajouter**, coller un lien n'importe où dans la fenêtre (`Ctrl+V`), ou y déposer des liens ou des fichiers de liens
- **Lancer depuis la fenêtre** : `Ctrl+Entrée`
- **Rechercher** : `Ctrl+F`
- **Sélection** : clic, `Ctrl`+clic, `Maj`+clic, `Ctrl+A` ; flèches, `Début`, `Fin`, `Pg préc`, `Pg suiv` pour se déplacer, `Maj` + flèches pour étendre
- **Entrée** ou **double-clic** ouvre un fichier terminé (ou met en pause et reprend un téléchargement en cours), **Espace** met en pause ou reprend la sélection, **Ctrl+C** copie ses liens
- **Suppr** retire la sélection de la liste (les fichiers restent), **Maj+Suppr** supprime aussi les fichiers, **Ctrl+Z** remet ce qui vient d'être retiré
- **Ctrl+Entrée** affiche le fichier sélectionné dans son dossier
- **Ctrl+K** ouvre la palette de commandes, **Ctrl+D** affiche ou masque le panneau de détails, **Ctrl+Q** ouvre les Files, **Ctrl+,** les Paramètres ; **Ctrl +**, **Ctrl −**, **Ctrl 0** changent la taille de l'interface
- **Glissez** des lignes sur une file de la barre latérale pour les y déplacer ; un fichier terminé glissé hors de la fenêtre va dans l'Explorateur ou une autre application
- **Clic droit** sur une ligne pour ouvrir, afficher dans le dossier, afficher le journal, reprendre, mettre en pause, actualiser le lien, retélécharger, déplacer vers une file, limite de vitesse, copier le lien, revérifier le fichier, copier la somme et supprimer
- **F1** (ou `?`) liste tous les raccourcis

Depuis la ligne de commande ou des scripts :

```sh
Downtrail.exe --add https://example.com/file.zip      # un lien (répétez --add pour en ajouter)
Downtrail.exe links.txt                               # tous les liens d'un fichier texte ou d'un raccourci .url
curl -X POST http://127.0.0.1:15160/add -d '{"url":"https://example.com/file.zip"}'
Downtrail.exe https://example.com/file.zip --start --folder D:\Backups --name nightly.zip
Downtrail.exe --pause-all                             # ou --resume-all
```

Options pour les liens : `--folder`, `--name`, `--queue`, `--connections` (de 1 à 32), `--checksum` et `--start`. `--start` saute la fenêtre Nouveau téléchargement une fois **Paramètres → Intégration → Laisser la ligne de commande lancer des téléchargements sans demander** activé. Une option incorrecte termine avec le code 2.

Si Downtrail est déjà lancé, les liens lui sont transmis ; sinon il démarre avec eux dans la fenêtre Nouveau téléchargement. L'installateur ajoute aussi Downtrail au menu **Envoyer vers** de l'Explorateur (sélectionnez des raccourcis `.url` ou des listes de liens → Envoyer vers → Downtrail).

<p><img src="assets/readme/route.svg" width="100%" alt=""></p>

## Pour aller plus loin

- [Fonctionnalités](docs/features.fr.md) : tout ce que fait Downtrail, par domaine
- [Développement](docs/development.fr.md) : compiler depuis les sources, l'installateur, structure du code, empaquetage de l'extension, chiffres de performance, ajouter une langue, la marque
- [Guide de design (PDF, en anglais)](docs/Downtrail-design-guideline.pdf) : la signalétique, les icônes, les couleurs, la typographie et le mouvement

Downtrail est écrit en Rust. Ses fonctions s'inspirent d'[AB Download Manager](https://github.com/amir1376/ab-download-manager), avec un design qui lui est propre. Construit avec **egui/eframe** (interface) et **tokio** + **reqwest** (réseau, TLS avec rustls).

Jusqu'à la version 0.3.0, Downtrail s'appelait **ByteRush** ; la mise à jour conserve votre liste de téléchargements et vos réglages.

<p><img src="assets/readme/route.svg" width="100%" alt=""></p>

## Licence

[MIT](LICENSE)
