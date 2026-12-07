# Horizon — guide détaillé

*Présentation et installation : [README](../README.md). Développement : [CONTRIBUTING.md](../CONTRIBUTING.md).*

Ce guide décrit en détail chaque fonction, les fichiers de configuration et les casques reconnus.

## Ce que fait Horizon

- Une barre par écran, qui réserve sa place (les fenêtres maximisées commencent dessous) ;
  style « îlots » (écran principal) ou « graphique » (les autres), au choix par écran.
- **Modulaire** : clic droit sur une barre → « Modifier la barre » ; glisser les widgets, « + »
  pour en ajouter, clic droit sur un widget pour ses réglages, le retirer ou l'envoyer sur un
  autre écran ; Ctrl+Z annule, Échap termine. Tout est enregistré automatiquement.
- **Barre haute** (Réglages d'Horizon › Barres › Hauteur, ou clic droit › Hauteur : 240 à
  640 px, ou une autre entre 40 et 900) : la bande du haut reste la même, et dessous des
  **tuiles** montrent le panneau d'un widget (musique, audio, météo, système, sessions
  Claude…) en rangées. Elles s'ajoutent (« Ajouter une tuile », seulement les widgets qui ont
  un panneau), se retirent et se glissent entre la bande et les tuiles en mode édition. Revenue
  à la hauteur normale, la barre garde ses tuiles pour plus tard. Le panneau surgissant d'un
  widget de la bande s'ouvre sous la bande, par-dessus les tuiles.
- **Volet des tuiles** (clic droit › Tuiles, ou Réglages d'Horizon › Barres › Tuiles) : au lieu
  d'occuper la hauteur de la barre, les tuiles peuvent vivre dans un volet qui descend
  par-dessus les fenêtres. Seule la bande reste réservée : utile sur un écran vertical ou
  petit. « Volet au clic » : le bouton ▾ au bout de la barre l'ouvre et le ferme ; « Volet au
  survol » : il s'ouvre aussi quand la souris s'attarde sur le bouton et se ferme quand elle
  quitte la barre. Le volet prend la hauteur de ses tuiles (jusqu'à presque tout l'écran), se
  ferme au clic ailleurs et ne prend pas le focus de l'appli en cours. « Sous la barre » garde
  le fonctionnement de la barre haute (les barres d'avant restent ainsi ; une nouvelle barre
  part en « Volet au clic »).
- **Souris** : chaque barre est « Cliquable », « Survol seul » (panneaux au survol, clics sans
  effet : le défaut de l'écran du haut) ou « Information seule » (Réglages d'Horizon › Barres).
  Survol d'un widget = aperçu dans un panneau (passage d'un widget voisin à l'autre sans
  fermeture) ; clic = action du widget (ses boutons), sinon le panneau épinglé (il garde le
  focus : Tab, Échap ou un clic ailleurs le ferme) ; les actions destructrices (éteindre
  l'éclairage, quitter un salon) sont dans les panneaux ; un widget vide ou pas réglé ouvre ses
  réglages. Barre trop chargée pour son écran : titre du média et dernière notification
  raccourcis, puis les widgets qui grandissent avec leur nombre d'éléments (raccourcis,
  sessions Claude) sont limités : ils montrent ce qui tient et une pastille « +N », dont le
  survol ouvre un panneau avec tous les éléments. Aucun widget n'est masqué tant que ça suffit ;
  en tout dernier recours, des widgets secondaires le sont (suggestions, météo, éclairage…).
  Barre large (écran du haut) : lieu de l'événement, ancienneté de la notification, message des
  sessions Claude.
- Widgets : lecture en cours (pochette, commandes, molette ±10 s avec bulle « +20 s · 2:43 »),
  raccourcis à icône libre (logo,
  image ou icône de l'appli sans flèche), notifications (et îlot dynamique), processeur / GPU /
  mémoire (courbes ou jauges, détail au survol), micro, horloge, sessions Claude Code (module
  intégré, à activer), suggestions selon l'usage (applis utilisées, historique de Vivaldi), batterie du
  casque, météo (Open-Meteo ; une à trois villes dans les réglages : la première dans la barre, toutes
  résumées dans le panneau, un clic montre le détail de l'une), agenda (adresses iCal secrètes, lien de
  visio), fenêtres ouvertes par écran (clic : ramener ici ; clic droit : envoyer vers un autre
  écran). Serveurs, [Essaim](https://github.com/KingsRequin/essaim) et Quota Claude sont des
  plugins de la bibliothèque (voir « Plugins »).
- **Barre de départ** : une installation neuve ne reçoit que l'essentiel (gauche | centre |
  droite). Écran principal : lecture en cours | raccourcis | notifications, système, horloge ;
  écran du haut : horloge (avec la date) | lecture en cours | notifications, système ; écran
  vertical : raccourcis | notifications, système, horloge ; autre écran : raccourcis | lecture en
  cours | système, horloge. Tout le reste s'ajoute : les widgets d'Horizon par le « + » du mode
  édition, les modules intégrés et les plugins par Réglages d'Horizon › Plugins. Une mise à jour
  ne pose jamais de widget sur une barre existante.
- **Raccourcis** : pastille sous l'icône quand l'appli a une fenêtre ouverte (relevé léger des
  fenêtres toutes les 2 s et à chaque changement de premier plan ; `.lnk`, exe et
  `shell:AppsFolder`, pas les URL ni les `.url`). Clic = l'appli ouverte revient au premier
  plan, sinon elle est lancée ; Maj+clic = nouvelle instance.
- **Ne pas déranger** (bouton du panneau des notifications, ou clic droit sur une barre → « Ne
  pas déranger » ; gardé dans `%APPDATA%\Horizon\dnd.json`) : l'îlot ne montre plus les
  notifications (elles restent dans le panneau) ; lune à la place de la cloche. « Réglages… » du
  widget Notifications : « Claude attend » et alertes d'état (batterie faible) restent affichés
  (par défaut oui). Les alertes des plugins sont masquées.
- **Notifications** : clic sur une notification du panneau = son appli (elle devient lue) ; au
  survol, « Écarter » (retirée aussi du centre de notifications de Windows) et « Couper »
  l'appli (plus d'îlot ni de compte dans Horizon ; liste « Coupées » en bas du panneau,
  `%APPDATA%\Horizon\notifs.json`). Sur une barre sans clic, la dernière notification de moins
  de 10 min s'affiche en texte, puis la cloche.
- **Micro** : le bouton coupe le micro par défaut de Windows (« Micro Windows (CABLE Output) —
  ouvert »).
- **Minuteur et chronomètre** (clic sur l'horloge) : deux onglets. *Minuteur* : préréglages (5,
  15, 25, 50 min par défaut), durée libre (« 12 », « 1 h 30 » puis Entrée) ou pomodoro en boucle
  (durées dans Réglages d'Horizon › Minuteur). *Chronomètre* : compte le temps écoulé, sans fin.
  Une séance à la fois ; temps restant (ou écoulé) à côté de l'horloge, pause, « +5 min » (ou
  « Zéro » pour le chronomètre), arrêt. Fin ou changement de phase : alerte dans l'îlot (même en
  NPD). Option « Ne pas déranger pendant la séance » (pas pendant les pauses du pomodoro).
  **Fenêtre flottante** (bouton en haut du panneau pendant une séance, ou palette) : petite
  fenêtre toujours au premier plan, à placer d'un glisser n'importe où, sur n'importe quel écran,
  avec pause et arrêt ; elle revient à chaque séance jusqu'à sa croix, à la même place
  (`timer-float.json`). L'état est tenu par Rust (partagé par les barres).
- **Palette de commandes** : Ctrl+Alt+P (`[palette]` `hotkey` dans `settings.toml`, par
  exemple `"Win+Shift+P"` ; vide = désactivée ; relu au démarrage, raccourci déjà pris signalé
  dans le journal). Le raccourci est rendu à l'appli plein écran qui a le premier plan (un jeu
  reçoit la combinaison, la palette ne s'ouvre pas par-dessus) et repris quand elle le perd.
  Fenêtre au centre de l'écran de la souris : raccourcis des barres,
  suggestions, applis du menu Démarrer, profils, sorties audio et micros, micro, sortie audio
  suivante, sessions Claude (Entrée = terminal, Tab = oublier), « Ne pas déranger », minuteur
  (préréglages, pomodoro, chronomètre, pause, +5 min, remise à zéro, fenêtre flottante, arrêt),
  lecture / pause / suivant / précédent,
  recharger les barres, mode édition, réglages, quitter, entrées des plugins (le plugin Serveurs
  y met « SSH : nom » et « Web : nom »). Recherche
  floue (lettres dans l'ordre, débuts de mot, usage : `palette.json`). ↑↓, Entrée, Tab (action
  secondaire : emplacement d'une appli, oublier une session), Échap ou clic ailleurs ferme.
- **Sessions Claude Code** (module intégré, à activer : voir « Plugins » ; hooks, voir
  Installation) : au survol du widget, panneau des
  sessions (projet, état travaille / attend / terminé et depuis quand, message d'attente ou
  début de la dernière réponse, branche git, fichiers modifiés, commits non poussés ; git relu à
  chaque fin de réponse et à l'ouverture du panneau). Clic sur une session (panneau ou pastille)
  → la fenêtre de son terminal revient au premier plan (le hook envoie la chaîne de ses
  processus parents et la fenêtre de sa console ; Windows Terminal, console classique, VS Code).
  Une session qui attend garde sa pastille « ● deskbar attend · 2 min » tant qu'elle attend ;
  les terminées ne sont que dans le panneau (sauf barre large). « × » dans le panneau oublie
  une session morte.
  **Autorisations** (hook `PermissionRequest`) : dès que Claude Code demande d'utiliser un
  outil, la pastille devient « deskbar demande Bash · 1 min » (bouclier orange), le panneau
  montre l'outil et la commande (ou le fichier, l'adresse), l'îlot l'annonce ; clic = terminal.
  Horizon observe seulement : son hook ne répond rien, la décision reste au terminal (ou à un
  autre hook lancé à côté). Page « État » : « Autorisations Claude » (dernière demande reçue).
  **Consommation** : le panneau montre pour chaque session ses jetons du jour (sous-agents
  compris) et le remplissage du contexte, puis le total du jour par projet. Lu dans les
  transcriptions `~/.claude/projects/…/<session>.jsonl` (format non documenté : approximatif ;
  jetons « neufs » = entrée + écriture du cache + sortie, relectures du cache à part ; fenêtre de
  contexte supposée de 200 k, ou 1 M dès qu'une session la dépasse). Diagnostic :
  `cargo run -p horizon-core --example claude_usage -- <fichier.jsonl>`.
  **Captures → Claude** (`[features] capture_to_claude`, actif par défaut) : une nouvelle image
  dans Images › Captures d'écran est proposée 15 s dans l'îlot (miniature, « Envoyer à
  deskbar ») pour la session qui attend, sinon la dernière terminée. Clic : son terminal revient
  au premier plan et le chemin y est collé (presse-papiers + Ctrl+V) ; jamais Entrée.
- **Téléphone** (module intégré, à activer : voir « Plugins ») : la batterie du téléphone
  Android sur la barre, envoyée par l'appli Horizon Mobile
  (`github.com/KingsRequin/horizon-mobile`). L'activer ouvre sa page (aussi : palette,
  « Appairer un téléphone… », ou les réglages du widget) : 1) *Autoriser* pose la règle du
  pare-feu de Windows (une seule, « Horizon Mobile », pour les réseaux privés seulement ; Windows
  demande une autorisation d'administrateur) ; 2) le premier QR code mène à l'appli ; 3)
  *Afficher le code* montre le QR d'appairage, à viser depuis l'appli (valable 5 minutes, pour
  un seul téléphone ; quitter la page l'annule). Le widget (menu « + ») montre une pastille par
  appareil reçu : pourcentage, éclair en charge, couleur d'alerte sous le seuil (15 % par
  défaut, réglable dans la page, 0 = jamais ; l'îlot prévient une fois), estompée quand la
  mesure date. La page liste les téléphones appairés (« Connecté », « Vu il y a 3 h ») ; en
  retirer un (annulable 5 s) ferme sa session et rend son jeton inutilisable. Le PC et le
  téléphone doivent être sur le même réseau ; rien ne passe par Internet. Module désactivé :
  Horizon n'écoute plus et le widget disparaît. **Télécommande** (Horizon 0.9, appli 0.2) :
  depuis l'appli, lecture et pause, morceau précédent ou suivant, position, choix de la lecture
  à suivre, volume général et muet, avec la pochette ; les commandes apparaissent aussi dans le
  volet et sur l'écran verrouillé du téléphone. Chaque téléphone a ses droits, sous son nom dans
  la page : *Télécommande* (accordée à l'appairage, à décocher pour un téléphone qui ne doit que
  donner sa batterie). Rien n'est envoyé au téléphone qui ne regarde pas : l'état de la lecture
  part à chaque changement, la pochette une fois par morceau, le volume seulement pendant que
  l'écran Télécommande est ouvert. **Mixeur et actions** (Horizon 0.10, appli 0.3) : sur la
  télécommande, la sortie audio (passer à la suivante, ou la choisir) et le volume et le muet de
  chaque appli qui a du son ; sur l'accueil de l'appli, verrouiller le PC, ne pas déranger, le
  minuteur (durées des réglages du minuteur, pause, arrêt ; le chronomètre n'y paraît pas) et la
  batterie du casque du PC. Droit
  *Son et actions*, sous *Télécommande* dans la page (accordé à l'appairage). Le mixeur n'est
  envoyé que pendant que la télécommande est ouverte, les actions pendant que l'accueil l'est,
  et seulement quand ils changent (le minuteur part en temps restant, l'appli le décompte).
  **Clavier et souris** (Horizon 0.11, appli 0.4) : le téléphone devient un pavé tactile (un
  doigt : pointeur ; appui à un, deux ou trois doigts : clic gauche, droit, milieu ; deux
  doigts : défilement ; pincer : zoom ; double appui maintenu : glisser) et un clavier (texte du
  clavier du téléphone, touches spéciales et raccourcis). Droit *Clavier et souris*, jamais
  accordé d'office : à cocher dans la page. Chaque fois qu'un téléphone se met à saisir, l'îlot
  l'annonce (même en *ne pas déranger*) et un clavier reste sur les barres tant qu'il saisit ;
  un clic sur l'un ou l'autre coupe (le droit est décoché). Rien ne passe tant que la session
  est verrouillée. Protocole : [PHONE.md](PHONE.md).
- **Bascule audio du casque** (Réglages d'Horizon › Son et média ; désactivée tant qu'aucune sortie
  de repli n'est choisie) : casque éteint (deux lectures d'affilée, relu toutes les 5 s), la
  sortie par défaut passe sur la sortie de repli ; rallumé, elle revient à celle d'avant, sauf si
  une autre sortie a été choisie entre-temps. 15 s au moins entre deux bascules. L'îlot le dit.
- **Mode jeu** (`[features] game_mode`, actif par défaut) : appli plein écran sur l'écran
  principal → capture du son et spectre coupés, mesures système toutes les 6 s (sauf panneau
  Système ouvert), import Vivaldi retardé ; ligne « Mode jeu » dans la page « État ». Mesure par
  poste : `cargo run --release -p horizon-sys --example game_mode_cost`.
- **Alerte « Claude attend »** (réglages du widget) : quand une session attend ou a terminé,
  l'îlot de l'écran principal montre le projet et le message (clic = terminal au premier plan).
  Une seule alerte par attente. Le signal lumineux (plugin Prisme) ne part que pour une vraie
  question (autorisation, question à choix, dialogue), pas à la fin d'une réponse.
- **Profils** : clic droit sur une barre → Profil. Chaque profil garde sa disposition ; une
  appli associée (fenêtre « Gérer les profils… ») active son profil tant qu'elle est au premier
  plan, le profil choisi revient 2 s après.
- **Animations de la musique**, écran par écran (*Réglages d'Horizon › Barres*, ou clic droit
  sur la barre › Musique ; `music` de chaque barre dans `layout.json`, annulable par Ctrl+Z en
  mode édition), dans la couleur de la pochette :
  - *Animation* de la barre : aucune, bords (lueur de la basse, flash de la grosse caisse),
    respiration (fond teinté par le volume, pochette qui bat), onde de kick (une vague traverse
    chaque îlot de bout en bout), ligne d'horizon (filet au bas des îlots ou de la bande, d'où
    partent deux éclats), lumière qui tourne (autour de l'îlot de la lecture en cours ; barres
    en îlots seulement).
  - *Fond de la lecture en cours* : aucun, halo, aurore (trois nappes : graves, médiums, aigus),
    spectre, ruban (le spectre fondu en une vague), points, capsules (à côté du titre).
  - *Barre de progression* : simple, ou vivante (la part lue ondule avec le son).

  Une barre neuve reçoit le préréglage de son style (halo et bords en îlots, spectre et bords en
  graphique), qui suit un changement de style tant qu'il n'a pas été touché. Les réglages
  globaux de 0.7.2 et 0.7.3 (`[music]`, `bar_pulse`) sont repris une fois sur chaque barre. En
  pause ou dans un silence, tout retombe en douceur ; rien ne bouge en mode jeu ni si Windows
  demande moins d'animations (relu toutes les 5 s).
- **Couleur du fond d'écran** (`[features] wallpaper_accent`, `windows_accent`) : hors lecture,
  l'accent vient du fond de l'écran principal, relu chaque minute (`PrintWindow` du bureau avec
  `PW_RENDERFULLCONTENT` : Wallpaper Engine et ses listes de lecture compris, ~25 ms ; rien en
  mode jeu ni en absence). Il va aux barres et à l'accent de Windows ; l'accent d'origine de
  Windows est gardé dans
  `%APPDATA%\Horizon\accent-windows.json` et remis quand la fonction est coupée. Un fond animé ne
  change l'accent que si la teinte bouge vraiment (`accent::same_accent`).
- **Volume et média** (`[features] osd`, `osd_track`) : à la place de l'affichage de Windows,
  un îlot au centre de la barre principale montre le volume (changé ailleurs qu'Horizon :
  touches, autre appli), la touche de lecture pressée (crochet du shell `HSHELL_APPCOMMAND`, pas
  de crochet clavier) et chaque nouveau morceau. L'îlot XAML de Windows est poussé hors écran
  tant que la barre principale est visible ; il revient en plein écran, si la fonction est
  coupée et à la fermeture (pas après un plantage : redémarrer l'Explorateur le remet).
- La barre d'un écran se cache quand une fenêtre y est en plein écran ; elle revient si la
  souris reste 150 ms dans les 12 px du haut de l'écran (traverser vers l'écran du dessus ne
  la fait pas apparaître). Un curseur caché, comme dans un jeu qui capture la souris, ne la
  fait jamais revenir ; pour un jeu dont les menus touchent le haut de l'écran, décocher
  *Réglages d'Horizon › Barres › Faire revenir la barre avec la souris* : elle ne revient
  alors qu'à la fin du plein écran.
- Molette sur une zone vide d'une barre : volume général. L'écran du haut s'assombrit la nuit.
- **Panneau Audio** (survol du widget micro) : sortie et micro par défaut (clic = devient
  le défaut pour la console, le multimédia et les communications), épingle = favori en tête
  (les autres périphériques se replient derrière « N autres » ; favoris dans
  `%APPDATA%\Horizon\audio.json`), volume général et muet, volume et muet de chaque appli qui a
  une session audio (point vert = joue). Le panneau média montre le volume de l'appli qui joue
  quand sa lecture a pu être reliée à sa session audio (AUMID du raccourci du menu Démarrer, nom
  d'exe ; sinon pas de curseur). Molette sur un curseur : ±2 %. L'état n'est relu (toutes les
  400 ms) que pendant qu'un de ces panneaux est ouvert.
- Batterie faible du casque : annoncée une fois dans l'îlot dynamique quand le niveau passe
  sous le seuil (15 % par défaut, « Réglages… » du widget, ou aucune alerte) ; réarmée après une
  remontée de 5 points ou une charge.
- Sortie de veille : météo, agenda et casque sont relus une fois le réseau revenu. La
  météo d'une ville n'est chargée qu'une fois pour toutes les barres et le panneau.
- **Mises à jour** (`[features] auto_update`, Réglages d'Horizon › Général) : une version
  installée depuis les Releases cherche la dernière version sur GitHub une minute après le
  démarrage puis toutes les 12 h, télécharge `horizon.exe` et `horizon-hook.exe`, vérifie leurs
  empreintes (`SHA256SUMS` de la Release) et les installe au démarrage suivant. L'îlot l'annonce
  (clic : installer et redémarrer tout de suite) ; page « État », ligne « Mises à jour » :
  rechercher maintenant, ou installer. Si la nouvelle version ne peut pas être lancée,
  l'ancienne est remise. Une compilation depuis les sources ne se met pas à jour seule.

## Discord vocal

Le widget *Discord vocal* (et la partie Krisp du widget *Micro*) parle au RPC local de Discord,
celui des overlays de streaming : salon en cours, participants, qui parle, micro et son. Par
défaut, Horizon se présente comme **StreamKit** (l'application de Discord pour les overlays) :
la première fois, Discord demande d'autoriser StreamKit (une fenêtre dans Discord), puis plus
rien. Le jeton est gardé dans le Gestionnaire d'identifiants de Windows ; page « État », ligne
« Discord vocal ».

- Dans la barre, seuls ceux qui parlent ont leur avatar (5 au plus), suivis du nombre de
  participants ; le panneau du salon les montre tous.
- Les commandes (micro, son, quitter le salon, volume d'un participant, suppression de bruit)
  passent si Discord les permet à l'application ; sinon le widget reste en lecture seule.
- **Ta propre application Discord** (portail des développeurs, avec `http://localhost` dans
  *RPC Origins*) : `client_id` et `client_secret` dans la section `[discord]` de
  `settings.toml`.
- Le statut « Ne pas déranger » de Discord n'est pas accessible par ce RPC.
- L'autorisation n'est demandée que si un widget Discord vocal ou Micro est sur une barre.

## Plugins (préversion)

Un plugin ajoute un widget (et son panneau) sans toucher à Horizon : un dossier
`%APPDATA%\Horizon\plugins\<id>\` avec `plugin.json`, `widget.slint`, éventuellement
`panel.slint` et `main.js`. Horizon le voit en moins d'une seconde, sans redémarrer, et le
recharge à chaque modification d'un de ses fichiers. Deux exemples :
[`examples/plugins/`](../examples/plugins) (un compteur avec script, panneau et réglage ; un
chronomètre en Slint seul).

- **Ajouter un plugin** : page « Plugins » (Réglages d'Horizon › Plugins), rubrique
  « Bibliothèque » : les plugins publiés sur GitHub
  ([KingsRequin/horizon-plugins](https://github.com/KingsRequin/horizon-plugins)), avec ce que
  chacun demande ; *Installer* le télécharge (taille et empreinte SHA-256 vérifiées), puis il
  s'ajoute à une barre en mode édition (*Ajouter un widget*). Un plugin installé de là se met à
  jour seul (liste relue 90 s après le démarrage puis toutes les 6 h) et se retire depuis sa
  tuile. À la main : copier son dossier dans `plugins`. Rubrique « Installés » : une tuile par
  plugin (état, coût, action).
- **Dans la bibliothèque** :
  *Serveurs (homelab)* : hôtes de `~/.ssh/config` et machines ajoutées à la main, testés toutes
  les 60 s (port TCP ou requête HTTP(S)), hors ligne après deux échecs de suite ; chute et retour
  annoncés dans l'îlot (alerte de plugin : masquée pendant « Ne pas déranger ») ; terminal SSH
  et interface web depuis le panneau ou la palette ; réglages en liste (une ligne avec l'alias
  ssh d'un hôte le renomme, le règle ou le masque ; une ligne avec une adresse ajoute une
  machine).
  *Essaim (curseur)* : pause d'un clic, choix du preset (Essaim 0.13 ou plus récent), ouverture
  des réglages d'Essaim.
  *Quota Claude* : session de 5 h, semaine, limites par modèle, lus à l'API d'Anthropic avec la
  connexion de Claude Code (`%USERPROFILE%\.claude\.credentials.json` ; `CLAUDE_CONFIG_DIR`
  n'est pas suivi).
- **Anciens widgets d'Horizon** : Serveurs, Essaim et Quota Claude étaient intégrés. À la mise à
  jour, leur plugin prend la place du widget sur les barres (même place, mêmes réglages) :
  Horizon le télécharge au démarrage et accepte d'office ce qu'il demande, puisque la fonction
  tournait déjà avec ces droits. Hors ligne, il réessaie (après 1 min, 5 min, puis toutes les
  30 min) et à chaque lancement.
- **Modules intégrés** (même page) : des fonctions qui restent dans Horizon, parce qu'elles
  demandent plus que ce qu'un plugin peut faire, mais ne tournent que si elles sont activées
  (*Activer* / *Désactiver*). Aujourd'hui : Sessions Claude Code et Téléphone (`[features] phone`, activé d'office
  seulement si son widget est sur une barre ou si un téléphone est déjà appairé). Sessions
  Claude Code désactivé : pas de widget
  (barres, menu « + », réglages), hooks ignorés et récepteur non démarré au lancement, lignes
  « Hooks Claude Code » et « Autorisations Claude » absentes de la page « État », réglages
  « Claude attend » et « Captures d'écran vers Claude » absents de la page « Alertes ».
  `[features] claude_sessions` dans `settings.toml` ; non réglé, le module n'est activé que si
  son widget est déjà sur une barre ou si les hooks d'Horizon sont dans les réglages de Claude
  Code : rien ne change pour une installation existante, et une installation neuve ne lance rien
  tant que l'installateur n'a pas posé les hooks ou que le module n'est pas activé.
- **Écrire un plugin** : page « Plugins » › *Nouveau plugin* crée un modèle (posé sur la barre
  principale, dossier ouvert) avec le guide [PLUGINS.md](PLUGINS.md), écrit pour être donné à
  une IA. `horizon.exe --check-plugin <dossier>` vérifie un plugin sans le charger (erreurs
  avec fichier et ligne).
- **Accord** : un plugin qui veut se connecter à une application du PC, lire un fichier, joindre
  un site, tester si des machines répondent, ouvrir un terminal SSH ou recevoir des événements
  d'Horizon le déclare ; rien n'est chargé tant que ces
  demandes n'ont pas été acceptées (page « Plugins » › *Autoriser*, avec la liste en clair). Une
  mise à jour du plugin qui demande plus redemande l'accord.
- **Bac à sable** : le script n'a que l'objet `horizon` (ni fichiers, ni réseau, ni programmes
  hors de ce qui est déclaré), 50 ms par appel et 32 Mo au plus. Images et polices par chemin
  sont refusées dans l'interface.
- **Budget** : un plugin qui prend plus de 2 % d'un cœur pendant une minute, ou dont le script
  plante trois fois en une minute, est désactivé (alerte dans l'îlot) ; page « Plugins » :
  *Réactiver*. Trop gourmand, il est réessayé au lancement suivant. Seul son temps processeur
  compte (pas les ralentissements du PC). Un plugin absent de toutes les barres ne coûte rien.
- **Réglages** : ceux que le plugin déclare apparaissent dans *Réglages…* de son widget ; un
  secret (jeton, mot de passe) est gardé dans le Gestionnaire d'identifiants de Windows.
- **Préversion** : l'API peut encore changer. `"api"` est le niveau dont le plugin a besoin
  (`0` ou `1`) ; une version d'Horizon plus ancienne ne propose pas un plugin d'un niveau
  qu'elle ne connaît pas.

## Installation

Voir le [README](../README.md#installation) ; depuis les sources : [CONTRIBUTING.md](../CONTRIBUTING.md).

## Casques reconnus

Batterie lue directement (HID, sans le logiciel du fabricant), protocoles repris de Halo Battery
(MIT) : un module par famille dans `crates/horizon-core/src/headset/` (Logitech PRO X 2
Centurion et HID++ : G533, G535, G633, G635, G733, G933, G935, G PRO, G PRO X ; Astro A50 Gen 5 ;
SteelSeries Arctis 1, 7, 7+, 9, Pro, Nova 3, 5, 7, Pro, Elite, GameBuds ; HyperX Cloud II, II Core,
III, III S, Alpha 2 ; Razer BlackShark V2 Pro, Barracuda Pro ; Corsair Void v2, Virtuoso, HS80
Max ; Audeze Maxwell ; JBL Quantum 910). À défaut, casques et écouteurs Bluetooth dont Windows
connaît la batterie. Sonde : `cargo run -p horizon-sys --example headset_probe`.

## Configuration

`%APPDATA%\Horizon\` :
- `layout.json` : disposition (modifiée par le mode édition ; un fichier illisible est mis de
  côté en `layout.json.bak` et la disposition par défaut est reprise) ;
- `dnd.json` : « Ne pas déranger » activé à la main, option du minuteur ;
- `timer-float.json` : fenêtre flottante du minuteur demandée ou non, et sa place ;
- `settings.toml` : `[night]` `start`, `end` (« 22:00 »), `opacity` (0–1) ; `[autohide]`
  `reveal` (la souris en haut de l'écran fait revenir une barre masquée ; `true` par défaut),
  `reveal_px` (hauteur de la zone de réapparition, px logiques, 200 au plus), `reveal_ms`
  (délai, 5000 au plus) ; `[palette]` `hotkey` (« Ctrl+Alt+P » par défaut ; Ctrl+Alt+Espace est souvent pris par la Command Palette de PowerToys). Créé seulement s'il n'existe pas ; jamais réécrit ensuite. Illisible,
  il est copié en `settings.toml.bak`, laissé en place, et les valeurs par défaut servent ;
- `palette.json` : nombre d'utilisations des entrées de la palette ;
- `audio.json` : sorties et micros favoris du panneau Audio ;
- `notifs.json` : applis dont les notifications sont coupées dans Horizon ;
- `usage.db` : base locale des suggestions (premier plan des applis, visites importées de
  Vivaldi) ;
- `tmp\` : copies temporaires de l'historique et des icônes de Vivaldi (lues sans le verrouiller) ;
- `phones.json` : téléphones appairés (nom, dernière connexion, empreinte de leur jeton : le
  jeton lui-même n'est gardé que par le téléphone) ; la clé du PC est dans le Gestionnaire
  d'identifiants de Windows (`Horizon/phone/key`) ;
- `horizon.log` : journal.

Ports locaux : récepteur des hooks `127.0.0.1:28660` (module Sessions Claude Code activé) ;
liaison avec le téléphone sur le réseau local, port 28680 (le suivant libre jusqu'à 28689 s'il
est pris ; module Téléphone activé et pare-feu autorisé seulement). Le
client d'Essaim n'est plus dans Horizon : c'est le plugin Essaim qui se connecte à
`ws://127.0.0.1:28670`.
