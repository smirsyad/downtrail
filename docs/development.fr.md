# Développement

[← README](../README.fr.md)

## Compiler

```sh
cargo run --release
cargo test
node scripts/check.js   # tout : cargo test et les vérifications de l'extension et des traductions
```

Avec la chaîne d'outils MSVC par défaut (Visual Studio Build Tools installés), rien d'autre n'est nécessaire. Avec la chaîne `x86_64-pc-windows-gnu`, installez MinGW-w64 (par exemple `winget install BrechtSanders.WinLibs.POSIX.MSVCRT`), copiez [.cargo/config.example.toml](../.cargo/config.example.toml) vers `.cargo/config.toml` et complétez ses chemins.

Les données de l'application (liste de téléchargements, files, réglages) sont enregistrées dans `%APPDATA%\Downtrail\Downtrail\data\state.json` (ou dans `data\` à côté de l'exe en mode portable). Pendant les téléchargements, leur progression est écrite toutes les 15 s dans un petit `progress.json` à côté, pour ne pas réécrire tout l'historique à chaque fois.

### Installateur

```powershell
winget install JRSoftware.InnoSetup   # une fois ; nécessite Inno Setup 6.7 ou plus récent
scripts\build-installer.ps1           # compile l'exe de la version, puis dist\Downtrail-<version>-setup-x64.exe
```

L'installateur ([installer/downtrail.iss](../installer/downtrail.iss)) :

- installe pour l'utilisateur actuel sans demande d'administrateur (`%LOCALAPPDATA%\Programs\Downtrail`), ou pour tous les utilisateurs dans Program Files si vous le choisissez ;
- ajoute un raccourci dans le menu Démarrer (et éventuellement sur le bureau) portant l'identifiant de notification de l'application, pour que les notifications Windows et le regroupement dans la barre des tâches fonctionnent ;
- existe en 8 langues et suit le mode clair ou sombre de Windows ;
- demande à un Downtrail lancé d'enregistrer et de se fermer avant une mise à jour ou une désinstallation ;
- à la désinstallation, demande s'il faut aussi supprimer la liste de téléchargements et les réglages (les fichiers téléchargés ne sont jamais touchés).

Installation silencieuse : `Downtrail-<version>-setup-x64.exe /VERYSILENT /CURRENTUSER`. L'installateur et le zip portable contiennent [THIRD-PARTY-LICENSES.txt](../THIRD-PARTY-LICENSES.txt) (ouvert depuis Paramètres → À propos) ; régénérez-le avec `python scripts/gen-third-party-licenses.py` quand les dépendances changent. Les images de l'assistant sont produites à partir du logo par `scripts\render-installer-art.ps1`.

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

<a id="packaging-for-the-stores"></a>
## Empaquetage pour les boutiques

```powershell
powershell -ExecutionPolicy Bypass -File scripts\package-extension.ps1
```

Cela crée deux zips dans `dist\`, chacun avec le manifeste attendu par sa boutique :

| Fichier | À envoyer sur | Différences du manifeste |
|---|---|---|
| `downtrail-extension-chrome-<version>.zip` | Chrome Web Store, Microsoft Edge Add-ons | Seulement `background.service_worker` ; clés Firefox retirées |
| `downtrail-extension-firefox-<version>.zip` | addons.mozilla.org | `background.scripts`, identifiant du module, `data_collection_permissions: none` |

Augmentez `version` dans `extension/manifest.json` avant chaque envoi ; les boutiques refusent une version déjà reçue.

## Fiche des boutiques

[store/](../store) contient tout le nécessaire pour la soumission : [texte de la fiche, justification des permissions et réponses sur l'usage des données](../store/listing.md), la [politique de confidentialité](../store/privacy-policy.md) (et une [version HTML](../store/privacy-policy.html)), et les images de `store/assets` (cinq captures en 1280×800, des vignettes promotionnelles en 440×280 et 1400×560, et les icônes). Les images sont générées à partir de `store/src/*.html` avec `scripts\render-store-assets.ps1`.

<a id="performance"></a>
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
- **Lignes incrémentales :** la liste garde un cache des lignes affichées et ne relit que les téléchargements en cours ou modifiés ([src/ui/rows.rs](../src/ui/rows.rs)) ; un compteur de changements global signale quand rien n'a changé, donc un long historique ne coûte rien par image. Le filtrage, le tri et les compteurs ne sont recalculés que lorsque ce dont ils dépendent change, et seules les lignes visibles sont animées.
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

Les textes de l'interface sont dans [locales/](../locales), un fichier JSON par langue, intégré à la compilation. Pour ajouter une langue :

1. Copiez `locales/en.json` vers `locales/<code>.json` et traduisez les valeurs. Gardez chaque `{espace réservé}`.
2. Ajoutez une variante à `Language` dans [src/i18n.rs](../src/i18n.rs) (`ALL`, `native_name`, `source` et `detect`).
3. Lancez `cargo test`. Un test échoue si une clé manque, est en trop, est vide ou n'a pas les mêmes espaces réservés que l'anglais.

Le chinois et le japonais utilisent les polices de Windows (Microsoft YaHei, Yu Gothic) en secours, pour que les noms de fichiers dans ces écritures s'affichent dans toutes les langues.

## Identité visuelle

Le logo est une flèche de téléchargement qui tombe vite, avec des traînées de vitesse, et se pose sur un plateau, dans un dégradé violet → bleu → cyan (`#8B5CFF → #5B7CFF → #17C3F2`).

- Source : [assets/icon.svg](../assets/icon.svg)
- Dans l'application, il affiche l'image de l'icône au repos et passe à un dessin vectoriel ([src/ui/widgets.rs](../src/ui/widgets.rs) `paint_logo`) dont les traînées défilent vers le bas pendant les téléchargements. Pendant un téléchargement, un champ d'étoiles en « vitesse lumière » défile derrière le logo et le nom : les étoiles jaillissent de la flèche, plus vite avec la vitesse et plus nombreuses avec les connexions.
- Le nom s'écrit « Down » dans la couleur du texte et « trail » dans la couleur d'accent, qui suit donc l'accent choisi dans les Paramètres ; le dégradé de la marque n'apparaît que dans le logo.
- Le reste de l'interface reste sobre : les icônes de la barre latérale sont monochromes (l'accent marque celle qui est sélectionnée), et la couleur est réservée aux états : progression, point d'activité, badges d'état.
- La couleur d'accent par défaut est l'indigo « Downtrail » (`#6270FF`).

Pour régénérer toutes les icônes (fenêtre, `.exe`, extension) après avoir modifié le SVG :

```sh
cargo run --example gen_icons --features icons
```
