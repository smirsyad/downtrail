<p align="center"><a href="README.md">English</a> · <a href="README.id.md">Bahasa Indonesia</a> · <a href="README.es.md">Español</a> · <a href="README.de.md">Deutsch</a> · <b>Français</b> · <a href="README.zh-CN.md">简体中文</a> · <a href="README.ja.md">日本語</a></p>

<p align="center"><img src="assets/icon-256.png" width="112" alt="Logo de Downtrail"></p>

<h1 align="center">Downtrail</h1>
<p align="center">Un gestionnaire de téléchargements rapide et multi-connexions pour le bureau, avec une interface animée et une extension de navigateur.</p>

Downtrail est écrit en Rust. Ses fonctions s'inspirent d'[AB Download Manager](https://github.com/amir1376/ab-download-manager), avec un design qui lui est propre. Construit avec **egui/eframe** (interface) et **tokio** + **reqwest** (réseau, TLS avec rustls).

Jusqu'à la version 0.3.0, Downtrail s'appelait **ByteRush** ; la mise à jour conserve votre liste de téléchargements et vos réglages.

## Téléchargement

Downtrail 0.4.0 pour Windows 10 et 11 (x64).

<table>
  <tr>
    <td width="33%" align="center" valign="top">
      <a href="https://github.com/smirsyad/downtrail/releases/download/v0.4.0/Downtrail-0.4.0-setup-x64.exe"><img src="assets/readme/installer.svg" width="64" alt=""></a><br>
      <b><a href="https://github.com/smirsyad/downtrail/releases/download/v0.4.0/Downtrail-0.4.0-setup-x64.exe">Installateur</a></b><br>
      <sub>7,8 Mo. Ajoute Downtrail au menu Démarrer et à Envoyer vers. Se met à jour depuis Paramètres → À propos.</sub>
    </td>
    <td width="33%" align="center" valign="top">
      <a href="https://github.com/smirsyad/downtrail/releases/download/v0.4.0/Downtrail-0.4.0-windows-x64.zip"><img src="assets/readme/portable.svg" width="64" alt=""></a><br>
      <b><a href="https://github.com/smirsyad/downtrail/releases/download/v0.4.0/Downtrail-0.4.0-windows-x64.zip">Zip portable</a></b><br>
      <sub>8,2 Mo. Sans installation : décompressez et lancez Downtrail.exe. Pour une clé USB, ajoutez à côté un fichier vide nommé <code>portable</code>.</sub>
    </td>
    <td width="33%" align="center" valign="top">
      <a href="https://addons.mozilla.org/firefox/addon/downtrail/"><img src="assets/readme/browser-extension.svg" width="64" alt=""></a><br>
      <b><a href="https://addons.mozilla.org/firefox/addon/downtrail/">Module Firefox</a></b><br>
      <sub>Sur Firefox Add-ons. Pour Chrome, Edge et les autres navigateurs Chromium, prenez le <a href="https://github.com/smirsyad/downtrail/releases/download/v0.4.0/downtrail-extension-chrome-0.1.10.zip">zip de l'extension</a> (<a href="#install-unpacked">installation</a>).</sub>
    </td>
  </tr>
</table>

Déjà installé ? Paramètres → À propos → **Mettre à jour** installe la dernière version au même endroit. Les versions précédentes et les sommes de contrôle sont sur la [page des versions](https://github.com/smirsyad/downtrail/releases).

## Points forts

<p align="center"><a href="docs/video/downtrail-highlights.mp4"><img src="docs/video/preview.webp" alt="Visite de Downtrail en 60 secondes : plusieurs connexions par fichier, une connexion contre huit, le panneau de détails des connexions, le démarrage immédiat ou à une heure fixée, les files et le planificateur, le changement de thème, la consommation, et l'usage du processeur et de la mémoire. Les textes de la vidéo sont en anglais." width="800"></a></p>
<p align="center"><a href="docs/video/downtrail-highlights.mp4">Voir avec le son (MP4, 60 s)</a></p>

## Captures d'écran

<p align="center"><img src="docs/screenshots/main-dark.png" alt="Fenêtre principale de Downtrail avec le thème sombre Graphite : trois téléchargements à environ 7,8 Mo/s chacun, la liste avec des téléchargements en échec, en pause, en attente et terminés, la barre latérale avec bibliothèque, catégories, étiquettes, vues enregistrées et la carte d'utilisation, et le panneau de détails avec le graphique de vitesse et 8 connexions." width="100%"></p>

<table>
  <tr>
    <td width="50%"><img src="docs/screenshots/new-download.png" alt="Fenêtre Nouveau téléchargement : le lien déjà vérifié (3,19 Go, reprise possible, multi-connexions), avec le choix de ce qui se passe à la fin, le nom du fichier, une somme de contrôle facultative, le dossier, les connexions et la file."></td>
    <td width="50%"><img src="docs/screenshots/context-menu.png" alt="Menu contextuel d'un téléchargement terminé, chaque élément avec son icône et son raccourci."></td>
  </tr>
  <tr>
    <td align="center">Les liens sont vérifiés avant de commencer ; choisissez ce qui se passe à la fin</td>
    <td align="center">Clic droit pour chaque action, y compris les étiquettes et une limite de vitesse par téléchargement</td>
  </tr>
  <tr>
    <td width="50%"><img src="docs/screenshots/usage.png" alt="Utilisation sur les 30 derniers jours : totaux, moyenne par jour, une barre par jour, les principaux sites avec leur vitesse moyenne, les types de fichiers et les heures les plus actives."></td>
    <td width="50%"><img src="docs/screenshots/settings.png" alt="Paramètres avec les onglets Général, Réseau, Apparence, Intégration, Règles et À propos ; l'onglet Général est organisé sous des titres : Application (langue, fermeture de la fenêtre, démarrage avec Windows, liens copiés), puis Enregistrement des fichiers."></td>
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

## Identité visuelle

Le logo est une flèche de téléchargement qui tombe vite, avec des traînées de vitesse, et se pose sur un plateau, dans un dégradé violet → bleu → cyan (`#8B5CFF → #5B7CFF → #17C3F2`).

- Source : [assets/icon.svg](assets/icon.svg)
- Dans l'application, il affiche l'image de l'icône au repos et passe à un dessin vectoriel ([src/ui/widgets.rs](src/ui/widgets.rs) `paint_logo`) dont les traînées défilent vers le bas pendant les téléchargements. Pendant un téléchargement, un champ d'étoiles en « vitesse lumière » défile derrière le logo et le nom : les étoiles jaillissent de la flèche, plus vite avec la vitesse et plus nombreuses avec les connexions.
- Le nom s'écrit « Down » dans la couleur du texte et « trail » dans la couleur d'accent, qui suit donc l'accent choisi dans les Paramètres ; le dégradé de la marque n'apparaît que dans le logo.
- Le reste de l'interface reste sobre : les icônes de la barre latérale sont monochromes (l'accent marque celle qui est sélectionnée), et la couleur est réservée aux états : progression, point d'activité, badges d'état.
- La couleur d'accent par défaut est l'indigo « Downtrail » (`#6270FF`).

Pour régénérer toutes les icônes (fenêtre, `.exe`, extension) après avoir modifié le SVG :

```sh
cargo run --example gen_icons --features icons
```

## Fonctionnalités

| Domaine | Ce que ça fait |
|---|---|
| **Téléchargement** | |
| Téléchargements multi-connexions | Découpe un fichier en jusqu'à 32 parties téléchargées en parallèle sur des connexions HTTP/1.1 distinctes (HTTP/2 les ferait passer par une seule), écrites directement à leur position dans un fichier épars déjà dimensionné, pour qu'un gros téléchargement n'attende pas le disque |
| Découpage dynamique | Quand une connexion termine, elle reprend la moitié de la plus grande partie restante, pour qu'aucune connexion ne reste inactive à la fin |
| Respect des limites | Face à un `429`/`503`, l'application réduit le nombre de connexions au lieu d'échouer ; la partie refusée est reprise par une connexion libre |
| Pause / reprise | La progression est enregistrée par partie ; chaque partie reprend là où elle s'était arrêtée, même après un redémarrage de l'application. Si le fichier sur le serveur a changé entre-temps, le téléchargement recommence au lieu de mélanger deux versions |
| Nouvelles tentatives | Attente exponentielle par connexion ; une connexion qui continue à progresser remet son compteur à zéro |
| Reprise au retour du réseau | Les téléchargements arrêtés par une perte du réseau reprennent seuls à son retour (activé par défaut) |
| Relance des téléchargements en échec | Un téléchargement arrêté par une erreur serveur (5xx, limitation) est relancé après 2, 5 et 10 minutes, jusqu'à 3 fois, même après un redémarrage (activé par défaut). La liste indique quand et la barre d'état les compte |
| Protection contre le disque plein | Quand il ne reste que 300 Mo sur un lecteur, les téléchargements se mettent en pause avec une notification au lieu d'échouer en cours de route |
| Connexions limitées et batterie | Paramètres → Général : continuer, ralentir à 1 Mo/s ou mettre en pause ; les téléchargements en pause reprennent une fois de retour sur un Wi-Fi illimité ou sur secteur. La barre d'état indique quand cela s'applique |
| Garder le PC éveillé | Tant qu'un téléchargement est en cours, Windows ne se met pas en veille de lui-même ; l'écran s'éteint quand même (Paramètres → Général, activé par défaut) |
| Serveurs sans prise en charge des plages | Détectés automatiquement ; un seul flux est alors utilisé |
| FTP | Liens `ftp://` (anonymes ou avec identifiants dans le lien) : la taille et la reprise sont vérifiées d'abord, et le fichier arrive par plusieurs connexions si le serveur le permet |
| Sessions du navigateur | Les téléchargements envoyés par l'extension utilisent les cookies, le référent et l'agent utilisateur de la page ; si un serveur refuse ces en-têtes, l'application réessaie avec le cookie seul |
| **Contrôle** | |
| Limites de vitesse | Une limite globale (clic sur la vitesse dans la barre d'état, ou Paramètres → Réseau), une limite pour certaines heures et certains jours (par exemple pendant le travail ; Paramètres → Réseau), une limite par file, partagée par ses téléchargements en cours (Files ; la barre d'état indique quand elle s'applique), et une limite par téléchargement (clic droit → Limite de vitesse) |
| Files et planificateur | Autant de files que vous voulez, chacune avec une limite de « téléchargements simultanés », des heures de début et de fin et des jours de la semaine |
| Démarrer à une heure | Un téléchargement peut attendre sa propre heure (Nouveau téléchargement → À une heure) ; une heure passée pendant que le PC était éteint démarre au lancement suivant |
| Après un échec | Relancez d'un coup tous les téléchargements échoués depuis la barre d'état ou avec Ctrl+K |
| Ouvrir avec… | Clic droit sur un fichier terminé pour l'ouvrir avec un autre programme, via le sélecteur de Windows |
| Quand tout est terminé | Menu de la zone de notification : ne rien faire, mettre en veille ou éteindre une fois tout terminé |
| Fichiers existants | Garder les deux (le nouveau est renommé) ou remplacer ; réglable par téléchargement dans Nouveau téléchargement, avec une valeur par défaut dans Paramètres → Général |
| Règles par site et identifiants | Paramètres → Règles : dossier, connexions, limite de vitesse et file propres à un site, appliqués par la fenêtre Nouveau téléchargement (qui signale quand une règle s'applique). Une règle peut contenir des identifiants pour les sites et serveurs FTP qui en demandent ; le mot de passe est gardé dans le Gestionnaire d'identification de Windows et n'est envoyé qu'à ce site |
| Suppression | « Supprimer avec le fichier » envoie les fichiers dans la Corbeille (Paramètres → Général permet de supprimer définitivement) ; le retrait de la liste peut être annulé |
| Sommes de contrôle | Downtrail trouve la somme publiée par le site du téléchargement (en-têtes du serveur, fichiers de type `SHA256SUMS` à côté du téléchargement, SHA-256 par fichier sur GitHub, ou le hash affiché à côté du lien sur la page, lu par l'extension) ou accepte celle que vous collez, puis vérifie le fichier terminé. La liste, le panneau de détails et une notification indiquent le résultat et l'origine ; en cas d'écart, il est proposé de retélécharger ou de supprimer le fichier ; clic droit pour revérifier ou copier la somme. Réglable dans Paramètres → Général |
| Analyse antivirus | Facultatif : Microsoft Defender analyse chaque fichier terminé et Downtrail vous prévient en cas de menace. L'analyse se fait sur votre PC |
| Mark of the Web | Les fichiers terminés sont marqués comme venant d'internet, comme le font les navigateurs, pour que SmartScreen et le Mode protégé d'Office les vérifient avant de les lancer ou de les ouvrir. Les fichiers extraits d'une archive marquée reçoivent aussi la marque |
| Décompression | Facultatif (Paramètres → Général) : un `.zip`, `.7z`, `.rar`, `.tar` ou `.tar.gz` terminé est extrait dans un dossier du même nom, puis éventuellement supprimé ; une archive dont la somme ne correspond pas n'est pas extraite, et rien n'est écrit hors du nouveau dossier |
| **Ajouter des téléchargements** | |
| Informations préalables | La fenêtre Nouveau téléchargement récupère le nom, la taille et la possibilité de reprise avant le début, et signale les doublons |
| Ajout groupé | Collez plusieurs liens d'un coup, déposez des liens ou des fichiers de liens sur la fenêtre, ou laissez Downtrail proposer les liens copiés dans d'autres applications. Plusieurs liens s'affichent en liste à cocher, avec la taille de chaque fichier, une zone de filtre et des filtres par type ; les liens déjà présents dans vos téléchargements sont marqués « Déjà ajouté » |
| Liens d'une plage | `photo[001-120].jpg` (ou `[a-z]`) devient tous les liens de la plage, comptés dans la fenêtre (jusqu'à 1 000 à la fois) |
| Modèles de nom | Paramètres → Général : nomme les téléchargements que vous ne nommez pas vous-même à partir de `{name}`, `{ext}`, `{date}`, `{site}` et `{n}`, avec un aperçu dans la fenêtre |
| Une fois terminé | Par téléchargement : l'ouvrir, l'afficher dans son dossier ou lancer votre propre commande (`{file}`, `{folder}`, `{name}` ; seulement si les commandes sont autorisées dans les Paramètres) |
| Ligne de commande et Envoyer vers | `Downtrail.exe --add <lien>`, listes de liens et raccourcis `.url`, et **Envoyer vers → Downtrail** dans l'Explorateur (voir [Utiliser l'application](#using-the-app)) |
| Catégories | Archives, Documents, Musique, Programmes, Vidéo, Images, Autres ; chaque type peut être rangé dans son propre sous-dossier, aux noms modifiables (Paramètres → Général) |
| **Vidéo** | |
| Flux (HLS et DASH) | Le lien d'une liste `.m3u8` ou `.mpd` est téléchargé par Downtrail lui-même, avec ses propres connexions, limites de vitesse, pause et reprise : vous choisissez une qualité, puis les morceaux sont récupérés plusieurs à la fois et écrits dans l'ordre. Les flux chiffrés (AES-128) et fMP4 fonctionnent. Les morceaux HLS donnent un seul fichier `.ts` ; une piste son séparée est assemblée par le ffmpeg du pack vidéo. Un direct ou un flux protégé (DRM) est refusé avec des mots clairs. Rien d'autre à installer, et l'extension du navigateur liste les flux de la page dans sa fenêtre |
| Sites de vidéo (pack vidéo) | Facultatif et désactivé par défaut (Paramètres → Vidéo). L'activer montre ce qui sera récupéré, puis télécharge [yt-dlp](https://github.com/yt-dlp/yt-dlp), une version LGPL de [ffmpeg](https://github.com/BtbN/FFmpeg-Builds) et [Deno](https://github.com/denoland/deno) (environ 150 Mo), chacun vérifié avec le SHA-256 que sa version publie ; les programmes déjà présents sur le PC peuvent servir à la place. Collez le lien d'une page vidéo de YouTube, Vimeo ou d'un autre site : Nouveau téléchargement affiche le titre, la durée et une liste de qualités avec leurs tailles (MP4 de préférence) ; la vidéo devient une ligne ordinaire avec progression, pause, reprise, files, planificateur, limites de vitesse et « Une fois terminé ». Les listes de lecture et les chaînes s'ouvrent en liste à cocher, 200 à la fois avec **Charger 200 de plus**. Pack désactivé, rien n'est téléchargé et le lien d'un site de vidéo reçoit une seule ligne discrète qui le dit. Les programmes tournent à part, sans fenêtre de console, et s'arrêtent avec Downtrail. Désactiver le pack les conserve jusqu'à ce que vous choisissiez **Supprimer les programmes téléchargés** |
| Limites | Les services protégés par DRM (Netflix, Disney+, Spotify et similaires) ne peuvent pas être téléchargés, et les directs ne sont pas pris en charge. Respectez les conditions du site et la loi de votre pays |
| **Au quotidien** | |
| La liste | Triés par date d'ajout, les téléchargements sont regroupés en Aujourd'hui, Hier, Cette semaine et Plus ancien (cliquez sur un titre pour le replier). Les fichiers terminés affichent leur icône Windows, la recherche surligne les correspondances, et sélectionner plusieurs lignes fait apparaître une barre avec leur taille totale et des actions communes |
| Page d'utilisation | Cliquez sur la carte d'utilisation en bas de la barre latérale, ou trouvez-la avec Ctrl+K : combien vous avez téléchargé sur 7 jours, 30 jours ou 12 mois, les principaux sites (avec leur vitesse moyenne), les types de fichiers et les heures les plus actives. Compté uniquement sur votre PC |
| Panneau de détails | S'ouvre sous la liste pour le téléchargement sélectionné (`Ctrl+D` l'affiche ou le masque ; faites glisser son bord pour le redimensionner), avec la taille et la progression ou l'heure de fin à côté de l'état. **Infos** (graphique de vitesse avec son pic, tailles, temps restant ou heure de fin, carte des connexions), **Connexions** (plage, progression et état de chaque partie) et **Journal** (ce qui est arrivé au téléchargement : nouvelles tentatives, limitations, résultats de somme et d'analyse ; les téléchargements inachevés gardent leurs 50 dernières lignes après un redémarrage). Les liens et chemins longs sont raccourcis au milieu pour que le nom du fichier reste visible. Les notifications d'échec et le menu contextuel proposent **Afficher le journal** |
| Barre latérale | Bibliothèque, catégories et files, chacune avec son nombre (les zéros s'estompent). Les étiquettes et les vues enregistrées ont leurs propres sections. Les files indiquent ce qu'elles font (« En cours · 2 sur 3 », « Démarre à 02:00 », une limite) ; glissez des téléchargements dessus pour les y déplacer ; **+** crée une file. Un anneau autour de *En cours* se remplit avec la progression totale. Les flèches passent d'un élément à l'autre, `Entrée` en ouvre un |
| Barre du haut | Ajouter, reprendre / mettre en pause / retirer (sans sélection : **Tout reprendre** et **Tout mettre en pause**), la file actuelle par son nom, la recherche avec le nombre de correspondances (« 3 sur 120 »), les filtres, le bouton du panneau de détails, les Files (`Ctrl+Q`) et les Paramètres |
| Étiquettes | Étiquetez les téléchargements (« travail », « cours ») depuis le menu contextuel ; les étiquettes apparaissent dans la barre latérale et le panneau de détails, et la recherche les trouve (`#travail` cherche seulement l'étiquette) |
| Filtres et vues | L'entonnoir à côté de la recherche filtre par taille, date d'ajout et site, en combinaison avec la barre latérale et la recherche ; **Enregistrer la vue** garde la combinaison dans la barre latérale sous un nom |
| Palette de commandes | **Ctrl+K** : tapez une partie d'une commande, d'un lieu (file, catégorie, étiquette, vue), un thème ou un nom de fichier, puis Entrée |
| Barre d'état | Vitesse totale et limite (clic pour la changer ; une limite horaire indique jusqu'à quand), téléchargements actifs, en attente et terminés (clic pour filtrer la liste), temps restant, prochaine file planifiée, espace libre (clic pour ouvrir le dossier) et état de l'intégration au navigateur |
| Export et import | Paramètres → Général : liste de téléchargements, files et réglages dans un seul fichier, en sauvegarde ou pour passer à un autre PC |
| Thèmes | 8 thèmes (Graphite, Midnight, Abyss, Ember, Daylight, Paper, Frost, Contraste élevé) plus *Suivre le système*, et six couleurs d'accent ; changer de thème fait un fondu sur toute l'interface. `Ctrl +` / `Ctrl −` changent la taille de l'interface |
| Langues | English, Bahasa Indonesia, Español, Deutsch, Français, 简体中文, 日本語 ; suit la langue du système par défaut |
| Zone de notification | À la fermeture de la fenêtre, une seule question : réduire dans la zone de notification (les téléchargements continuent et les liens du navigateur arrivent toujours) ou quitter ; le choix est mémorisé et modifiable dans Paramètres → Général. Le menu propose tout mettre en pause/reprendre, les téléchargements récents et *Quand tout est terminé*, et le bouton de la barre des tâches montre la progression totale et le nombre de téléchargements en cours. Son aperçu a les boutons **Tout mettre en pause** / **Tout reprendre**, et le clic droit propose Nouveau téléchargement, Télécharger le lien copié et Ouvrir le dossier de téléchargement |
| Démarrer avec Windows | Facultatif (Paramètres → Général) : Downtrail s'ouvre à la connexion, par défaut directement dans la zone de notification (*Démarrer réduit*). Utilise l'entrée Run de l'utilisateur, donc il apparaît aussi dans les applications de démarrage du Gestionnaire des tâches, et le désactiver là-bas est respecté |
| Lecteurs d'écran | La liste, la barre d'outils, la barre latérale, la barre d'état, le panneau de détails, les fenêtres et les paramètres ont des noms et des états pour le Narrateur et NVDA, et les notifications sont lues à voix haute à leur apparition |
| Mode portable | Placez un fichier vide nommé `portable` à côté de `Downtrail.exe` et toutes les données sont gardées dans un dossier `data` à côté (pour les clés USB) |
| Mises à jour | Paramètres → À propos indique quand une version plus récente est sur GitHub (au démarrage et une fois par jour, désactivable). **Mettre à jour** télécharge l'installateur, le vérifie, l'installe et redémarre Downtrail ; **Nouveautés** affiche les notes de version |
| Barre de titre compacte | Activée par défaut : la barre de titre du système est remplacée par celle de l'application, avec réduire/agrandir/fermer, glisser pour déplacer, double-clic pour agrandir et bords pour redimensionner |

Le mouvement sert à montrer la cause et l'effet : des étoiles défilent derrière le logo pendant un téléchargement, les fenêtres s'ouvrent depuis l'endroit cliqué, une carte vole de **Télécharger** vers la nouvelle ligne, les lignes retirées s'envolent vers la corbeille, lecture et pause se transforment l'une en l'autre, le résultat d'une somme apparaît comme un tampon, une nouvelle vitesse record reçoit un éclat « Nouveau record », et les icônes réagissent légèrement au survol et aux clics. Toutes les animations passent par [src/ui/anim.rs](src/ui/anim.rs), donc **Paramètres → Apparence → Vitesse des animations / Réduire les animations** les règle toutes. Si les effets d'animation sont désactivés dans Windows, Réduire les animations s'active tout seul.

<a id="browser-extension"></a>
## Extension de navigateur

Le dossier [extension/](extension) contient une extension Manifest V3 pour Chrome, Edge, Brave, Opera et les autres navigateurs Chromium. Firefox (140 ou plus récent) utilise un paquet avec des scripts d'arrière-plan au lieu d'un service worker (voir plus bas).

Ce qu'elle fait :

- **Capture les téléchargements.** Quand vous cliquez sur un lien dont le type est dans la liste (zip, exe, mp4, pdf…) ou qui dépasse 25 Mo, le téléchargement du navigateur est annulé et le lien s'ouvre dans la fenêtre *Nouveau téléchargement* de Downtrail, avec les cookies de la page. Si l'application n'est pas lancée, le navigateur télécharge comme d'habitude.
- **Menu contextuel.** *Télécharger le lien avec Downtrail*, *Télécharger le média avec Downtrail* (images, vidéo, audio) et *Télécharger tous les liens de cette page…*
- **Fenêtre de l'extension.** Montre l'état de la connexion, un interrupteur de capture, un champ pour envoyer un lien et un bouton pour envoyer tous les liens téléchargeables de la page.
- **Vidéos et flux de cette page.** La fenêtre liste les fichiers vidéo lus par la page (y compris dans des lecteurs intégrés) et les flux qu'elle charge par morceaux (HLS et DASH), chacun avec un bouton Télécharger ; Downtrail récupère les flux lui-même. Avec le pack vidéo activé, **Envoyer la vidéo de cette page** envoie le lien de la page pour que Downtrail trouve la vidéo. Les navigateurs Chromium masquent ce bouton sur YouTube ; Firefox l'affiche.
- **Liens de la sélection.** Sélectionnez du texte contenant des liens, faites un clic droit et choisissez *Télécharger les liens de la sélection*.
- **Sommes de contrôle de la page.** En envoyant un lien, ou tous les liens d'une page, elle cherche sur la page la somme affichée à côté de chaque lien ou sur une ligne qui nomme son fichier, et ne transmet que ces hashes, pour que Downtrail vérifie les fichiers terminés. S'il est impossible de savoir quel hash correspond à un fichier (plusieurs à côté, ou un seul pour deux liens), ce fichier n'en reçoit pas.
- **Page d'options.** Port de l'application, types de fichiers, seuil de taille, sites exclus et partage des cookies.

<a id="install-unpacked"></a>
### Installer (non empaquetée)

**Chrome / Edge / Brave**
1. Ouvrez `chrome://extensions` (ou `edge://extensions`).
2. Activez le **Mode développeur**.
3. Cliquez sur **Charger l'extension non empaquetée** et choisissez le dossier : décompressez d'abord le [zip de l'extension](https://github.com/smirsyad/downtrail/releases/download/v0.4.0/downtrail-extension-chrome-0.1.10.zip) de la version, ou prenez le dossier `extension` du dépôt.
4. Épinglez l'icône Downtrail dans la barre d'outils.

**Firefox**

Installez-le depuis [Firefox Add-ons](https://addons.mozilla.org/firefox/addon/downtrail/). Pour essayer une version compilée depuis les sources :
1. Ouvrez `about:debugging#/runtime/this-firefox`.
2. Lancez `scripts\package-extension.ps1` (voir [Empaquetage](#packaging-for-the-stores)), puis cliquez sur **Load Temporary Add-on…** et choisissez `dist\downtrail-extension-firefox-<version>.zip`.
3. Firefox demande l'autorisation avant d'accéder aux sites ; acceptez pour que l'extension joigne l'application et lise les cookies.

L'extension communique avec l'application sur `http://127.0.0.1:15160`. Si vous changez le port dans l'application (Paramètres → Intégration), changez-le aussi dans les options de l'extension.

<a id="packaging-for-the-stores"></a>
### Empaquetage pour les boutiques

```powershell
powershell -ExecutionPolicy Bypass -File scripts\package-extension.ps1
```

Cela crée deux zips dans `dist\`, chacun avec le manifeste attendu par sa boutique :

| Fichier | À envoyer sur | Différences du manifeste |
|---|---|---|
| `downtrail-extension-chrome-<version>.zip` | Chrome Web Store, Microsoft Edge Add-ons | Seulement `background.service_worker` ; clés Firefox retirées |
| `downtrail-extension-firefox-<version>.zip` | addons.mozilla.org | `background.scripts`, identifiant du module, `data_collection_permissions: none` |

Augmentez `version` dans `extension/manifest.json` avant chaque envoi ; les boutiques refusent une version déjà reçue.

### Fiche des boutiques

[store/](store) contient tout le nécessaire pour la soumission : [texte de la fiche, justification des permissions et réponses sur l'usage des données](store/listing.md), la [politique de confidentialité](store/privacy-policy.md) (et une [version HTML](store/privacy-policy.html)), et les images de `store/assets` (cinq captures en 1280×800, des vignettes promotionnelles en 440×280 et 1400×560, et les icônes). Les images sont générées à partir de `store/src/*.html` avec `scripts\render-store-assets.ps1`.

### Confidentialité

- Les liens et les cookies ne sont envoyés qu'à l'application sur votre propre ordinateur (`127.0.0.1`).
- Les cookies ne sont envoyés que pour un lien isolé, uniquement pour le site de ce lien, et peuvent être désactivés dans les options.
- De la page elle-même, seules les sommes des liens envoyés sont transmises, jamais son texte.
- L'application efface le cookie d'un téléchargement de ses données enregistrées une fois celui-ci terminé.
- Rien n'est téléchargé sans votre confirmation dans l'application.

## Performances

Downtrail est conçu pour rester rapide avec un long historique. Mesuré sur 6 à 12 mois simulés d'utilisation intensive (10 000 et 30 000 téléchargements, avec les journaux des inachevés) sous Windows 11, depuis la 0.2.8 :

| | 10 000 téléchargements | 30 000 téléchargements |
|---|---|---|
| Démarrage jusqu'à la fenêtre | ~0,3 s | ~0,3–1,0 s |
| Travail de l'application par image | 0,7–1,1 ms | 0,9–1,5 ms |
| CPU au repos (au premier plan / réduite) | ~0–1 % / 0 % | ~0–1 % / 0 % |
| CPU avec 3 téléchargements actifs (premier plan / arrière-plan) | ~22–25 % / ~7 % d'un cœur | ~25 % / ~6 % |
| Fichier d'état / temps d'enregistrement | 3,9 Mo / 18 ms | 11,8 Mo / 49 ms |

Comment :
- **Lignes incrémentales :** la liste garde un cache des lignes affichées et ne relit que les téléchargements en cours ou modifiés ([src/ui/rows.rs](src/ui/rows.rs)) ; un compteur de changements global signale quand rien n'a changé, donc un long historique ne coûte rien par image. Le filtrage, le tri et les compteurs ne sont recalculés que lorsque ce dont ils dépendent change, et seules les lignes visibles sont animées.
- **Rythme d'affichage :** l'affichage n'est redessiné en continu que pendant un mouvement, plafonné à 60 i/s au premier plan et 30 i/s en arrière-plan. Une fenêtre réduite ou dans la zone de notification ne dessine rien ; les téléchargements continuent et la fenêtre se met à jour à sa réouverture (0,3 % de CPU mesuré dans la zone de notification avec un téléchargement en cours).
- **Zone de notification sans attente active :** « réduire dans la zone de notification » réduit la fenêtre et retire son bouton de la barre des tâches au lieu de la masquer. eframe attendrait sinon activement, à 100 % de CPU, des redessins que Windows n'envoie jamais aux fenêtres masquées.
- **Moteur de rendu :** wgpu avec Vulkan si la carte graphique le prend en charge, sinon Direct3D 12 (y compris WARP, le moteur logiciel de Windows, sur les PC et machines virtuelles sans GPU utilisable), et OpenGL en dernier. Les pilotes OpenGL de Windows attendent activement l'écran (mesuré : environ 100 % contre 22 % d'un cœur à 120 i/s), donc ils ne servent qu'en secours. Si un moteur ne démarre pas, Downtrail se relance avec le suivant. Sur les portables à deux puces graphiques, il demande la puce intégrée pour laisser la carte dédiée en veille.
- **Mémoire :** environ 200 Mo fenêtre ouverte (Gestionnaire des tâches ; environ 260 Mo avec 30 000 téléchargements) et 2 à 20 Mo réduite ou dans la zone de notification, où la mémoire inutilisée est rendue à Windows. Les polices sont lues sur le disque au besoin au lieu d'être copiées en mémoire.
- **Écritures sur disque :** chaque connexion met en tampon jusqu'à 256 Ko et écrit au moins toutes les 150 ms, hors des threads asynchrones, pour que de nombreuses connexions rapides ne deviennent pas des milliers de petites écritures.
- **Enregistrement :** les téléchargements terminés abandonnent leur carte des parties, le fichier d'état est un JSON compact et l'enregistrement se fait hors des threads asynchrones. La progression des téléchargements en cours est enregistrée toutes les 15 s, pour qu'un plantage fasse perdre peu.

Diagnostic (variables d'environnement) :
- `BYTERUSH_PERF=<fichier>` ajoute toutes les 5 s les temps par section (moyenne, p95, max) et les causes de redessin à `<fichier>`.
- `BYTERUSH_RENDERER=glow|vulkan|dx12` impose un moteur de rendu ; `BYTERUSH_SOFTWARE=1` utilise le moteur logiciel de Windows.
- `BYTERUSH_DATA_DIR=<dossier>` lance une copie isolée avec ses données dans ce dossier, à côté d'un Downtrail installé sans y toucher (pas de passage à l'instance unique, pas de changement de Démarrer avec Windows). Pratique pour tester et mesurer.
- Avec `BYTERUSH_PERF`, le journal enregistre aussi les étapes du démarrage, le temps entre les images (`ui.frame_gap`) et les images en retard (« hitch »).
- `BYTERUSH_BENCH_STATE=<state.json> cargo test --release bench_history -- --ignored --nocapture` mesure le temps de chargement et d'enregistrement d'un historique donné.

## Langues

Les textes de l'interface sont dans [locales/](locales), un fichier JSON par langue, intégré à la compilation. Pour ajouter une langue :

1. Copiez `locales/en.json` vers `locales/<code>.json` et traduisez les valeurs. Gardez chaque `{espace réservé}`.
2. Ajoutez une variante à `Language` dans [src/i18n.rs](src/i18n.rs) (`ALL`, `native_name`, `source` et `detect`).
3. Lancez `cargo test`. Un test échoue si une clé manque, est en trop, est vide ou n'a pas les mêmes espaces réservés que l'anglais.

Le chinois et le japonais utilisent les polices de Windows (Microsoft YaHei, Yu Gothic) en secours, pour que les noms de fichiers dans ces écritures s'affichent dans toutes les langues.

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

## Compiler

```sh
cargo run --release
cargo test
```

Avec la chaîne d'outils MSVC par défaut (Visual Studio Build Tools installés), rien d'autre n'est nécessaire. Avec la chaîne `x86_64-pc-windows-gnu`, installez MinGW-w64 (par exemple `winget install BrechtSanders.WinLibs.POSIX.MSVCRT`), copiez [.cargo/config.example.toml](.cargo/config.example.toml) vers `.cargo/config.toml` et complétez ses chemins.

Les données de l'application (liste de téléchargements, files, réglages) sont enregistrées dans `%APPDATA%\Downtrail\Downtrail\data\state.json` (ou dans `data\` à côté de l'exe en mode portable). Pendant les téléchargements, leur progression est écrite toutes les 15 s dans un petit `progress.json` à côté, pour ne pas réécrire tout l'historique à chaque fois.

### Installateur

```powershell
winget install JRSoftware.InnoSetup   # une fois ; nécessite Inno Setup 6.7 ou plus récent
scripts\build-installer.ps1           # compile l'exe de la version, puis dist\Downtrail-<version>-setup-x64.exe
```

L'installateur ([installer/downtrail.iss](installer/downtrail.iss)) :

- installe pour l'utilisateur actuel sans demande d'administrateur (`%LOCALAPPDATA%\Programs\Downtrail`), ou pour tous les utilisateurs dans Program Files si vous le choisissez ;
- ajoute un raccourci dans le menu Démarrer (et éventuellement sur le bureau) portant l'identifiant de notification de l'application, pour que les notifications Windows et le regroupement dans la barre des tâches fonctionnent ;
- existe en 7 langues et suit le mode clair ou sombre de Windows ;
- demande à un Downtrail lancé d'enregistrer et de se fermer avant une mise à jour ou une désinstallation ;
- à la désinstallation, demande s'il faut aussi supprimer la liste de téléchargements et les réglages (les fichiers téléchargés ne sont jamais touchés).

Installation silencieuse : `Downtrail-<version>-setup-x64.exe /VERYSILENT /CURRENTUSER`. L'installateur et le zip portable contiennent [THIRD-PARTY-LICENSES.txt](THIRD-PARTY-LICENSES.txt) (ouvert depuis Paramètres → À propos) ; régénérez-le avec `python scripts/gen-third-party-licenses.py` quand les dépendances changent. Les images de l'assistant sont produites à partir du logo par `scripts\render-installer-art.ps1`.

## Organisation du code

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

(L'organisation du code reste en anglais, comme les commentaires du code.)

## Licence

[MIT](LICENSE)
