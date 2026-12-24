<p align="center"><a href="README.md">English</a> · <a href="README.id.md">Bahasa Indonesia</a> · <a href="README.es.md">Español</a> · <a href="README.de.md">Deutsch</a> · <b>Français</b> · <a href="README.zh-CN.md">简体中文</a> · <a href="README.ja.md">日本語</a></p>

<p align="center"><img src="assets/readme/logo.svg" width="112" alt="Logo de Downtrail"></p>

<h1 align="center">Downtrail</h1>
<p align="center">Un gestionnaire de téléchargements rapide et multi-connexions pour le bureau, avec une interface animée et une extension de navigateur.</p>

Downtrail est écrit en Rust. Ses fonctions s'inspirent d'[AB Download Manager](https://github.com/amir1376/ab-download-manager), avec un design qui lui est propre. Construit avec **egui/eframe** (interface) et **tokio** + **reqwest** (réseau, TLS avec rustls).

Jusqu'à la version 0.3.0, Downtrail s'appelait **ByteRush** ; la mise à jour conserve votre liste de téléchargements et vos réglages.

## Téléchargement

Downtrail 0.4.3 pour Windows 10 et 11 (x64).

<table>
  <tr>
    <td width="33%" align="center" valign="top">
      <a href="https://github.com/smirsyad/downtrail/releases/download/v0.4.3/Downtrail-0.4.3-setup-x64.exe"><img src="assets/readme/installer.svg" width="64" alt=""></a><br>
      <b><a href="https://github.com/smirsyad/downtrail/releases/download/v0.4.3/Downtrail-0.4.3-setup-x64.exe">Installateur</a></b><br>
      <sub>8,2 Mo. Ajoute Downtrail au menu Démarrer et à Envoyer vers. Se met à jour depuis Paramètres → À propos.</sub>
    </td>
    <td width="33%" align="center" valign="top">
      <a href="https://github.com/smirsyad/downtrail/releases/download/v0.4.3/Downtrail-0.4.3-windows-x64.zip"><img src="assets/readme/portable.svg" width="64" alt=""></a><br>
      <b><a href="https://github.com/smirsyad/downtrail/releases/download/v0.4.3/Downtrail-0.4.3-windows-x64.zip">Zip portable</a></b><br>
      <sub>8,8 Mo. Sans installation : décompressez et lancez Downtrail.exe. Pour une clé USB, ajoutez à côté un fichier vide nommé <code>portable</code>.</sub>
    </td>
    <td width="33%" align="center" valign="top">
      <a href="https://addons.mozilla.org/firefox/addon/downtrail/"><img src="assets/readme/browser-extension.svg" width="64" alt=""></a><br>
      <b><a href="https://addons.mozilla.org/firefox/addon/downtrail/">Module Firefox</a></b><br>
      <sub>Sur Firefox Add-ons. Pour Chrome, Edge et les autres navigateurs Chromium, prenez le <a href="https://github.com/smirsyad/downtrail/releases/download/v0.4.3/downtrail-extension-chrome-0.1.12.zip">zip de l'extension</a> (<a href="#install-unpacked">installation</a>).</sub>
    </td>
  </tr>
</table>

Déjà installé ? Paramètres → À propos → **Mettre à jour** installe la dernière version au même endroit. Les versions précédentes et les sommes de contrôle sont sur la [page des versions](https://github.com/smirsyad/downtrail/releases).

## Points forts

- **Rapide.** Jusqu'à 32 connexions par fichier. Une connexion qui termine reprend la moitié de la plus grande partie restante, donc aucune ne reste inactive. Les téléchargements reprennent après un redémarrage et après une coupure réseau.
- **Vidéo.** Les flux HLS et DASH se téléchargent sans rien d'autre. Un pack vidéo facultatif ajoute YouTube et d'autres sites de vidéo, avec les qualités et les tailles affichées, et des listes de lecture que vous cochez dans une liste.
- **Extension de navigateur.** Chrome, Edge et Firefox envoient les téléchargements avec les cookies de la page, listent les vidéos et les flux qu'une page lit, et envoient les liens du texte sélectionné.
- **Files d'attente et planificateur.** Autant de files que vous voulez, chacune avec ses horaires, des limites de vitesse par file ou par téléchargement, une limite pour certaines heures et une heure de départ pour un seul téléchargement.
- **Vérifie ce qu'il enregistre.** Trouve la somme de contrôle publiée par le site et vérifie le fichier. Analyse facultative avec Microsoft Defender, et Mark of the Web pour que SmartScreen le vérifie encore.
- **Ajoutez ce que vous voulez.** Collez beaucoup de liens, indiquez une plage (`photo[001-120].jpg`), utilisez FTP ou des liens de partage Google Drive, Dropbox et SharePoint. Cochez ce que vous voulez dans une liste avec les tailles et une zone de filtre.
- **Rangé ensuite.** Décompresse `.zip`, `.7z`, `.rar` et `.tar`. Catégories, étiquettes, vues enregistrées, une action « Quand c'est terminé » par téléchargement et `Ctrl+K` pour trouver n'importe quelle commande.
- **Privé.** Pas de compte, pas d'analyse. Les statistiques d'usage restent sur votre PC, les mots de passe des sites vont dans le Gestionnaire d'identification Windows, et le pack vidéo reste désactivé tant que vous ne l'activez pas.
- **Léger.** Environ 200 Mo fenêtre ouverte, de 2 à 20 Mo dans la zone de notification, et toujours vif avec 30 000 téléchargements dans la liste ([les chiffres](docs/development.fr.md#performance)).
- **Pensé pour tous les jours.** 8 thèmes, un mouvement qui explique ce qui s'est passé (et s'arrête avec Réduire les animations), 7 langues, prise en charge des lecteurs d'écran et mode portable.
- **Lisible d'un coup d'œil.** La ligne le long de la liste montre ce que fait chaque téléchargement : vérification ou décompression, attente avant un nouvel essai, compte à rebours avant le départ, ou activité hors de la vue. Les téléchargements terminés affichent leur durée et leur vitesse moyenne, avec un son en option.

Toutes les fonctionnalités sont listées dans [Fonctionnalités](docs/features.fr.md).

<p align="center"><a href="docs/video/downtrail-highlights.mp4"><img src="docs/video/preview.webp" alt="Visite de Downtrail en 60 secondes : une connexion contre huit, la liste le long de sa traînée, le panneau de détails, le choix de la qualité d'une vidéo, tous les fichiers d'une page, les files et le planificateur, la consommation et le passage du thème sombre au clair. Les textes de la vidéo sont en anglais." width="800"></a></p>
<p align="center"><a href="docs/video/downtrail-highlights.mp4">Voir avec le son (MP4, 60 s)</a></p>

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
    <td width="50%"><img src="docs/screenshots/settings.png" alt="Paramètres avec un champ de recherche et les onglets Général, Réseau, Apparence, Intégration, Règles, Vidéo et À propos ; l'onglet Général est organisé sous des titres : Application (langue, fermeture de la fenêtre, démarrage avec Windows, liens copiés), puis Enregistrement des fichiers."></td>
  </tr>
  <tr>
    <td align="center">Combien vous avez téléchargé, d'où, quoi et quand</td>
    <td align="center">Reprend après une coupure réseau et relance les téléchargements en échec ; les règles par site ont leur propre onglet</td>
  </tr>
  <tr>
    <td colspan="2"><img src="docs/screenshots/main-light.png" alt="Fenêtre principale avec le thème clair Daylight, trois téléchargements en cours et le panneau de détails."></td>
  </tr>
  <tr>
    <td colspan="2" align="center">8 thèmes clairs et sombres ; ici, Daylight</td>
  </tr>
</table>

<a id="browser-extension"></a>
## Extension de navigateur

Le dossier [extension/](extension) contient une extension Manifest V3 pour Chrome, Edge, Brave, Opera et les autres navigateurs Chromium. Firefox (140 ou plus récent) utilise un paquet avec des scripts d'arrière-plan au lieu d'un service worker (voir plus bas).

Ce qu'elle fait :

- **Capture les téléchargements.** Quand vous cliquez sur un lien dont le type est dans la liste (zip, exe, mp4, pdf…) ou qui dépasse 25 Mo, le téléchargement du navigateur est annulé et le lien s'ouvre dans la fenêtre *Nouveau téléchargement* de Downtrail, avec les cookies de la page. Si l'application n'est pas lancée, le navigateur télécharge comme d'habitude.
- **Menu contextuel.** *Télécharger le lien avec Downtrail*, *Télécharger le média avec Downtrail* (images, vidéo, audio) et *Télécharger tous les liens de cette page…*
- **Fenêtre de l'extension.** Montre l'état de la connexion, un interrupteur de capture, un champ pour envoyer un lien et un bouton pour envoyer tous les liens téléchargeables de la page.
- **Vidéos et flux de cette page.** La fenêtre liste les fichiers vidéo lus par la page (y compris dans des lecteurs intégrés) et les flux qu'elle charge par morceaux (HLS et DASH), chacun avec un bouton Télécharger ; Downtrail récupère les flux lui-même. Avec le pack vidéo activé, **Envoyer la vidéo de cette page** envoie le lien de la page pour que Downtrail trouve la vidéo. Les navigateurs Chromium masquent ce bouton sur YouTube ; Firefox l'affiche.
- **Bouton Télécharger la vidéo.** À côté de chaque lecteur vidéo de la page, jamais dessus, aux couleurs de la page ; × le masque et les options permettent de le désactiver. Les navigateurs Chromium ne l'affichent pas sur YouTube.
- **Liens de la sélection.** Sélectionnez du texte contenant des liens, faites un clic droit et choisissez *Télécharger les liens de la sélection*.
- **Sommes de contrôle de la page.** En envoyant un lien, ou tous les liens d'une page, elle cherche sur la page la somme affichée à côté de chaque lien ou sur une ligne qui nomme son fichier, et ne transmet que ces hashes, pour que Downtrail vérifie les fichiers terminés. S'il est impossible de savoir quel hash correspond à un fichier (plusieurs à côté, ou un seul pour deux liens), ce fichier n'en reçoit pas.
- **Page d'options.** Port de l'application, types de fichiers, seuil de taille, sites exclus et partage des cookies.

<a id="install-unpacked"></a>
### Installer (non empaquetée)

**Chrome / Edge / Brave**
1. Ouvrez `chrome://extensions` (ou `edge://extensions`).
2. Activez le **Mode développeur**.
3. Cliquez sur **Charger l'extension non empaquetée** et choisissez le dossier : décompressez d'abord le [zip de l'extension](https://github.com/smirsyad/downtrail/releases/download/v0.4.3/downtrail-extension-chrome-0.1.12.zip) de la version, ou prenez le dossier `extension` du dépôt.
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
## Utiliser l'application

- **Ajouter** : `Ctrl+N`, le bouton **Ajouter**, coller un lien n'importe où dans la fenêtre (`Ctrl+V`), ou y déposer des liens ou des fichiers de liens
- **Lancer depuis la fenêtre** : `Ctrl+Entrée`
- **Rechercher** : `Ctrl+F`
- **Sélection** : clic, `Ctrl`+clic, `Maj`+clic, `Ctrl+A` ; flèches, `Début`, `Fin`, `Pg préc`, `Pg suiv` pour se déplacer, `Maj` + flèches pour étendre
- **Entrée** ou **double-clic** ouvre un fichier terminé (ou met en pause et reprend un téléchargement en cours), **Espace** met en pause ou reprend la sélection, **Ctrl+C** copie ses liens
- **Suppr** retire la sélection de la liste (les fichiers restent), **Maj+Suppr** supprime aussi les fichiers
- **Ctrl+K** ouvre la palette de commandes, **Ctrl+D** affiche ou masque le panneau de détails, **Ctrl+Q** ouvre les Files, **Ctrl+,** les Paramètres ; **Ctrl +**, **Ctrl −**, **Ctrl 0** changent la taille de l'interface
- **Glissez** des lignes sur une file de la barre latérale pour les y déplacer ; un fichier terminé glissé hors de la fenêtre va dans l'Explorateur ou une autre application
- **Clic droit** sur une ligne pour ouvrir, afficher dans le dossier, afficher le journal, reprendre, mettre en pause, actualiser le lien, retélécharger, déplacer vers une file, limite de vitesse, copier le lien, revérifier le fichier, copier la somme et supprimer
- **F1** (ou `?`) liste tous les raccourcis

Depuis la ligne de commande ou des scripts :

```sh
Downtrail.exe --add https://example.com/file.zip      # un lien (répétez --add pour en ajouter)
Downtrail.exe links.txt                               # tous les liens d'un fichier texte ou d'un raccourci .url
curl -X POST http://127.0.0.1:15160/add -d '{"url":"https://example.com/file.zip"}'
```

Si Downtrail est déjà lancé, les liens lui sont transmis ; sinon il démarre avec eux dans la fenêtre Nouveau téléchargement. L'installateur ajoute aussi Downtrail au menu **Envoyer vers** de l'Explorateur (sélectionnez des raccourcis `.url` ou des listes de liens → Envoyer vers → Downtrail).

## Pour aller plus loin

- [Fonctionnalités](docs/features.fr.md) : tout ce que fait Downtrail, par domaine
- [Développement](docs/development.fr.md) : compiler depuis les sources, l'installateur, structure du code, empaquetage de l'extension, chiffres de performance, ajouter une langue, la marque

## Licence

[MIT](LICENSE)
