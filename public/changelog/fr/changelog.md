# Journal des modifications

## [2.4.0] - December 2026

**Résumé :** Transferts que l'on peut mettre en pause et reprendre après une interruption, corbeille et étagère de fichiers dans l'application, archives 7z, RAR et tar qui s'ouvrent comme des dossiers, renommage par lot, historique d'annulation, filtres de recherche, détails des médias, photos RAW, zoom des images dans l'aperçu rapide, un outil qui montre ce qui utilise un fichier, démarrage et indexation de la recherche beaucoup plus rapides, et un remplacement expérimental des boîtes de dialogue Ouvrir et Enregistrer sous Windows.

- [Nouvelles fonctionnalités](#nouvelles-fonctionnalités)
  - [Pause, file d'attente et reprise des transferts](#pause-file-dattente-et-reprise-des-transferts)
  - [Corbeille](#corbeille)
  - [Étagère de fichiers](#étagère-de-fichiers)
  - [Archives](#archives)
  - [Renommage par lot](#renommage-par-lot)
  - [Historique d'annulation et de rétablissement](#historique-dannulation-et-de-rétablissement)
  - [Filtres de recherche](#filtres-de-recherche)
  - [Détails des médias](#détails-des-médias)
  - [Photos RAW et autres miniatures](#photos-raw-et-autres-miniatures)
  - [Zoom des images dans l'aperçu rapide](#zoom-des-images-dans-laperçu-rapide)
  - [Déverrouiller les fichiers utilisés](#déverrouiller-les-fichiers-utilisés)
  - [Éléments épinglés](#éléments-épinglés)
  - [Boîtes de dialogue Ouvrir et Enregistrer](#boîtes-de-dialogue-ouvrir-et-enregistrer)
- [Nouveaux paramètres](#nouveaux-paramètres)
- [Nouveaux raccourcis](#nouveaux-raccourcis)
- [Nouvelles langues](#nouvelles-langues)
- [Performances](#performances)
- [Améliorations UX](#améliorations-ux)
  - [Opérations sur les fichiers](#opérations-sur-les-fichiers)
  - [Recherche globale](#recherche-globale)
  - [Options de dossier et vue partagée](#options-de-dossier-et-vue-partagée)
  - [Lecteurs et emplacements réseau](#lecteurs-et-emplacements-réseau)
  - [Intégration à Windows](#intégration-à-windows)
  - [macOS](#macos)
  - [Extensions](#extensions)
  - [Accessibilité et langues de droite à gauche](#accessibilité-et-langues-de-droite-à-gauche)
- [Améliorations de l'interface](#améliorations-de-linterface)
- [Sécurité](#sécurité)
- [Corrections de bugs](#corrections-de-bugs)

### Nouvelles fonctionnalités

#### Pause, file d'attente et reprise des transferts

Contrôlez les copies et les déplacements en cours depuis le centre d'état.

- **Pause et reprise** : mettez en pause un transfert ou tous, puis reprenez-les quand vous le souhaitez ;
- **File d'attente** : les gros transferts sur le même lecteur s'exécutent l'un après l'autre au lieu de se ralentir mutuellement ; changez leur ordre ou lancez-en un tout de suite ;
- **Limite de vitesse** : limitez la vitesse de l'ensemble des transferts, même pendant leur exécution ;
- **Reprise après une interruption** : si l'application ou l'ordinateur s'arrête au milieu d'un transfert, ou si un lecteur est déconnecté, reprenez là où il s'est arrêté, ou supprimez les fichiers inachevés et gardez ceux qui sont terminés ;
- **Progression par taille** : les transferts affichent la quantité de données copiées, la vitesse et le temps restant ; un gros fichier isolé ne semble donc plus bloqué ;
- **Quitter sans risque** : si vous quittez depuis la zone de notification pendant un transfert, l'application demande s'il faut quitter maintenant ou une fois le transfert terminé ;

![transfers](./public/changelog/assets/2.4.0/transfers.webp)

#### Corbeille

Ouvrez la corbeille depuis la barre latérale ou avec `Alt+6`, comme un onglet normal du navigateur.

- **Restaurer** : remettez les éléments à leur emplacement d'origine, ou copiez-les et déplacez-les ailleurs ;
- **Nettoyer** : supprimez définitivement les éléments sélectionnés, ou supprimez tout avec `Vider la corbeille` ;
- **Détails** : voyez d'où et quand chaque élément a été supprimé ;
- **Toujours à jour** : la liste et l'icône de la barre latérale suivent les changements faits dans d'autres applications ;

Sous macOS, l'affichage de la corbeille nécessite l'accès complet au disque.

![recycle-bin](./public/changelog/assets/2.4.0/recycle-bin.webp)

#### Étagère de fichiers

Rassemblez des fichiers et des dossiers de différents endroits sur l'étagère de la barre latérale, puis copiez-les ou déplacez-les ensemble.

- **Ajouter des éléments** : faites-les glisser sur l'étagère depuis le navigateur ou d'autres applications, appuyez sur `Ctrl+D`, ou utilisez `Ajouter à l'étagère` dans le menu contextuel ;
- **Les utiliser** : faites glisser les éléments un par un ou ensemble, copiez-les ou déplacez-les vers le dossier ouvert, partagez-les ou supprimez-les ;
- **Garder ouverte** : épinglez le panneau de l'étagère pour qu'il reste ouvert pendant la navigation ; appuyez sur `Alt+7` pour l'ouvrir ou le fermer ;

L'étagère conserve ses éléments après un redémarrage.

![shelf](./public/changelog/assets/2.4.0/shelf.webp)

#### Archives

- **Plus de formats** : extrayez les archives 7z, RAR et tar, y compris gz, bz2, xz et zst ; créez des archives 7z et tar.gz en plus de zip. Certaines archives RAR, par exemple chiffrées, nécessitent 7-Zip ou WinRAR sur votre ordinateur ;
- **Ouvrir comme des dossiers** : double-cliquez sur une archive pour voir son contenu, ouvrir des fichiers et copier ou faire glisser des éléments sans tout extraire. Le contenu d'une archive ne peut pas être modifié ;

Pour ouvrir les archives dans leur programme par défaut, désactivez `Paramètres > Général > Vue des fichiers > Ouvrir les archives comme des dossiers`.

![open-archive](./public/changelog/assets/2.4.0/open-archive.webp)

#### Renommage par lot

Sélectionnez plusieurs éléments et appuyez sur `F2` pour les renommer tous à la fois.

- **Règles** : combinez la recherche et le remplacement (avec des expressions régulières), des modèles de nom avec compteur, date ou dossier parent, l'insertion et la suppression de texte, et la casse ;
- **Aperçu en direct** : voyez chaque nouveau nom avant tout changement, avec les conflits et les noms non valides signalés ;
- **Sans risque** : les fichiers existants ne sont jamais écrasés, les éléments peuvent échanger leurs noms, et tout le renommage s'annule en une seule étape ;

![bulk-rename](./public/changelog/assets/2.4.0/bulk-rename.webp)

#### Historique d'annulation et de rétablissement

L'annulation n'est plus limitée au bouton de la notification.

- **Annuler** : appuyez sur `Ctrl+Z` pour revenir sur les 100 dernières opérations sur les fichiers : copie, création, renommage, déplacement et mise à la corbeille ;
- **Rétablir** : appuyez sur `Ctrl+Y` ou `Ctrl+Shift+Z` pour les refaire ;
- **Éléments modifiés conservés** : l'annulation ne touche pas aux éléments qui ont changé entre-temps ;

L'historique est conservé jusqu'à la fermeture de l'application. Les éléments remplacés ne peuvent pas être récupérés.

#### Filtres de recherche

Affinez les résultats de la recherche globale et de la recherche rapide en ajoutant des filtres à la requête.

- **Par type** : `kind:image`, `kind:video`, `kind:audio`, `kind:document`, `kind:archive`, `kind:code`, `kind:app`, `kind:font`, `kind:folder` ;
- **Par extension** : `ext:pdf` ;
- **Exclure** : ajoutez un signe moins pour écarter des éléments, par exemple `-ext:tmp` ;
- **Texte exact** : mettez le texte entre guillemets pour le rechercher exactement tel quel ;

Des suggestions apparaissent pendant la saisie. Dans la recherche globale, utilisez un filtre sans nom pour voir les éléments correspondants les plus récents.

![search-filters](./public/changelog/assets/2.4.0/search-filters.webp)

#### Détails des médias

Consultez les détails des images, des vidéos et des fichiers audio sans les ouvrir.

- **Panneau d'informations** : dimensions, durée, date de prise de vue, appareil photo, objectif, exposition, artiste, album, codecs, débit, etc. ;
- **Colonnes de la liste** : ajoutez les colonnes `Dimensions`, `Durée`, `Date de prise de vue`, `Appareil photo`, `Artiste`, `Album` et `Débit`, et triez selon elles ;
- **Durée totale** : sélectionnez plusieurs chansons ou vidéos pour voir leur durée cumulée ;

![media-columns-menu](./public/changelog/assets/2.4.0/media-columns-menu.webp)

![media-columns-music](./public/changelog/assets/2.4.0/media-columns-music.webp)

#### Photos RAW et autres miniatures

- **Photos RAW** : DNG, CR2, CR3, NEF, ARW, ORF, RAF, RW2 et d'autres formats RAW ont maintenant des miniatures et s'ouvrent dans l'aperçu rapide, grâce à l'aperçu que l'appareil enregistre dans le fichier ;
- **Miniatures Windows** : les fichiers que l'application ne peut pas afficher elle-même, comme HEIC, PSD, les documents et les vidéos HEVC ou FLV, montrent les mêmes miniatures que l'Explorateur de fichiers. Certains formats nécessitent un codec ou une autre application ;
- **Sans recadrage** : affichez si vous le souhaitez l'image ou la vidéo entière dans les miniatures en grille et le panneau d'informations, au lieu de la recadrer ;

#### Zoom des images dans l'aperçu rapide

- **Zoom** : utilisez la molette de la souris ou `+` et `-` ; double-cliquez pour passer de la taille ajustée à 100%, ou appuyez sur `0` et `1` ;
- **Déplacement** : faites glisser une image agrandie pour la déplacer ;
- **Barre d'informations** : une nouvelle barre affiche le nom du fichier, les dimensions, la taille et la position, avec des boutons de zoom et de plein écran ;
- **Bande de fichiers** : la bande de miniatures est plus petite et peut être masquée avec `T` ;
- **TIFF** : les images TIFF s'ouvrent maintenant sous Windows et Linux ;

![quick-view-zoom](./public/changelog/assets/2.4.0/quick-view-zoom.webp)

#### Déverrouiller les fichiers utilisés

Découvrez ce qui empêche de renommer, déplacer ou supprimer un fichier ou un dossier.

- **Voir les processus** : choisissez `Déverrouiller` dans le menu contextuel pour afficher les processus qui utilisent l'élément ;
- **Libérer l'élément** : arrêtez un processus ou, sous Windows, fermez seulement ses handles ;
- **Depuis une erreur** : quand une opération échoue parce qu'un élément est utilisé, un bouton de la notification ouvre la même fenêtre ;

![unlock](./public/changelog/assets/2.4.0/unlock.webp)

#### Éléments épinglés

Gardez les fichiers et dossiers importants en haut de leur dossier parent avec `Épingler en haut` dans le menu contextuel. Les favoris peuvent être épinglés automatiquement dans les paramètres.

#### Boîtes de dialogue Ouvrir et Enregistrer

Expérimental. Sous Windows, utilisez Sigma File Manager quand d'autres applications vous demandent d'ouvrir un fichier, d'enregistrer un fichier ou de choisir un dossier.

- **Onglets et emplacements** : la boîte de dialogue présente les dossiers ouverts dans l'application sous forme d'onglets, les dossiers récents de l'application appelante, l'accès rapide et les lecteurs ;
- **Aperçus** : les demandes d'images s'ouvrent en grille, et les fichiers sélectionnés affichent un aperçu ;
- **Conflits de noms** : si le nom du fichier est déjà pris, la boîte de dialogue le signale aussitôt et en propose un libre ;
- **Boîte de dialogue Windows** : vous pouvez revenir à tout moment à la boîte de dialogue Windows habituelle ;

Activez cette fonction dans `Paramètres > Expérimental > Utiliser Sigma File Manager pour les boîtes de dialogue Ouvrir et Enregistrer`. Elle n'est pas disponible dans les versions Microsoft Store, portable et ARM. Les applications exécutées en tant qu'administrateur et les applications 32 bits gardent la boîte de dialogue Windows.

![save-dialog](./public/changelog/assets/2.4.0/save-dialog.webp)

### Nouveaux paramètres

- **Lorsque la fenêtre est fermée** : gardez l'application dans la zone de notification ou quittez-la ;
  `Paramètres > Général > Lorsque la fenêtre est fermée`
- **Lorsque la fenêtre est ouverte** : restaurez les onglets précédents ou commencez avec un onglet par défaut ;
  `Paramètres > Onglets > Lorsque la fenêtre est ouverte`
- **Copie et déplacement** : choisissez si les transferts sur le même lecteur passent à tour de rôle et définissez une limite de vitesse ;
  `Paramètres > Général > Copie et déplacement`
- **Animations** : choisissez des animations courtes ou longues. Les animations sont maintenant désactivées par défaut ;
  `Paramètres > Apparence > Animations`
- **Épingler les favoris en haut** : affichez les favoris dans une section à part en haut de leur dossier parent ;
  `Paramètres > Général > Vue des fichiers > Épingler les favoris en haut`
- **Ouvrir les archives comme des dossiers** : explorez les archives dans le navigateur ou ouvrez-les dans leur programme par défaut ;
  `Paramètres > Général > Vue des fichiers > Ouvrir les archives comme des dossiers`
- **Ajustement des miniatures en grille** : recadrez les miniatures pour remplir la carte ou affichez l'image entière ;
  `Paramètres > Général > Vue des fichiers > Ajustement des miniatures en grille`
- **Ajustement des images et vidéos** : le même choix pour l'aperçu du panneau d'informations ;
  `Paramètres > Apparence > Panneau d'informations > Ajustement des images et vidéos`
- **Surveiller les dossiers utilisateur** : mettez à jour l'index de recherche quand d'autres applications modifient des fichiers dans vos dossiers utilisateur ;
  `Paramètres > Recherche > Recherche globale > Surveiller les dossiers utilisateur`
- **Télécharger les mises à jour automatiquement** : les mises à jour sont maintenant téléchargées en arrière-plan par défaut, et l'application vous prévient quand le programme d'installation est prêt ;
  `Paramètres > À propos > Mises à jour de l'application > Télécharger les mises à jour automatiquement`
- **Extensions shell ignorées** : sous Windows, voyez quelles extensions de menu contextuel d'autres applications ont été ignorées parce qu'elles ne répondaient plus, et réutilisez-les ;
  `Paramètres > Général > Extensions shell ignorées`

### Nouveaux raccourcis

- **Annuler la dernière opération sur les fichiers** (`Ctrl+Z`) ;
- **Rétablir la dernière opération annulée sur les fichiers** (`Ctrl+Y` / `Ctrl+Shift+Z`) ;
- **Ouvrir la corbeille** (`Alt+6`) ;
- **Ouvrir / fermer l'étagère** (`Alt+7`) ;
- **Ajouter les éléments sélectionnés à l'étagère** (`Ctrl+D`) : appuyez de nouveau pour les retirer de l'étagère ;

### Nouvelles langues

- **Hongrois** (`Magyar`) : d'après la traduction de @berrybeten-hash (`Paramètres > Général > Langue`) ;

### Performances

- **Démarrage** : la fenêtre apparaît plus tôt, et les tâches d'arrière-plan attendent que l'application soit prête ;
- **Indexation de la recherche** : l'index est mis à jour au lieu d'être reconstruit, et les analyses complètes sont plusieurs fois plus rapides et moins prioritaires ;
- **Copie et déplacement** : les petits fichiers sont copiés à plusieurs en même temps ;
- **Corbeille et suppression** : les grandes sélections sont traitées beaucoup plus vite ;
- **Navigation dans les dossiers** : la sélection, le filtrage et le groupement sont plus rapides dans les grands dossiers. Merci à @Quantum-Quasar pour les idées et les mesures ;
- **Miniatures des photos** : les miniatures des photos d'appareil apparaissent beaucoup plus vite ;
- **Taille des dossiers** : les tailles calculées sont conservées après un redémarrage ;

### Améliorations UX

#### Opérations sur les fichiers

- **Éléments en échec** : quand certains éléments échouent, les autres sont quand même traités, et tous les échecs sont listés avec leur raison ;
- **Réessayer en tant qu'administrateur** : quand Windows refuse l'accès pendant une copie ou un déplacement, réessayez en tant qu'administrateur pour les seuls éléments refusés ;
- **Espace libre** : l'application vérifie l'espace libre avant de copier ;
- **Veille** : l'ordinateur reste éveillé pendant les longs transferts ;
- **Suppression définitive** : affiche la progression par fichier et peut être annulée au milieu d'un grand dossier ;
- **Limites de la corbeille** : sous Windows, les éléments qui ne peuvent pas aller dans la Corbeille sont repérés avant la suppression, et l'application explique pourquoi ;
- **Confirmation** : la suppression d'éléments épinglés ou favoris demande maintenant une confirmation ;
- **Ouverture de plusieurs fichiers** : les fichiers sélectionnés sont ouverts ensemble, les lecteurs multimédias les reçoivent donc tous ;

#### Recherche globale

- **Meilleurs résultats** : les fichiers sont trouvés par n'importe quelle partie du nom, y compris les noms chinois et japonais, et les noms les plus proches sont affichés en premier ;
- **Résultats à jour** : les opérations sur les fichiers dans l'application mettent l'index à jour immédiatement ;
- **Clavier** : utilisez les flèches pour choisir un résultat et `Enter` pour l'ouvrir ;
- **Lecteurs réseau et WSL** : ils ne sont analysés que si vous les sélectionnez ;

#### Options de dossier et vue partagée

- **Options de dossier** : le menu a un nouveau design et s'utilise entièrement au clavier ;
- **Volets liés** : liez ou déliez les volets avec le bouton du séparateur, séparément pour chaque onglet ;
- **Palette de commandes** : nouvelles commandes pour la disposition, les éléments masqués, la vue partagée, les volets liés et les panneaux ;

#### Lecteurs et emplacements réseau

- **Emplacements réseau** : la connexion aux partages réseau est maintenant fiable et n'est plus en alpha. SMB est pris en charge sur tous les systèmes, SSHFS et NFS sous Linux et macOS ;
- **Nom du serveur** : sous Windows, saisissez un nom comme `\\server` dans la barre d'adresse pour voir ses dossiers partagés ;
- **Lecteurs reconnectés** : un onglet qui n'a pas pu ouvrir un dossier d'un lecteur déconnecté le charge dès le retour du lecteur ;
- **Éjection** : un dossier ouvert n'empêche plus d'éjecter un lecteur sous Windows ;

#### Intégration à Windows

- **OneDrive** : parcourir un dossier ne télécharge plus ses fichiers, et les fichiers en ligne uniquement portent une icône de nuage ;
- **Application Photos** : quand vous ouvrez une image depuis l'application, Photos et les visionneuses similaires peuvent passer à la suivante du dossier ;
- **Outlook** : les pièces jointes peuvent être glissées ou collées depuis Outlook classique ;
- **Menu contextuel** : une extension d'une autre application qui ne répond plus ne bloque plus le menu ;

#### macOS

- **Corbeille** : les fichiers mis à la corbeille peuvent maintenant être restaurés par l'annulation ;
- **Ouvrir avec** : liste les applications installées qui peuvent ouvrir le fichier ;
- **Volumes** : les volumes non montés peuvent être montés depuis l'application ;
- **Raccourcis** : les libellés affichent les symboles Command, Option et Shift ;
- **Mises à jour** : l'application trouve et télécharge le dmg adapté ;

#### Extensions

- **File d'installation** : installez plusieurs extensions à la fois ; celles qui attendent peuvent être annulées ;
- **Taille des téléchargements** : la fenêtre de configuration indique la taille de chaque outil dont une extension a besoin ;
- **Désinstallation** : demande une confirmation ;

#### Accessibilité et langues de droite à gauche

- **Lecteurs d'écran** : la liste et la grille de fichiers annoncent les noms, la position, la sélection, le tri et l'état des éléments ;
- **Focus clavier** : `Tab` s'arrête sur un seul élément de la liste de fichiers au lieu de tous ;
- **Disposition de droite à gauche** : les menus, curseurs, panneaux et zones de défilement sont maintenant bien disposés en persan, en hébreu et en ourdou ;

### Améliorations de l'interface

- **Notifications** : un nouveau design avec des icônes, des boutons de fermeture et des chemins plus courts ;
- **Page À propos** : la version, les mises à jour, le journal des modifications et les liens du projet sont dans le nouvel onglet `À propos` des paramètres ; cliquez sur la version pour la copier dans un rapport de bug ;
- **Arrière-plans** : les arrière-plans s'enchaînent en fondu, et ceux qui ne peuvent pas être téléchargés ne sont pas proposés ;
- **Dossiers utilisateur** : le panneau de navigation affiche vos dossiers utilisateur en haut de l'arborescence ;

### Sécurité

- **Corrections de sécurité** : corrections pour les extensions et les archives (merci à @EnisAksu et @adityasunny06help-coder d'avoir signalé les problèmes). La mise à jour est recommandée à tous ;

### Corrections de bugs

- **Remplacer** : correction de la perte du fichier d'origine quand son remplacement échouait ;
- **Déplacement entre lecteurs** : correction de la suppression des fichiers ajoutés à un dossier pendant son déplacement ;
- **Fichiers modifiés** : correction du remplacement de fichiers modifiés après le choix de `Remplacer` ;
- **Noms identiques** : correction d'un cas rare où deux copies ou deux archives recevant le même nom au même moment pouvaient s'écraser l'une l'autre ;
- **Favoris et tags** : correction de leur effacement au démarrage avec un lecteur déconnecté, et de leur perte quand un déplacement ne se terminait qu'en partie ;
- **Menu contextuel (Windows)** : correction de l'exécution d'une mauvaise commande avec plusieurs fichiers sélectionnés, par exemple la création d'une archive au lieu d'une analyse antivirus ;
- **Raccourci de suppression** : correction de raccourcis comme `Delete` qui agissaient sur les fichiers sélectionnés alors qu'un menu ou une fenêtre contextuelle était ouvert ;
- **Bouton Précédent** : correction de l'impossibilité de revenir au dossier où un onglet avait été ouvert ;
- **Barre d'adresse** : correction des chemins collés ajoutés à l'ancien chemin, et de `Enter` ignoré juste après le collage ;
- **Dossiers refusés** : correction du chemin, du titre de l'onglet et du panneau d'informations qui montraient le dossier précédent quand un dossier ne pouvait pas être ouvert ;
- **Renommage** : les noms réservés par Windows, comme `CON`, sont maintenant refusés, et le renommage fonctionne sur davantage de lecteurs réseau ;
- **Vue partagée** : correction du séparateur qui bougeait dans le mauvais sens après un changement d'onglet, et de problèmes de sélection dans les volets ;
- **Notifications** : correction des boutons impossibles à cliquer quand une boîte de dialogue, un tiroir ou un menu était ouvert ;
- **Thème d'icônes** : correction des icônes de fichiers colorées qui devenaient simples après le premier redémarrage d'une nouvelle installation ;
- **Infobulles** : correction d'une infobulle de la barre latérale qui restait sur la liste de fichiers et bloquait les clics ;
- **Extensions** : correction d'une installation en cours supprimée à l'ouverture de l'aperçu rapide ou de l'impression ;
- **Mises à jour** : correction de vérifications de mises à jour manquées ;
- **Alertes des logiciels de sécurité (Windows)** : l'indexation de la recherche et la taille des dossiers n'ouvrent plus les dossiers où Windows conserve les mots de passe enregistrés ;
- **Tags par défaut** : correction de leurs noms qui restaient en anglais dans les autres langues ;
- **Traductions** : correction de traductions incorrectes ou manquantes ;

---

## [2.3.0] - November 2026

**Résumé :** Panneau de navigation avec arborescence, options d'affichage et groupement propres à chaque dossier, annulation des opérations sur les fichiers, versions portable et signée pour Windows, version expérimentale avec Chromium pour Linux, nouveau design des onglets, des cartes de dossiers et du tableau de bord, calcul plus rapide de la taille des dossiers, opérations sur les fichiers plus sûres et sécurité renforcée des extensions.

- [Nouvelles fonctionnalités](#nouvelles-fonctionnalités)
  - [Panneau de navigation](#panneau-de-navigation)
  - [Options de dossier et groupement](#options-de-dossier-et-groupement)
  - [Annulation des opérations sur les fichiers](#annulation-des-opérations-sur-les-fichiers)
  - [Sélection de plusieurs plages et au clavier](#sélection-de-plusieurs-plages-et-au-clavier)
  - [Dupliquer un onglet](#dupliquer-un-onglet)
  - [Séparer les onglets de la vue fractionnée](#séparer-les-onglets-de-la-vue-fractionnée)
  - [Versions portable et signée pour Windows](#versions-portable-et-signée-pour-windows)
  - [Version avec Chromium pour Linux](#version-avec-chromium-pour-linux)
- [Extensions](#extensions)
  - [Sécurité des extensions](#sécurité-des-extensions)
- [Nouveaux paramètres](#nouveaux-paramètres)
- [Nouveaux raccourcis](#nouveaux-raccourcis)
- [Nouvelles langues](#nouvelles-langues)
- [Améliorations UX](#améliorations-ux)
  - [Tableau de bord](#tableau-de-bord)
  - [Presse-papiers](#presse-papiers)
  - [Taille des dossiers](#taille-des-dossiers)
  - [Accès rapide et tags](#accès-rapide-et-tags)
  - [Archives](#archives)
  - [Chemins, terminal et paramètres](#chemins-terminal-et-paramètres)
- [Améliorations de l'interface](#améliorations-de-linterface)
- [Corrections de bugs](#corrections-de-bugs)

### Nouvelles fonctionnalités

#### Panneau de navigation

Un panneau redimensionnable à gauche du navigateur. Il s'ouvre avec le bouton `Panneau de navigation` de la barre d'outils de la fenêtre.

- **Arbre** : parcourez l'arborescence de tous les lecteurs et emplacements, synchronisée avec le panneau actif ; les dossiers parents dépliés restent épinglés en haut pendant le défilement ;
- **Accès rapide** : consultez et gérez vos éléments favoris et tagués à côté de la liste de fichiers ;
- **Opérations sur les fichiers** : les dossiers de l'arbre prennent en charge les menus contextuels et le glisser-déposer ;
- **Clavier** : `Ctrl+Left` / `Ctrl+Right` déplacent le focus entre le panneau de navigation et les panneaux de fichiers ; dans l'arbre, les touches fléchées parcourent les dossiers dépliés, `Space` déplie ou replie un dossier et `Enter` l'ouvre également dans le panneau actif ;

![navigation-panel](./public/changelog/assets/2.3.0/navigation-panel.webp)

#### Options de dossier et groupement

Chaque dossier mémorise désormais sa disposition, son tri, son groupement et l'affichage des éléments masqués. Modifiez-les dans le nouveau menu `Options de ce dossier`, à côté de la recherche rapide. En vue fractionnée, chaque panneau a son propre menu.

- **Grouper** : groupez les éléments par `Type` ou `Modifié`, ou choisissez `Aucun` ; les en-têtes de groupe s'affichent en liste comme en grille ;
- **Tri commun** : avec `Aucun`, les dossiers ne restent plus au-dessus des fichiers, et le tri par date ou par taille s'applique à tous les éléments ;
- **Valeurs par défaut** : utilisez `Définir les options actuelles par défaut` pour faire des options d'un dossier les options par défaut, ou `Rétablir les paramètres par défaut` pour supprimer les options propres au dossier ;

![folder-options](./public/changelog/assets/2.3.0/folder-options.webp)

![group-by](./public/changelog/assets/2.3.0/group-by.webp)

#### Annulation des opérations sur les fichiers

Après un renommage, un déplacement ou une mise à la corbeille, la notification affiche le bouton `Annuler l'opération`. L'annulation de la mise à la corbeille n'est pas disponible sous macOS. La notification indique aussi les chemins des éléments concernés, avec l'ancien et le nouveau chemin des éléments renommés ou déplacés.

#### Sélection de plusieurs plages et au clavier

Sélectionnez plusieurs groupes de fichiers sans perdre la sélection actuelle.

- **Plusieurs plages** : maintenez `Ctrl+Shift` et cliquez pour ajouter une autre plage à la sélection ;
- **Sélection au clavier** : maintenez `Shift` et appuyez sur les touches fléchées pour étendre ou réduire la sélection ;

#### Dupliquer un onglet

Dupliquez un onglet depuis son menu contextuel, ou appuyez sur `Ctrl+Alt+T` pour dupliquer l'onglet actuel.

#### Séparer les onglets de la vue fractionnée

Faites un clic droit sur un onglet de la vue fractionnée et choisissez `Séparer les onglets` pour ouvrir chaque panneau dans son propre onglet.

![duplicate-and-separate-tabs](./public/changelog/assets/2.3.0/duplicate-and-separate-tabs.webp)

#### Versions portable et signée pour Windows

- **Version portable (expérimentale)** : lancez l'application sans l'installer ; les données sont conservées dans le dossier `sigma-file-manager-data` à côté de l'application. Nécessite WebView2, inclus dans Windows 11 ;
- **Mises à jour de la version portable** : la nouvelle version est téléchargée dans le dossier de l'application et vous remplacez l'ancienne vous-même ; le dossier de données est conservé ;
- **Versions signées** : le programme d'installation pour Windows et l'application portable sont désormais signés numériquement, avec une signature gratuite fournie par SignPath.io et un certificat de SignPath Foundation ;

#### Version avec Chromium pour Linux

Un AppImage expérimental qui intègre Chromium au lieu d'utiliser WebKitGTK, pour les systèmes où la version normale est lente. Les versions Linux normales restent disponibles.

- **Prérequis** : nécessite X11 ou XWayland ; le téléchargement est plus volumineux, environ 175 Mo ;
- **Mises à jour séparées** : chaque AppImage se met à jour vers sa propre version ;
- **Données portables** : créez un dossier `sigma-file-manager-data` à côté de l'un des AppImage pour y conserver ses données ;

### Extensions

#### Sécurité des extensions

Les extensions sont mieux isolées de l'application et du réseau.

- **Accès au réseau** : le code des extensions ne peut plus se connecter directement au réseau ; les requêtes passent par l'API HTTP et sa liste d'hôtes autorisés. Les vues intégrées peuvent toujours charger des images, des polices et des styles distants ;
- **Pages de la barre latérale** : les pages HTML des extensions s'exécutent désormais dans un bac à sable, sans accès à l'application ni au réseau ;
- **Autorisations** : les autorisations des commandes shell sont désormais vérifiées dans le backend de l'application d'après le manifeste de l'extension installée ;
- **Téléchargements** : les téléchargements d'extensions ne peuvent plus atteindre des adresses de réseaux privés par des redirections ou des changements de DNS ;

### Nouveaux paramètres

- **Page de démarrage** : choisissez la page affichée au lancement de l'application, ou rouvrez la dernière ;
  `Paramètres > Général > Page de démarrage`
- **Terminal par défaut** : choisissez le terminal pour `Ouvrir dans le terminal` et `Alt+T`, ou saisissez votre propre commande ;
  `Paramètres > Général > Terminal par défaut`
- **Dossier par défaut** : choisissez le dossier des nouveaux onglets : dossier utilisateur, emplacements ou dossier personnalisé ;
  `Paramètres > Onglets > Dossier par défaut`
- **Grouper** : choisissez le groupement par défaut de tous les dossiers ;
  `Paramètres > Apparence de l'interface > Grouper`
- **Aperçu automatique** : choisissez les types de fichiers dont l'aperçu se charge dans le panneau d'informations dès leur sélection ; les autres affichent le bouton `Charger l'aperçu` ;
  `Paramètres > Apparence de l'interface > Panneau d'informations > Aperçu automatique`
- **Limite pour les fichiers volumineux** : ne pas charger automatiquement l'aperçu des PDF et des images en taille réelle au-delà de cette taille ;
  `Paramètres > Apparence de l'interface > Panneau d'informations > Limite pour les fichiers volumineux`
- **Fusionner avec** : fusionnez l'effet d'arrière-plan avec l'interface ou avec une couleur de remplissage de votre choix ; le mode `Densité linéaire - (Ajout)` a été ajouté ;
  `Paramètres > Apparence de l'interface > Effets visuels > Fusionner avec`

![startup-page-setting](./public/changelog/assets/2.3.0/startup-page-setting.webp)

![default-directory-setting](./public/changelog/assets/2.3.0/default-directory-setting.webp)

### Nouveaux raccourcis

- **Panneau de navigation** (`Alt+Q`) : afficher ou masquer le panneau de navigation ;
- **Panneau d'informations** (`Alt+E`) : afficher ou masquer le panneau d'informations ;
- **Passer d'un panneau à l'autre** (`Ctrl+Left` / `Ctrl+Right`) : sélectionne l'élément de la même ligne dans l'autre panneau et déplace désormais aussi le focus vers le panneau de navigation ;
- **Passer à l'onglet suivant / précédent** (`Ctrl+Tab` / `Ctrl+Shift+Tab`) : passer d'un onglet ouvert à l'autre ;
- **Dupliquer l'onglet actuel** (`Ctrl+Alt+T`) : ouvrir une copie de l'onglet actuel ;
- **Ouvrir un nouvel onglet** (`Ctrl+T`) : ouvre désormais le dossier par défaut, comme le bouton plus de la barre d'onglets, au lieu du dossier actuel ;

### Nouvelles langues

- **Arménien** (`Հայերեն`) : traduction complète (`Paramètres > Général > Langue`) ;

### Améliorations UX

#### Tableau de bord

La page du tableau de bord a un nouveau design, avec un aperçu des éléments favoris, tagués, fréquents et consultés récemment.

- **Barre latérale des tags** : recherchez, créez, renommez, recolorez, supprimez et réorganisez les tags ;
- **Éléments tagués** : filtrez par type, triez et passez de la liste à la grille ;
- **Cartes d'éléments** : elles affichent un aperçu, la taille et le chemin, et un bouton ouvre le dossier parent ;
- **Confirmation** : vider une liste ou supprimer un tag demande désormais une confirmation ;

![dashboard-tagged](./public/changelog/assets/2.3.0/dashboard-tagged.webp)

![dashboard-tagged-grid](./public/changelog/assets/2.3.0/dashboard-tagged-grid.webp)

#### Presse-papiers

- **Éléments d'autres applications** : les fichiers et images copiés dans d'autres applications ont maintenant leur propre widget compact, qui indique l'application source ;
- **Options de transfert** : collez les éléments un par un, collez-les tous ou faites-les glisser n'importe où dans le navigateur ;
- **Liste du presse-papiers** : la liste des éléments préparés a un nouveau design avec aperçus, chemins complets et tailles de fichiers ;

![external-clipboard](./public/changelog/assets/2.3.0/external-clipboard.webp)

#### Taille des dossiers

La taille des dossiers est calculée plus rapidement et ne ralentit plus la navigation.

- **Dossiers visibles d'abord** : les dossiers affichés à l'écran sont calculés en premier ;
- **Calcul parallèle** : les grands dossiers sont analysés par plusieurs threads à basse priorité, et la taille des sous-dossiers est enregistrée au passage ;
- **Tailles partielles** : quand une analyse rapide manque de temps, la taille comptée s'affiche comme un minimum, par exemple `14.2 GB+` ;
- **Progression en direct** : `Obtenir la taille` affiche la taille au fur et à mesure et peut être annulé à tout moment ;
- **Dossiers illisibles** : les dossiers qui ne peuvent pas être lus sont signalés au lieu d'afficher `0 B` ;

![folder-size](./public/changelog/assets/2.3.0/folder-size.webp)

#### Accès rapide et tags

- **Réorganisation** : faites glisser les sections et les éléments du panneau d'accès rapide pour les réorganiser ;
- **Ordre des tags** : faites glisser les tags dans l'éditeur pour changer leur ordre d'affichage ;
- **Colonne des tags** : affiche autant de tags que la place le permet au lieu du premier seulement ;

![quick-access-and-tags](./public/changelog/assets/2.3.0/quick-access-and-tags.webp)

#### Archives

- **Conflits** : l'extraction demande quoi faire des fichiers qui existent déjà ;
- **Dossier racine** : `Extraire ici` conserve désormais le dossier racine de l'archive ;
- **Nettoyage** : les fichiers laissés par une extraction échouée sont supprimés ;

#### Chemins, terminal et paramètres

- **Chemin du dossier utilisateur** : `~` est remplacé par le dossier utilisateur dans la barre d'adresse, les chemins collés et le paramètre du dossier par défaut ;
- **Ouvrir dans le terminal** : le terminal par défaut apparaît en premier dans le menu `Ouvrir dans le terminal`, et des infobulles expliquent comment ouvrir n'importe quel terminal en tant qu'administrateur (maintenez `Shift`) ;
- **Recherche dans les paramètres** : les raccourcis correspondants apparaissent maintenant dans les résultats ;
- **Panneau d'informations** : le navigateur mémorise si le panneau d'informations est affiché ;
- **Lecteurs réseau** : sous Windows, la mise à la corbeille depuis un emplacement sans Corbeille demande une confirmation avant la suppression définitive ;
- **Récupération des données** : les paramètres et espaces de travail endommagés sont restaurés au lancement à partir d'une sauvegarde, avec une notification ;

![settings-search](./public/changelog/assets/2.3.0/settings-search.webp)

### Améliorations de l'interface

- **Barre d'onglets** : les onglets sont réunis dans une barre bordée et affichent une icône de dossier, de lecteur ou de recherche ; ceux de la vue fractionnée affichent les deux dossiers avec un séparateur ;
- **Cartes de dossiers** : dans la grille, elles ont la forme d'un dossier et une jauge à points qui indique la taille sur une échelle de KB à TB ; compatible avec les icônes intégrées, du système et des extensions ;
- **Grille** : disposition plus nette avec un espacement régulier ;

![tab-bar-redesign](./public/changelog/assets/2.3.0/tab-bar-redesign.webp)

![folder-cards](./public/changelog/assets/2.3.0/folder-cards.webp)

### Corrections de bugs

- **Extraction d'archives** : correction des fichiers placés hors de leurs dossiers quand une archive contient plusieurs éléments au premier niveau ;
- **Compression d'archives** : correction de l'échec de la compression des dossiers contenant des liens rompus ou des liens vers des dossiers ;
- **Remplacer** : correction de `Remplacer`, qui supprimait un dossier contenant l'élément copié ou déplacé ;
- **Liens** : correction de la copie et de la fusion, qui suivaient les liens au lieu de les conserver, et des liens rompus impossibles à copier, déplacer, renommer ou supprimer ;
- **Annulation** : correction de l'annulation, qui n'arrêtait pas une copie au milieu d'un gros fichier ou d'une fusion ;
- **Couper-coller** : correction des éléments coupés qui étaient copiés au lieu d'être déplacés sous Linux et macOS ;
- **Noms de fichiers** : correction des barres obliques inverses interprétées comme des séparateurs de chemin sous Linux et macOS ;
- **Renommage** : correction de l'impossibilité de ne changer que la casse d'un nom, et des noms contenant des séparateurs de chemin qui étaient acceptés ;
- **Éléments déplacés** : correction des favoris, tags, historique et onglets qui conservaient les anciens chemins ;
- **Partages SMB** : correction de l'échec de la mise à la corbeille dans les dossiers réseau ;
- **Recherche rapide** : correction des points, tirets, espaces et autres signes de ponctuation retirés de la requête ;
- **Actualisation des dossiers** : correction des panneaux affichant le même dossier qui ne s'actualisaient plus quand l'un d'eux changeait de dossier, et du clignotement du nombre d'éléments et de l'état des liens ;
- **Lecteurs déconnectés** : correction de l'ancienne liste de fichiers qui restait affichée après le démontage ou l'éjection d'un lecteur ;
- **Panneau actif** : correction du clic sur la zone vide qui n'activait pas le panneau ;
- **Icônes personnalisées** : correction du clignotement des icônes au premier chargement ;
- **Lecteurs de la barre latérale** : correction des lecteurs qui ne s'ouvraient pas dans un nouvel onglet avec un clic du milieu ;
- **Curseur de saisie** : correction du curseur qui restait bloqué après le glissement rapide d'un onglet ou d'une colonne ;
- **État de la fenêtre** : correction de la taille incorrecte après le plein écran, l'agrandissement et l'ancrage, et du double-clic en haut de la fenêtre qui ne l'agrandissait pas ;
- **Partage LAN** : correction des gros envois conservés en mémoire ;
- **Thèmes (Linux)** : correction d'un plantage au changement de thème quand la composition est désactivée ;
- **Flatpak (Linux)** : correction d'un plantage au lancement et mise à jour de l'environnement GNOME obsolète ;
- **Dates** : correction des dates vides quand la locale du système est `C` ;
- **Traductions** : correction de libellés courts incorrects dans de nombreuses langues ;

---

## [2.2.0] - July 2026

**Résumé :** Intégration du presse-papiers système aux autres applications, sélection par cadre, vue fractionnée liée, gestion des liens, archives ZIP protégées par mot de passe, propriétés natives sous Windows, enrichissement de l'API des extensions, prise en charge de l'hébreu et améliorations du navigateur.

- [Nouvelles fonctionnalités](#nouvelles-fonctionnalités)
  - [Intégration du presse-papiers système](#intégration-du-presse-papiers-système)
  - [Sélection par cadre](#sélection-par-cadre)
  - [Vue fractionnée liée](#vue-fractionnée-liée)
  - [Gestion des liens](#gestion-des-liens)
  - [Fenêtre Propriétés native](#fenêtre-propriétés-native)
  - [Redimensionnement et réorganisation des colonnes de la vue liste](#redimensionnement-et-réorganisation-des-colonnes-de-la-vue-liste)
  - [Adresse racine « Emplacements »](#adresse-racine-emplacements)
- [Extensions](#extensions)
  - [API et vues des extensions](#api-et-vues-des-extensions)
- [Nouveaux paramètres](#nouveaux-paramètres)
- [Nouveaux raccourcis](#nouveaux-raccourcis)
- [Nouvelles langues](#nouvelles-langues)
- [Améliorations UX](#améliorations-ux)
  - [Extraction d'archives](#extraction-darchives)
  - [Tri de la grille](#tri-de-la-grille)
  - [Extensions shell](#extensions-shell)
  - [Mémoire de session](#mémoire-de-session)
  - [Performances du navigateur](#performances-du-navigateur)
  - [Page d'accueil et menus contextuels](#page-daccueil-et-menus-contextuels)
- [Améliorations de l'interface](#améliorations-de-linterface)
- [Corrections de bugs](#corrections-de-bugs)

### Nouvelles fonctionnalités

#### Intégration du presse-papiers système

Vous pouvez désormais copier et coller des fichiers, des dossiers et des images entre Sigma File Manager et d'autres applications à l'aide du presse-papiers système.

- **Transfert de fichiers entre applications** : copiez ou coupez des éléments dans SFM et collez-les dans des applications comme l'Explorateur de fichiers, ou collez des chemins et fichiers copiés depuis d'autres applications dans le navigateur avec `Ctrl+V` ;
- **Collage d'images** : collez des images copiées depuis des navigateurs et d'autres applications directement dans un dossier ;
- **Dialogues de conflit** : lorsque les éléments collés existent déjà, choisissez `Renommer` ou `Fusionner`, et résolvez les conflits individuels avec Remplacer, Ignorer, Conserver les deux ou Appliquer à tous ;
- **Barre d'outils du presse-papiers** : aperçu facultatif, dans la barre d'outils, des images et chemins de fichiers copiés dans d'autres applications ;

Vous pouvez afficher ou masquer la barre d'outils dans `Paramètres > Apparence de l'interface > Presse-papiers`. Le collage avec `Ctrl+V` reste possible lorsqu'elle est masquée.

![system-clipboard](./public/changelog/assets/2.2.0/system-clipboard.webp)

#### Sélection par cadre

Faites glisser le pointeur sur un espace vide du navigateur pour sélectionner plusieurs éléments à l'aide d'un cadre de sélection.

- **Touches de modification** : maintenez `Ctrl` ou `Shift` pour ajouter des éléments à la sélection actuelle ; maintenez `Alt` pour l'inverser ;
- **Sélection facilitée** : augmentez éventuellement l'espacement des listes et des grilles afin de disposer de plus de place pour commencer le glissement ;

Activez cette fonction dans `Paramètres > Général > Vue des fichiers > Activer la sélection par cadre`.

![box-selection](./public/changelog/assets/2.2.0/box-selection.webp)

#### Vue fractionnée liée

Le nouveau mode de vue fractionnée `Liée` simplifie les flux de travail en colonnes : un clic sur un dossier dans le premier volet affiche son contenu dans le second.

Le mode indépendant `Fractionnée` existant reste inchangé. Sélectionnez le mode dans le menu d'options du navigateur, sous `Mode de vue fractionnée`, ou affichez et masquez la vue fractionnée avec `Ctrl+S`.

L'icône du panneau d'informations a également été mise à jour pour la distinguer plus facilement de l'icône de la vue fractionnée.

![linked-split-view](./public/changelog/assets/2.2.0/linked-split-view.webp)

#### Gestion des liens

Créez et inspectez des liens du système de fichiers depuis le navigateur.

- **Créer un lien** : créez des liens symboliques, des raccourcis, des liens physiques et des jonctions depuis le menu contextuel (`Créer un lien`) ;
- **Colonnes de lien** : colonnes de liste optionnelles pour Type, Liens, Cible du lien et État du lien (`Valide`, `Rompu`, `Inconnu`, `Non pris en charge`) ;
- **Comportement à l'ouverture** : les raccourcis de répertoire et les dossiers de liens symboliques donnent accès à leur cible ; les autres cibles de lien s'ouvrent avec l'application par défaut ;

![link-handling](./public/changelog/assets/2.2.0/link-handling.webp)

#### Fenêtre Propriétés native

Sous Windows, ouvrez la boîte de dialogue système native `Propriétés` pour les éléments sélectionnés depuis le menu contextuel, le menu d'actions, `Alt+Enter` ou `Alt` + double-clic.

![native-properties](./public/changelog/assets/2.2.0/native-properties.webp)

#### Redimensionnement et réorganisation des colonnes de la vue liste

Les colonnes de la vue liste peuvent être redimensionnées et réorganisées selon vos besoins.

- **Redimensionner** : faites glisser les bords des colonnes pour modifier les largeurs ;
- **Ordre et visibilité** : gérez l'ordre et la visibilité depuis le menu `Colonnes` de l'en-tête de la liste ;
- **Options de largeur** : `Remplir la largeur disponible` et `Définir les largeurs minimales` ;

![list-column-resize](./public/changelog/assets/2.2.0/list-column-resize.webp)

#### Adresse racine « Emplacements »

L'adresse racine `Emplacements` permet d'accéder rapidement aux lecteurs et aux emplacements virtuels.

- **Barre d'adresse** : remontez d'un niveau depuis la racine d'un lecteur ou ouvrez `Emplacements` depuis la barre d'adresse ou l'éditeur d'adresse ;
- **Favoris et étiquettes** : les emplacements peuvent être ajoutés aux favoris et recevoir des étiquettes comme les autres répertoires ;
- **Vue fractionnée** : particulièrement utile pour changer de lecteur entre les volets sans quitter le navigateur ;

![root-locations-address](./public/changelog/assets/2.2.0/root-locations-address.webp)

### Extensions

#### API et vues des extensions

Les extensions bénéficient de fonctionnalités supplémentaires offertes par l'hôte et de nouveaux composants d'interface.

- **Binaires locaux** : configurez les dépendances des extensions avec une installation automatique ou en sélectionnant manuellement des binaires locaux (`Extensions > Dépendances`) ;
- **Requêtes HTTP** : les extensions peuvent effectuer des requêtes HTTP vers les hôtes autorisés par leur manifeste ;
- **Contrôle de la vue** : les extensions peuvent appliquer les préférences de disposition et de tri du navigateur (avec l'autorisation d'accès à la vue) ;
- **API du presse-papiers** : les extensions peuvent lire et écrire dans le presse-papiers (avec autorisation) ;
- **Vue liste-détail** : nouveau modèle d'interface pour les extensions, avec une liste dotée d'une fonction de recherche et un volet de détail ;

![extension-local-binaries](./public/changelog/assets/2.2.0/extension-local-binaries.webp)

![extension-dependency-config](./public/changelog/assets/2.2.0/extension-dependency-config.webp)

![extension-list-detail](./public/changelog/assets/2.2.0/extension-list-detail.webp)

![extension-http-api](./public/changelog/assets/2.2.0/extension-http-api.webp)

### Nouveaux paramètres

- **Activer la sélection par cadre** : faire glisser le pointeur depuis un espace vide pour sélectionner plusieurs éléments ;
  `Paramètres > Général > Vue des fichiers > Activer la sélection par cadre`
- **Augmenter les espacements de la vue des fichiers** : augmenter l'espacement des listes et des grilles pour faciliter la sélection ;
  `Paramètres > Général > Vue des fichiers > Augmenter les espacements de la vue des fichiers`
- **Garder la fenêtre Aperçu rapide en mémoire** : conserver l'Aperçu rapide en mémoire pour qu'il s'ouvre instantanément (utilise environ 200 Mo) ;
  `Paramètres > Général > Performances > Garder la fenêtre Aperçu rapide en mémoire`
- **Garder la fenêtre Impression en mémoire** : conserver la fenêtre Impression en mémoire pour qu'elle s'ouvre instantanément (utilise environ 200 Mo) ;
  `Paramètres > Général > Performances > Garder la fenêtre Impression en mémoire`
- **Barre d'outils du presse-papiers pour les images externes** : afficher la barre d'outils du presse-papiers pour les images copiées dans d'autres applications ;
  `Paramètres > Apparence de l'interface > Presse-papiers`
- **Barre d'outils du presse-papiers pour les chemins externes** : afficher la barre d'outils du presse-papiers pour les chemins de fichiers copiés dans d'autres applications ;
  `Paramètres > Apparence de l'interface > Presse-papiers`
- **Taille dynamique du panneau d'informations** : laisser la taille du panneau d'informations s'adapter ou désactiver cette fonction en le redimensionnant manuellement ;
  `Paramètres > Apparence de l'interface > Panneau d'informations > Taille dynamique du panneau d'informations`
- **Afficher l'image en taille réelle dans l'aperçu du panneau d'informations** : afficher les images en pleine résolution dans le panneau d'informations ;
  `Paramètres > Apparence de l'interface > Panneau d'informations > Afficher l'image en taille réelle dans l'aperçu du panneau d'informations`
- **Couper le son de l'aperçu vidéo par défaut** : couper le son des aperçus vidéo du panneau d'informations lors de la navigation ;
  `Paramètres > Apparence de l'interface > Panneau d'informations > Couper le son de l'aperçu vidéo par défaut`
- **Lire automatiquement les aperçus vidéo** : lire automatiquement les vidéos dans le panneau d'informations lorsqu'elles sont sélectionnées ;
  `Paramètres > Apparence de l'interface > Panneau d'informations > Lire automatiquement les aperçus vidéo`

### Nouveaux raccourcis

- **Propriétés natives** (`Alt+Enter`) : ouvrir la fenêtre Propriétés native pour les éléments sélectionnés sous Windows ;

### Nouvelles langues

- **Hébreu** (`עברית`) : traduction complète avec prise en charge de la disposition de droite à gauche (`Paramètres > Général > Langue`) ;

### Améliorations UX

#### Extraction d'archives

L'extraction ZIP prend désormais en charge les archives chiffrées et les noms de fichiers utilisant un encodage autre que UTF-8.

- **Archives ZIP protégées par mot de passe** : saisissez le mot de passe de l'archive lorsque l'extraction le demande ;
- **Encodage des noms de fichiers** : choisissez l'encodage dans `Options d'extraction d'archives` ; la détection automatique est privilégiée et les encodages régionaux regroupés servent de solutions de repli ;

![archive-extraction-options](./public/changelog/assets/2.2.0/archive-extraction-options.webp)

![archive-extraction-encoding](./public/changelog/assets/2.2.0/archive-extraction-encoding.webp)

#### Tri de la grille

La disposition en grille dispose désormais de ses propres options de tri dans le menu d'options du navigateur.

- **Trier par** : Nom, Éléments, Taille, Modifié, Créé, Étiquettes, Type, Liens et État du lien ;
- **Direction** : croissante ou décroissante, enregistrée séparément du tri de la vue liste ;

![grid-sorting](./public/changelog/assets/2.2.0/grid-sorting.webp)

#### Extensions shell

Le menu contextuel peut charger les actions d'extensions shell modernes enregistrées par d'autres applications sous `Extensions shell`.

![shell-extensions](./public/changelog/assets/2.2.0/shell-extensions.webp)

#### Mémoire de session

Les positions de défilement et les onglets actifs sont restaurés lorsque vous quittez une page ou un volet et y revenez pendant la même session.

#### Performances du navigateur

La navigation dans les grands dossiers et les médias est plus rapide et utilise moins de mémoire.

- **Premier chargement** : les répertoires se chargent plus rapidement lors de leur première ouverture ;
- **Chargement des icônes** : les icônes personnalisées et système s'affichent plus rapidement ;
- **Défilement dans les listes** : défilement plus fluide dans les grands répertoires ;
- **Aperçus multimédias** : les aperçus d'images, GIF et vidéos sont plus réactifs et utilisent moins de mémoire ;
- **Indexation** : indexation de la recherche globale plus stable ;

#### Page d'accueil et menus contextuels

- **Déconnecter** : déconnectez les partages réseau ou les supports amovibles depuis le menu contextuel lorsque cette fonction est prise en charge ;
- **Fermer tous les doublons** : le menu d'onglets `Fermer tous les doublons` ferme désormais tous les chemins ouverts en double dans l'espace de travail, et pas seulement les doublons de l'onglet actuel ;
- **Annulation de la sélection par clic droit** : un clic droit sur l'arrière-plan vide du navigateur annule la sélection active avant d'ouvrir le menu contextuel de l'arrière-plan ;
- **Actions de l'accueil** : les menus contextuels de la page d'accueil se ferment après l'exécution d'une action, `Ouvrir dans un nouvel onglet` ouvre le navigateur et la barre d'onglets défile automatiquement jusqu'aux nouveaux onglets ;
- **Zone de glissement de la fenêtre** : sur les barres de titre de type Linux, la zone de glissement recouvre les boutons de la barre d'outils afin de faciliter le déplacement de la fenêtre ;

![window-drag-region](./public/changelog/assets/2.2.0/window-drag-region.webp)

### Améliorations de l'interface

- **Indicateur de volet actif** : marqueur plus clair du volet actif dans la barre d'état lorsque la vue fractionnée est activée ;
- **Panneau d'informations redimensionnable** : faites glisser les séparateurs pour modifier la largeur du panneau d'informations et la répartition entre aperçu et détails ;
- **Panneau d'informations compact** : disposition des propriétés plus dense dans le panneau d'informations ;
- **Actions du menu contextuel** : `Modifier la carte` s'affiche sous forme de bouton d'action et tous les boutons d'action sont globalement plus petits ;
- **Style du navigateur** : disposition adaptative améliorée, onglets actifs mieux mis en évidence dans la vue fractionnée et vue des extensions remaniée dans la palette de commandes ;
- **Disposition RTL** : alignement plus propre pour les langues de droite à gauche ;

![resizable-info-panel](./public/changelog/assets/2.2.0/resizable-info-panel.webp)

![compact-info-panel](./public/changelog/assets/2.2.0/compact-info-panel.webp)

### Corrections de bugs

- **Taper pour rechercher** : la recherche rapide s'active désormais avec les dispositions de clavier non latines ;
- **Chargement des répertoires** : les entrées ne changent plus d'ordre à la fin du chargement d'un répertoire ;
- **Icônes personnalisées** : les icônes personnalisées ne s'affichent plus avec un retard perceptible ;
- **Cartes de grille** : les cartes de la disposition en grille ne changent plus de taille pendant le chargement ;
- **Barre de défilement de la grille** : la barre de défilement de la grille ne se cache plus derrière les en-têtes fixes ;
- **Sélection rapide** : la sélection rapide de fichiers n'ouvre plus de fichier par inadvertance ;
- **Raccourci terminal** : `Alt+T` ouvre désormais un terminal pour l'entrée sélectionnée, et non pour le répertoire courant ;
- **Ouverture de fichiers** : les fichiers s'ouvrent désormais depuis le bon répertoire de travail ;
- **Partages SMB** : les fichiers des partages SMB peuvent de nouveau être ouverts ;
- **Chemins WSL** : la gestion des chemins UNC de l'hôte WSL sous Windows a été corrigée, y compris celle de `//wsl.localhost` comme liste virtuelle de distributions ;
- **Gestionnaire de fichiers par défaut** : le réglage reste disponible pour les installations Windows directes ; la version Microsoft Store l'affiche désormais comme indisponible ;
- **AppImage (Linux)** : l'erreur `Could not create default EGL display: EGL_BAD_PARAMETER` a été corrigée ;
- **Installation d'extensions (Linux)** : les échecs d'installation des extensions contenant plusieurs fichiers dans leur répertoire `dist` ont été corrigés ;
- **Détails d'extension** : l'alignement de la page de présentation a été corrigé ;
- **Réveil de l'appareil** : l'application ne reste plus bloquée en cours de chargement après le réveil de l'appareil ;
- **Notifications de mise à jour** : les notifications de mise à jour ne s'affichent plus pour les versions non publiées ;
- **RTL** : les problèmes de disposition de droite à gauche ont été corrigés ;
- **Traductions** : les chaînes de traduction manquantes ou incorrectes ont été corrigées ;

---

## [2.1.0] - May 2026

**Résumé :** Améliorations des performances du navigateur, miniatures générées, thèmes d'extensions, impression, aperçus de fichiers, nouveaux raccourcis, améliorations de l'éditeur d'adresse, refonte du centre d'état et ajustements des onglets et de la navigation.

- [Nouvelles fonctionnalités](#nouvelles-fonctionnalités)
  - [Impression](#impression)
  - [Déposer des fichiers sur les onglets](#déposer-des-fichiers-sur-les-onglets)
  - [Aperçu de fichiers dans le panneau d'informations](#aperçu-de-fichiers-dans-le-panneau-dinformations)
  - [Colonnes de liste du navigateur](#colonnes-de-liste-du-navigateur)
- [Extensions](#extensions)
  - [Thèmes d'application depuis les extensions](#thèmes-dapplication-depuis-les-extensions)
  - [Thèmes d'icônes depuis les extensions](#thèmes-dicônes-depuis-les-extensions)
- [Nouveaux paramètres](#nouveaux-paramètres)
- [Nouveaux raccourcis](#nouveaux-raccourcis)
- [Améliorations UX](#améliorations-ux)
  - [Performances des grands répertoires](#performances-des-grands-répertoires)
  - [Recherche rapide](#recherche-rapide)
  - [Éditeur d'adresse](#éditeur-dadresse)
  - [Centre d'état](#centre-détat)
  - [Navigation et onglets](#navigation-et-onglets)
  - [Gestion des raccourcis](#gestion-des-raccourcis)
- [Améliorations de l'interface](#améliorations-de-linterface)
- [Corrections de bugs](#corrections-de-bugs)

### Nouvelles fonctionnalités

#### Impression

Les fichiers sélectionnés peuvent être imprimés directement depuis le navigateur à l'aide du menu contextuel, du menu d'actions ou de `Ctrl+O`.

- **Formats pris en charge** : images, PDF, formats texte ;
- **Fermeture rapide** : fermez la vue d'impression avec `Escape` ;

![printing](./public/changelog/assets/2.1.0/printing.webp)

#### Déposer des fichiers sur les onglets

Faites glisser des fichiers ou répertoires sur les onglets pour les déplacer ou les copier dans le répertoire d'un autre onglet.

- **Onglets comme cibles de dépôt** : les onglets deviennent des cibles de dépôt lors du glissement de fichiers dans le navigateur ;
- **Activation au survol** : le survol d'un onglet pendant le glissement permet de basculer vers cet onglet avant le dépôt ;
- **Onglets fractionnés** : les groupes d'onglets de répertoire conservent leur comportement de dépôt normal ainsi que la structure des onglets en vue fractionnée ;

![file-drop-to-tabs](./public/changelog/assets/2.1.0/file-drop-to-tabs.webp)

#### Aperçu de fichiers dans le panneau d'informations

Le panneau d'informations peut désormais afficher un aperçu de tous les types de fichiers pris en charge par l'Aperçu rapide, et plus seulement des images et des vidéos.

- **Aperçus média** : les images utilisent des miniatures générées, les vidéos et les fichiers audio disposent de commandes natives et les PDF s'affichent directement dans le panneau ;
- **Aperçus texte** : les fichiers texte affichent un aperçu décodé compact avec une limite de taille raisonnable ;
- **Solutions de repli** : les fichiers et dossiers non pris en charge conservent une simple icône générique ;

![info-panel-file-preview](./public/changelog/assets/2.1.0/info-panel-file-preview.webp)

#### Colonnes de liste du navigateur

La vue liste offre davantage de colonnes facultatives et permet de gérer plus facilement les métadonnées directement dans la liste.

- **Colonne `Créé`** : afficher la date de création et trier les éléments selon celle-ci ;
- **Colonne `Étiquettes`** : afficher les étiquettes directement dans la vue liste et les ajouter, les supprimer ou les modifier depuis cette colonne ;

![navigator-list-columns](./public/changelog/assets/2.1.0/navigator-list-columns.webp)

### Extensions

#### Thèmes d'application depuis les extensions

Les extensions peuvent désormais proposer des thèmes de couleurs complets pour l'application. Les extensions de thème installées apparaissent dans le sélecteur de thèmes.

#### Thèmes d'icônes depuis les extensions

Les extensions peuvent désormais proposer des thèmes d'icônes pour les dossiers et les fichiers du navigateur.

- **Choix séparés** : choisissez séparément les thèmes d'icônes des dossiers et des fichiers dans `Paramètres > Apparence de l'interface > Thème d'icônes` ;
- **Thèmes intégrés et d'extensions** : utilisez les thèmes d'icônes par défaut ou système intégrés, ou tout thème fourni par une extension activée ;
- **Règles d'association** : les thèmes fournis peuvent définir des icônes selon l'extension ou le nom du fichier, le nom du dossier et l'état ouvert ou fermé du dossier ;

### Nouveaux paramètres

- **Texte en gras de l'onglet actif** : mettre le titre de l'onglet actif en gras (`Paramètres > Onglets > Apparence des onglets > Texte en gras de l'onglet actif`) ;

![bold-active-tab-text-setting](./public/changelog/assets/2.1.0/bold-active-tab-text-setting.webp)

### Nouveaux raccourcis

- **Basculer la vue fractionnée** (`Ctrl+S`) : afficher ou masquer la vue fractionnée dans le navigateur ;
- **Restaurer l'onglet fermé** (`Ctrl+Shift+T`) : restaurer le dernier groupe d'onglets fermé ;
- **Créer un fichier / répertoire** (`Ctrl+Shift+M` / `Ctrl+Shift+N`) : créer un nouveau fichier ou répertoire dans le répertoire courant ;
- **Imprimer le fichier sélectionné** (`Ctrl+O`) : imprimer le fichier sélectionné ;
- **Ouvrir le chemin copié** (`Ctrl+Shift+V`) : ouvrir un chemin valide depuis le presse-papiers ;
- **Passer d'une page à l'autre** (`Alt+1` - `Alt+5`) : basculer entre Accueil, Navigateur, Tableau de bord, Paramètres et Extensions ;
- **Parcourir l'historique des répertoires** (`Alt+Left` / `Alt+Right`) : revenir en arrière ou avancer dans l'historique du navigateur ;
- **Aller au répertoire parent** (`Alt+Up`) : aller au répertoire parent ;
- **Boutons latéraux de la souris** (`Mouse Button 4` / `Mouse Button 5`) : naviguer en arrière et en avant avec les boutons latéraux de la souris ;

![create-file-directory-shortcuts](./public/changelog/assets/2.1.0/create-file-directory-shortcuts.webp)

![navigator-shortcuts](./public/changelog/assets/2.1.0/navigator-shortcuts.webp)

### Améliorations UX

#### Performances des grands répertoires

La navigation, la recherche rapide et les dossiers contenant beaucoup de médias sont plus réactifs et utilisent moins de mémoire.

- **Miniatures générées** : les miniatures d'images et de vidéos sont générées dans des dimensions réduites au lieu de charger le fichier multimédia complet dans chaque carte ;
- **Images progressives** : les cartes d'images de la grille peuvent afficher une miniature floue en basse résolution avant que la miniature finale soit prête ;
- **Annulation de la génération** : la génération de miniatures peut être annulée lorsque le dossier ou les entrées visibles changent ;
- **Performances de rendu** : dans les grands répertoires, les entrées sont rendues plus efficacement et l'Aperçu rapide utilise des miniatures générées dans une liste virtuelle ;

![low-res-image-thumbnail-preview](./public/changelog/assets/2.1.0/low-res-image-thumbnail-preview.webp)

#### Recherche rapide

La recherche rapide dispose maintenant de deux modes : passif et actif :

- **Mode passif** : il s'active automatiquement lorsque vous commencez à taper, filtre les entrées sans placer le curseur dans le champ de recherche et n'empêche pas la navigation ;
- **Mode actif** : il s'active avec `Ctrl+F`, place le curseur dans le champ de recherche et empêche la navigation, mais permet de contrôler plus précisément la requête saisie ;

Autres changements :

- **Taper pour filtrer** : la saisie de caractères alphanumériques démarre toujours la recherche rapide (mode passif) dans le volet actif ;
- **Navigation au clavier** : le premier élément correspondant est sélectionné automatiquement ;
- **Fenêtre contextuelle** : la fenêtre contextuelle de recherche rapide est plus compacte et évite de masquer les éléments du répertoire ;

![quick-search](./public/changelog/assets/2.1.0/quick-search.webp)

#### Éditeur d'adresse

L'éditeur d'adresse permet désormais d'ouvrir davantage de types de chemins.

- **Fichiers et répertoires** : ouvrez des fichiers ainsi que des répertoires depuis l'éditeur d'adresse ;
- **Chemins fréquents** : basculez vers un mode conçu pour ouvrir rapidement les chemins fréquemment utilisés ;
- **Suggestions** : accédez aux entrées de répertoire, aux correspondances exactes, aux chemins récents, aux éléments étiquetés, aux dossiers utilisateur et aux lecteurs système ;
- **Actions au clavier** : naviguez en arrière, en avant ou vers le haut, et affichez une entrée dans son répertoire parent depuis l'éditeur ;

![address-editor](./public/changelog/assets/2.1.0/address-editor.webp)

#### Centre d'état

Le centre d'état prend désormais la forme d'un widget compact dans la barre d'outils, avec des groupes d'opérations plus clairs.

- **Compteur actif** : le bouton de la barre d'outils s'étend pour former un badge affichant le nombre d'opérations actives ;
- **Groupes d'opérations** : les opérations actives et terminées sont séparées, les opérations terminées étant regroupées dans une section repliable ;
- **Tout annuler** : les opérations actives peuvent être annulées simultanément depuis l'en-tête de la section ;
- **Fiches d'opération** : les fiches d'opération affichent des libellés de type et d'état plus clairs, tels que `Copier | Succès` ou `Archive | Erreur` ;
- **Récupération du presse-papiers** : lors d'un collage, le presse-papiers est vidé dès qu'une tâche est mise en file d'attente, puis restauré si la tâche échoue ;

![status-center](./public/changelog/assets/2.1.0/status-center.webp)

#### Navigation et onglets

La navigation et le comportement des onglets sont plus prévisibles.

- **Lecteurs de la barre latérale** : un clic sur un lecteur dans la barre latérale de navigation l'ouvre dans l'onglet actuel ;
- **Répertoire courant** : le segment correspondant au répertoire courant est mieux mis en évidence et son menu contextuel s'ouvre par un clic droit sur le dernier segment de l'adresse ;
- **Onglets fermés** : les onglets restaurés reprennent leur position précédente, conservent les chemins renommés et redirigent les chemins supprimés vers l'accueil ;
- **Disposition adaptative** : les boutons de navigation de la barre d'outils se replient plus tôt, les barres d'adresse de la vue fractionnée passent sur une deuxième ligne dans les volets très étroits et les onglets compacts conservent une hauteur uniforme ;

![nav-sidebar-drive-current-tab](./public/changelog/assets/2.1.0/nav-sidebar-drive-current-tab.webp)

![current-directory-address-bar](./public/changelog/assets/2.1.0/current-directory-address-bar.webp)

#### Gestion des raccourcis

L'éditeur de raccourcis gère désormais plus clairement les conflits et la personnalisation.

- **Affectations multiples** : associez plusieurs raccourcis à une même action ;
- **Retrait des raccourcis** : retirez l'affectation d'un raccourci ;
- **Résolution des conflits** : remplacez un raccourci en conflit directement depuis le message signalant le conflit ;
- **Menu de la liste des raccourcis** : gérez les raccourcis depuis un menu contextuel dans la liste des raccourcis ;

![shortcut-editor](./public/changelog/assets/2.1.0/shortcut-editor.webp)

#### Glisser-déposer

Il est désormais possible de changer d'application avec `Alt+Tab` pendant un glissement. Les fichiers peuvent ainsi être glissés hors de Sigma File Manager sans que le pointeur ait à quitter la fenêtre ;

### Améliorations de l'interface

- **Anneau de sélection** : opacité et décalage de l'anneau de sélection, style de l'en-tête des volets et comportement du focus clavier améliorés ;
- **Barre d'onglets** : apparence de la barre d'onglets et lisibilité de l'onglet actif améliorées ;
- **Sélection de thème** : présentation du sélecteur de thème améliorée ;
- **Accès rapide** : style du panneau d'accès rapide affiné ;
- **Écran de démarrage** : ajout d'un écran de démarrage de l'application au lancement ;
- **Visibilité des fenêtres contextuelles** : visibilité améliorée des éléments translucides dans les fenêtres contextuelles ;
- **Info-bulles** : ajout d'info-bulles à davantage de boutons de la barre d'outils ;
- **Traductions** : textes japonais et vietnamiens améliorés et organisation des fichiers de langue simplifiée ;

![selection-ring](./public/changelog/assets/2.1.0/selection-ring.webp)

![tab-bar-styles](./public/changelog/assets/2.1.0/tab-bar-styles.webp)

![narrow-window-layout](./public/changelog/assets/2.1.0/narrow-window-layout.webp)

### Corrections de bugs

- **Lecteurs mappés** : le glisser-déposer sortant fonctionne de nouveau depuis les lecteurs réseau mappés ;
- **Défilement au clavier** : la première ligne n'est plus masquée par l'en-tête fixe ;
- **Gel au démarrage** : les rares gels de plusieurs minutes au démarrage sous Windows, causés par des appels système synchrones lents pendant le lancement et la recherche de mises à jour, ont été corrigés ;
- **Extraction d'archives** : les modes de fichiers Unix sont désormais conservés lors de l'extraction d'archives ;
- **HTTP des extensions** : la gestion des réponses non 2xx considérées comme définitives a été rétablie et les délais avant une nouvelle tentative peuvent désormais être annulés ;
- **Palette de commandes** : le bouton de la palette de commandes dans la barre d'outils fonctionne désormais lorsque son raccourci est personnalisé ;
- **Sélection par plage en grille** : la sélection par plage en vue grille ne sélectionne plus d'entrées hors de la plage visée ;
- **Menus contextuels** : les menus contextuels de l'élément sélectionné et du répertoire courant se ferment désormais après un clic sur une action ;
- **Enregistrement des raccourcis** : les erreurs d'enregistrement des raccourcis après le rechargement de la fenêtre ont été corrigées ;
- **Application des thèmes** : les thèmes sélectionnés s'appliquent désormais dans toutes les fenêtres ;
- **Déplacements sous macOS** : la gestion des déplacements entre volumes sous macOS a été corrigée et les cibles de bundles ont été activées ;
- **Gestionnaire de fichiers par défaut** : les valeurs précédentes du registre Windows sont désormais restaurées de manière plus sûre si l'activation du gestionnaire de fichiers par défaut échoue ;

![keyboard-scroll-floating-header](./public/changelog/assets/2.1.0/keyboard-scroll-floating-header.webp)

---
## [2.0.0-beta.3] - April 2026

**Résumé :** Système d'extensions avec marketplace, partage de fichiers en réseau local, menu d'accès rapide, archives zip, lecteurs WSL, édition des étiquettes, amélioration de l'aperçu rapide et de la recherche, améliorations des effets visuels, et de nombreuses améliorations UX et de stabilité.

- [Nouvelles fonctionnalités](#nouvelles-fonctionnalités)
  - [Système d'extensions](#système-dextensions)
  - [Gestionnaire de fichiers par défaut](#gestionnaire-de-fichiers-par-défaut)
  - [Partage en réseau local](#partage-en-réseau-local)
  - [Menu d'accès rapide](#menu-daccès-rapide)
  - [Archives Zip](#archives-zip)
  - [Détection des lecteurs WSL](#détection-des-lecteurs-wsl)
  - [Édition des étiquettes](#édition-des-étiquettes)
  - [Mises à jour intégrées](#mises-à-jour-intégrées)
  - [Copier le chemin](#copier-le-chemin)
  - [Fermer les onglets en double](#fermer-les-onglets-en-double)
  - [Menus contextuels Accueil & Tableau de bord](#menus-contextuels-accueil--tableau-de-bord)
  - [Mode de fusion des effets visuels](#mode-de-fusion-des-effets-visuels)
- [Nouveaux paramètres](#nouveaux-paramètres)
- [Nouveaux raccourcis](#nouveaux-raccourcis)
- [Nouvelles langues](#nouvelles-langues)
- [Améliorations UX](#améliorations-ux)
  - [Améliorations de l'aperçu rapide](#améliorations-de-laperçu-rapide)
  - [Améliorations de la recherche rapide](#améliorations-de-la-recherche-rapide)
  - [Opérations sur les fichiers](#opérations-sur-les-fichiers)
  - [Effets visuels](#effets-visuels)
- [Améliorations de l'interface](#améliorations-de-linterface)
- [Corrections de bugs](#corrections-de-bugs)

### Nouvelles fonctionnalités

#### Système d'extensions

Système d'extensions complet avec marketplace ouvert.

- **Marketplace** : parcourez, installez et gérez les extensions depuis le marketplace ;
- **Installation locale** : vous pouvez installer des extensions depuis un dossier local ;
- **Palette de commandes** : nouvelle façon d'activer les commandes de l'application et des extensions ;
- **Capacités** : les extensions peuvent enregistrer des raccourcis locaux et globaux, des éléments de menu contextuel, des paramètres, des pages entières et des commandes ;
- **Gestion des versions** : vous pouvez installer différentes versions d'extensions et activer la mise à jour automatique ;
- **Localisation** : les extensions peuvent fournir des traductions pour différentes langues ;
- **Gestion des binaires** : les extensions peuvent utiliser des binaires (ffmpeg, deno, node, yt-dlp, 7z, et tout autre binaire existant) ;
- **Exécution isolée** : les extensions s'exécutent dans des sandboxes ESM isolées avec des permissions granulaires ;

#### Gestionnaire de fichiers par défaut

Vous pouvez maintenant définir SFM comme gestionnaire de fichiers par défaut sur Windows (`Paramètres > Expérimental`). Lorsque ce paramètre est activé, la plupart des actions système sur les fichiers seront redirigées vers SFM :

- Icône de l'application Explorateur de fichiers ;
- Raccourci `Ctrl+E` ;
- Révéler le fichier dans le dossier ;
- Afficher les téléchargements (lorsque vous téléchargez un fichier dans le navigateur) ;
- Commandes du terminal : "start {path}", "code {path}", etc.
- Et plus encore ;

Les vues système natives comme la « Corbeille », le « Panneau de configuration » et autres programmes profondément intégrés sont délégués à l'Explorateur de fichiers natif.

#### Partage en réseau local

Partagez et diffusez des fichiers et des répertoires sur votre réseau local directement depuis l'application.

Accédez au partage en réseau local depuis le bouton de la barre d'outils dans le navigateur ou depuis le menu contextuel sur n'importe quel fichier ou répertoire. Lorsqu'un partage est actif, un code QR et des URL partageables sont affichés. Deux modes sont disponibles :

- **Diffusion** : diffusez des fichiers et des répertoires vers n'importe quel appareil de votre réseau via un navigateur web ;
- **FTP** : partagez des fichiers via FTP pour un accès direct depuis d'autres applications. Vous pouvez télécharger et envoyer des fichiers depuis et vers l'ordinateur depuis un autre appareil ;

#### Menu d'accès rapide

Le bouton « Tableau de bord » dans la barre latérale fonctionne désormais comme un menu d'accès rapide. En survolant ce bouton, un panneau s'ouvre affichant vos Favoris et vos éléments Étiquetés.

Tous les éléments du panneau sont de véritables entrées de répertoire — vous pouvez glisser-déposer des éléments vers et depuis le panneau, ouvrir des menus contextuels avec un clic droit, et effectuer toutes les opérations standard sur les fichiers.

Peut être désactivé dans `Paramètres > Apparence de l'interface > Ouvrir le panneau d'accès rapide au survol`.

#### Archives Zip

Compressez et extrayez des archives zip directement depuis le menu d'actions du navigateur de fichiers :

- **Extraire** : extrayez un fichier `.zip` dans le répertoire courant ou dans un dossier nommé ;
- **Compresser** : compressez les fichiers et répertoires sélectionnés en une archive `.zip` ;

#### Détection des lecteurs WSL

Sur Windows, l'application détecte désormais automatiquement les distributions WSL installées et affiche leurs lecteurs dans le navigateur, vous permettant de parcourir les systèmes de fichiers WSL nativement.

#### Édition des étiquettes

Vous pouvez maintenant modifier les noms et les couleurs des étiquettes. Ouvrez le sélecteur d'étiquettes sur n'importe quel fichier ou répertoire pour renommer les étiquettes, changer leur couleur ou les supprimer.

#### Mises à jour intégrées

Vous pouvez maintenant télécharger et installer les mises à jour directement depuis la notification de mise à jour sans quitter l'application.

#### Copier le chemin

Ajout de l'option « Copier le chemin » dans le menu contextuel des fichiers et répertoires.

#### Fermer les onglets en double

Ajout de la possibilité de fermer les onglets en double depuis la barre d'onglets, supprimant tous les onglets pointant vers le même répertoire.

#### Menus contextuels Accueil & Tableau de bord

Les éléments de la page d'accueil et du tableau de bord disposent désormais de menus contextuels complets, offrant les mêmes fonctionnalités que dans le navigateur.

### Nouveaux paramètres

- **Afficher la bannière média de l'accueil** : afficher ou masquer la bannière média de la page d'accueil (`Paramètres > Apparence de l'interface > Bannière média de la page d'accueil`) ;
- **Délai des info-bulles** : configurer le délai avant l'apparition des info-bulles (`Paramètres > Apparence de l'interface > Info-bulles`) ;
- **Temps relatif** : afficher les horodatages récents en format relatif, par ex. « il y a 5 min » (`Paramètres > Général > Date / heure`) ;
- **Format de date et heure** : configurer le format du mois, le format régional, l'horloge 12 heures, les secondes et les millisecondes (`Paramètres > Général > Date / heure`) ;
- **Flou de l'arrière-plan des dialogues** : définir l'intensité du flou pour l'arrière-plan des dialogues (`Paramètres > Apparence de l'interface > Paramètres de style`) ;
- **Filtres de luminosité et de contraste** : ajuster les filtres de style de luminosité et de contraste pour l'interface de l'application (`Paramètres > Apparence de l'interface > Paramètres de style`) ;
- **Luminosité du média en superposition** : ajuster la luminosité du média en superposition des effets visuels (`Paramètres > Apparence de l'interface > Effets visuels`) ;
- **Mode de fusion des effets visuels** : ajuster le mode de fusion pour les effets visuels, vous permettant de choisir comment le média d'arrière-plan se mélange avec l'interface de l'application (`Paramètres > Apparence de l'interface > Effets visuels`) ;
- **Mettre en pause la vidéo d'arrière-plan** : mettre en pause la bannière d'accueil et la vidéo d'arrière-plan lorsque l'application est inactive ou réduite (`Paramètres > Apparence de l'interface > Effets visuels`) ;
- **Gestionnaire de fichiers par défaut** : définir Sigma File Manager comme explorateur de fichiers par défaut sur Windows (`Paramètres > Expérimental`) ;
- **Lancement au démarrage du système** : lancer automatiquement l'application lorsque vous vous connectez à votre système (`Paramètres > Général > Comportement au démarrage`) ;

### Nouveaux raccourcis

- **Copier le chemin du répertoire courant** (`Ctrl+Shift+C`) : copier le chemin du répertoire courant dans le presse-papiers ;
- **Recharger le répertoire courant** (`F5`) : actualiser la liste des fichiers du navigateur ;
- **Zoom avant / arrière** (`Ctrl+=` / `Ctrl+-`) : augmenter ou diminuer le zoom de l'interface ;
- **Plein écran** (`F11`) : basculer en mode plein écran ;

### Nouvelles langues

- **Hindi** ;
- **Ourdou** ;

### Améliorations UX

#### Améliorations de l'aperçu rapide

- **Navigation dans les médias** : naviguez entre les fichiers du répertoire courant sans fermer l'aperçu rapide ;
- **Aperçu des fichiers texte** : aperçu amélioré des fichiers texte avec détection correcte de l'encodage, édition en ligne et rendu du markdown ;

#### Améliorations de la recherche rapide

- **Toutes les propriétés** : recherchez par n'importe quelle propriété de fichier — nom, taille, nombre d'éléments, modifié, créé, accédé, chemin ou type MIME (par ex. `modified: today`, `mime: image`) ;
- **Plages de taille** : filtrez par taille en utilisant des comparaisons et des plages (par ex. `size: >=2mb`, `size: 1mb..10mb`) ;

#### Opérations sur les fichiers

- **Sécurité de résolution des conflits** : amélioration de la sécurité des fichiers dans la fenêtre de résolution des conflits pour prévenir la perte accidentelle de données ;
- **Collage à usage unique** : les éléments copiés ne peuvent être collés qu'une seule fois, empêchant les collages en double accidentels ;
- **Copier le texte** : permet de copier le texte de l'interface avec `Ctrl+C` lorsqu'aucun fichier n'est sélectionné ;

#### Effets visuels

- **Gestionnaire d'arrière-plan** : ajout d'un gestionnaire d'arrière-plan dans la page des paramètres pour une personnalisation centralisée de l'arrière-plan ;
- **Réinitialisation des effets d'arrière-plan** : ajout d'un bouton de réinitialisation pour les paramètres des effets d'arrière-plan ;

#### Autre

- **Réduction de la taille de l'application** : réduction de la taille du bundle en excluant les arrière-plans intégrés haute résolution et en utilisant des aperçus compressés dans l'éditeur de bannière média ;
- **Recherche globale** : affichage d'un bouton « afficher les paramètres » dans l'état vide et augmentation de la profondeur de recherche par défaut ;
- **Raccourcis Windows** : les fichiers `.lnk` ouvrent désormais leur cible dans le navigateur au lieu de les lancer en externe ;
- **Tableau de bord** : amélioration de la disposition de la section étiquetée ;
- **Menu contextuel de la barre d'adresse** : ajout d'un menu contextuel aux éléments de la barre d'adresse ;
- **Menu contextuel du navigateur** : affichage du menu contextuel lors d'un clic sur une zone vide du navigateur ;
- **Ouvrir dans un nouvel onglet** : ouvrir les répertoires dans un nouvel onglet avec un clic du bouton central de la souris ;
- **Défilement des onglets** : les onglets nouvellement ajoutés défilent automatiquement pour être visibles ;
- **Focus des menus** : les menus ne renvoient plus le focus à leur bouton déclencheur lorsqu'ils sont fermés par un clic extérieur ;
- **Fermer la recherche** : fermer la recherche globale avec `Escape` ;
- **Lancement plus rapide** : légère amélioration de la vitesse de lancement de l'application en préchargeant les paramètres en Rust ;
- **Répertoires utilisateur** : ajout de la possibilité d'ajouter et de supprimer des répertoires utilisateur sur la page d'accueil ;
- **Limites des listes** : diminution des limites pour les entrées fréquentes et d'historique afin d'améliorer les performances ;

### Améliorations de l'interface

- **Icônes de la barre d'outils** : uniformisation des couleurs des icônes de la barre d'outils dans l'application ;
- **Animations des cartes** : ajout d'effets de décalage et d'apparition progressive aux cartes ;
- **Thème clair** : amélioration des couleurs et du contraste du thème clair ;
- **Stabilité au lancement** : amélioration de la stabilité visuelle lors du lancement de l'application pour réduire le scintillement ;
- **Notifications** : amélioration du design des notifications pour une meilleure cohérence ;
- **Défilement automatique des onglets** : défilement automatique de l'onglet sélectionné pour le rendre visible lors de l'ouverture de la page du navigateur ;
- **Libellés du chemin racine** : normalisation des libellés du chemin racine dans les onglets et le panneau d'informations ;
- **Traductions** : amélioration des traductions dans l'application ;

### Corrections de bugs

- Correction du gel de l'interface lors de la copie ou du déplacement de nombreux éléments ; ajout de la progression des opérations de fichiers au centre d'état ;
- Correction du gel de l'interface lors de la suppression de nombreux éléments ; ajout de la progression de la suppression au centre d'état ;
- Correction du menu contextuel en vue grille qui ne s'ouvrait pas pour le répertoire courant lorsqu'un autre élément avait déjà un menu ouvert ;
- Correction du panneau d'informations n'affichant pas toutes les informations pour le répertoire courant ;
- Correction des raccourcis de l'application enregistrés sur la fenêtre d'aperçu rapide au lieu de la fenêtre principale uniquement ;
- Correction des fichiers glissés depuis les navigateurs web qui n'étaient pas traités ;
- Correction des noms de fichiers provenant de dépôts d'URL externes ne conservant pas les segments valides ;
- Correction de la bannière d'accueil qui était déplaçable ;
- Correction du cache des icônes système non indexé par chemin de fichier, causant des icônes incorrectes ;
- Correction des entrées racine Windows inaccessibles apparaissant dans le navigateur ;
- Correction des raccourcis personnalisés non identifiés sur certaines dispositions de clavier ;
- Correction des connexions SSHFS sur Linux ;
- Correction de la barre d'adresse créant des entrées d'historique en double lors d'un clic sur le fil d'Ariane ;
- Correction des résultats de la recherche globale ne répondant pas à la navigation au clavier ;
- Correction des résultats de la recherche globale ne s'ouvrant pas au clic ;
- Correction de l'état de la recherche globale ne se synchronisant pas après l'indexation incrémentale ;
- Correction du glisser-déposer sortant ne fonctionnant pas dans certaines applications ;
- Correction du design incohérent des badges de raccourcis dans l'application ;
- Correction de la visibilité des colonnes du navigateur dans les panneaux étroits ;

---

## [2.0.0-beta.2] - February 2026

**Résumé :** Raccourcis globaux, nouveaux paramètres, nouvelles fonctionnalités, filtrage de fichiers amélioré, barre d'adresse améliorée, améliorations de la bannière d'accueil et corrections de bugs.

### Raccourcis globaux

Vous pouvez désormais utiliser des raccourcis clavier pour interagir avec l'application même lorsqu'elle n'est pas au premier plan.

Raccourcis ajoutés :

- `Win+Shift+E` pour afficher et mettre au premier plan la fenêtre de l'application ;

### Nouveaux paramètres

Ajout d'un paramètre pour choisir ce qui se passe lorsque le dernier onglet est fermé.

![Paramètre fermer le dernier onglet](./public/changelog/assets/beta-2/setting-close-last-tab.png)

### Nouvelles fonctionnalités

Ajout de nouvelles fonctionnalités en avant-première :

- Emplacements réseau : permet de connecter un emplacement réseau (SSHFS (SSH) / NFS / SMB / CIFS) ;
- [Linux] Montage de lecteurs : permet de démonter des emplacements ;

### Filtre de fichiers

Le filtre de fichiers a été amélioré :
- Désormais, lorsque vous changez de répertoire, il se vide et se ferme automatiquement ;
- La fonction « filtrer en tapant » s'active dans le panneau sélectionné, pas le premier ;

### Barre d'adresse

- Design amélioré et logique d'auto-complétion ;
- Les séparateurs de chemin sont désormais des menus déroulants qui permettent une navigation rapide vers n'importe quel répertoire parent ;

![Menus des séparateurs](./public/changelog/assets/beta-2/divider-menus.png)

### Bannière d'accueil / Effets d'arrière-plan

- Design amélioré de l'éditeur de bannière média :
  - Le menu des options de la bannière média s'ouvre désormais vers le bas pour éviter d'obstruer la vue ;
  - Vous pouvez maintenant cliquer à l'extérieur pour fermer l'éditeur de position de l'arrière-plan ;
  - Le champ URL déplacé au-dessus des arrière-plans personnalisés ;
- Les images/vidéos personnalisées peuvent être utilisées dans les effets visuels d'arrière-plan ;
- Suppression de certaines images de bannière média par défaut ;
- Ajout d'une nouvelle image de bannière « Exile by Aleksey Hoffman » ;

### Améliorations UX

- L'application restaure la position précédente de la fenêtre au lancement ;
- L'onglet courant peut désormais être fermé avec le raccourci `Ctrl+W` ou un clic du bouton central de la souris ;
- Augmentation de la taille des icônes de fichiers en vue grille ;

### Corrections de bugs

- Correction du déplacement de fichiers entre onglets les déplaçant parfois au mauvais emplacement ;
- Correction du navigateur affichant parfois de mauvaises icônes système pour les répertoires ;
- Correction de la création de plusieurs instances de l'application et de la barre système ;
- Correction du menu des extensions shell récupérant les données périodiquement, ce qui forçait la liste à défiler vers le haut en permanence ;

## [2.0.0-beta.1] - February 2026

**Résumé :** Améliorations majeures d'utilisabilité et de design incluant la navigation au clavier, de nouveaux raccourcis, l'ouverture dans le terminal, l'actualisation automatique des répertoires, le glisser-déposer, et des améliorations de la recherche et des vues en liste.

### Navigation au clavier

Naviguez dans les fichiers à l'aide du clavier avec un support complet pour les dispositions en grille et en liste et la vue divisée.

- Touches fléchées pour la navigation spatiale en vue grille et la navigation séquentielle en vue liste ;
- Entrée pour ouvrir le répertoire ou fichier sélectionné, Retour arrière pour revenir en arrière ;
- Ctrl+Gauche / Ctrl+Droite pour basculer le focus entre les panneaux de la vue divisée ;
- Ctrl+T pour ouvrir le répertoire courant dans un nouvel onglet ;
- Tous les raccourcis de navigation sont personnalisables dans Paramètres > Raccourcis ;

### Actualisation automatique des répertoires

La vue du navigateur s'actualise automatiquement lorsque des fichiers sont créés, supprimés, renommés ou modifiés dans le répertoire courant.

- Les tailles des fichiers se mettent à jour automatiquement lorsqu'elles sont modifiées par des applications externes ;
- Surveillance efficace du système de fichiers avec anti-rebond pour éviter les actualisations excessives ;
- Mises à jour intelligentes basées sur les différences ne modifiant que les éléments affectés, préservant la position de défilement et la sélection ;

### Glisser-déposer

<video width="100%" mute autoplay loop controls src="./public/changelog/assets/beta-1/drag-and-drop.mp4"></video>

Vous pouvez désormais glisser des fichiers et des dossiers pour les copier/déplacer facilement. Glissez entre les panneaux, depuis ou vers les listes de résultats de recherche, depuis ou vers des applications externes.

### Conflits de copie

Ajout d'une fenêtre modale pour une résolution facile des conflits de copie/déplacement.

### Mise à jour automatique

Ajout de la vérification automatique des mises à jour (peut être contrôlée depuis les paramètres).

### Éditeur de média de la bannière d'accueil

Ajout d'un éditeur pour la personnalisation de la bannière de la page d'accueil. Vous pouvez maintenant télécharger des images et vidéos personnalisées (les fichiers locaux et les URL distantes sont supportés)

### Améliorations de la vue en liste

- Design amélioré et correction de petits désagréments ;
- Ajout de la personnalisation de la visibilité des colonnes : choisissez quelles colonnes afficher ;
- Ajout du tri par colonnes : cliquez sur les en-têtes de colonnes pour trier les entrées ;
- La disposition par défaut du navigateur est passée en vue liste ;

### Améliorations de la recherche globale

- Disposition et design mis à jour avec support du glisser-déposer ;
- La recherche est désormais disponible pendant l'indexation des lecteurs ;

### Ouvrir dans le terminal

Ouvrez des répertoires dans votre terminal préféré directement depuis le menu contextuel.

- Détection automatique des terminaux installés sur Windows, macOS et Linux ;
- Windows Terminal affiche tous les profils shell configurés avec les icônes d'exécutables ;
- Le terminal par défaut de Linux est auto-détecté et affiché en premier ;
- Inclut les modes normal et administrateur/élevé ;
- Raccourci par défaut : Alt+T ;

### Localisation

- Ajout de la langue slovène (grâce à : @anderlli0053) ;

### Améliorations UI / UX

- Ajout d'un sélecteur de police : choisissez la police de l'interface parmi les polices système installées ;
- Ajout d'un menu « Créer nouveau » pour créer rapidement des fichiers ou des répertoires ;
- Affichage d'une vue d'état vide lors de la navigation vers des répertoires vides ;
- La barre d'état affiche le nombre total d'éléments avec le nombre masqué lorsque la liste est filtrée ;
- Les éléments nouvellement créés, copiés et déplacés défilent automatiquement pour être visibles ;
- La barre d'outils du presse-papiers affichée une seule fois sous les panneaux au lieu de dans chaque panneau ;
- Design simplifié de la fenêtre de renommage ;
- Icônes de la barre d'outils responsives qui se replient dans un menu déroulant pour les petites fenêtres ;
- Suppression de l'onglet « Navigation » vide des paramètres ;
- Le renommage d'un répertoire met désormais à jour son chemin dans tous les onglets, espaces de travail, favoris, étiquettes, historique et éléments fréquents ;
- La suppression d'un fichier ou répertoire le retire désormais de toutes les listes stockées et redirige les onglets concernés vers l'accueil ;
- Les chemins inexistants dans les favoris, étiquettes, historique et éléments fréquents sont désormais nettoyés automatiquement au démarrage ;

### Corrections de bugs

- Correction de l'état d'indexation de la recherche globale ne se mettant pas à jour en temps réel ;
- Correction du panneau de la vue divisée ne se mettant pas à jour lorsque son répertoire est supprimé ou renommé depuis l'autre panneau ;
- Correction des onglets se chargeant avec une erreur lorsque leur chemin stocké n'existe plus ;
- Correction des icônes système affichant la même icône pour tous les fichiers du même type au lieu d'icônes uniques par fichier ;
- Correction des raccourcis clavier ne fonctionnant pas dans le second panneau de la vue divisée ;
- Correction des raccourcis clavier cessant de fonctionner après la navigation entre les pages ;
- Correction d'une fuite mémoire avec les écouteurs de touche du filtre non nettoyés au démontage ;
- Linux : ajout du support de la récupération de l'application par défaut dans le menu « ouvrir avec » ;

---

## [2.0.0-alpha.6] - January 2026

**Résumé :** Fenêtre Nouveautés, Aperçu rapide, améliorations du menu contextuel et nouveaux paramètres.

### Fenêtre Nouveautés

Une fenêtre de journal des modifications qui affiche les nouvelles fonctionnalités et améliorations pour chaque version.

- Apparaît automatiquement après les mises à jour (peut être désactivé) ;
- Parcourez toutes les versions ;
- Consultez les descriptions détaillées et les captures d'écran pour chaque fonctionnalité ;

### Aperçu rapide

Prévisualisez les fichiers sans les ouvrir complètement grâce à une fenêtre d'aperçu légère.

- Appuyez sur `Espace` ou l'option « Aperçu rapide » dans le menu contextuel pour visualiser rapidement les fichiers ;
- Fermez instantanément avec `Espace` ou `Escape`.
- Supporte les images, vidéos, audio, fichiers texte, PDF et plus encore ;

<video width="100%" mute autoplay loop controls src="./public/changelog/assets/alpha-6/quick-view.mp4"></video>

### Calcul de la taille des répertoires

- La taille des répertoires est désormais calculée automatiquement ;
- Vous pouvez voir la taille totale de tous les répertoires, y compris tous les sous-répertoires et fichiers, dès que vous ouvrez un répertoire ;

![Ouvrir avec](./public/changelog/assets/alpha-6/size.png)

### Nouvelles options du menu contextuel

#### Ouvrir avec

- Choisissez quelle application utiliser pour ouvrir un fichier ;
- Configurez des préréglages personnalisés pour ouvrir des fichiers dans des applications avec des paramètres ;
- Visualisez toutes les applications compatibles pour n'importe quel type de fichier ;
- Définissez des applications par défaut pour des types de fichiers spécifiques ;

![Ouvrir avec](./public/changelog/assets/alpha-6/open-with.png)

#### Extensions shell

- Accédez aux éléments du menu contextuel shell de Windows ;
- Accédez aux extensions shell tierces (7-Zip, Git, etc.) ;

![Extensions shell](./public/changelog/assets/alpha-6/shell-extensions.png)

### Nouveaux paramètres

#### Détection des lecteurs

- Met l'application au premier plan lorsque des lecteurs amovibles sont connectés (peut être désactivé) ;
- Contrôlez le comportement d'ouverture automatique de l'Explorateur Windows pour les lecteurs amovibles ;

#### Filtrer en tapant

Commencez à taper n'importe où dans le navigateur pour filtrer instantanément les éléments du répertoire courant ;

#### Raccourci de recherche des paramètres

Nouveau raccourci clavier pour un accès rapide à la recherche dans les paramètres ;

#### Données statistiques utilisateur

- Ajout d'une section de paramètres statistiques ;
- Sur la page du tableau de bord, vous pouvez voir, naviguer, effacer l'historique, les favoris et les éléments fréquemment utilisés ;

### Améliorations de la recherche

Recherche globale améliorée avec un système hybride indexé + direct pour des résultats plus fiables et à jour.

- Les recherches prennent désormais systématiquement moins d'une seconde (~1 To de lecteur plein), quel que soit l'emplacement des fichiers sur vos lecteurs ;
- Lorsque vous recherchez dans vos « chemins prioritaires » (ceux que vous ouvrez souvent), vous obtenez des résultats instantanément et les fichiers sont trouvés même s'ils viennent d'être créés et n'ont pas encore été indexés.

#### Les chemins prioritaires incluent :
- Répertoires utilisateur : Téléchargements, Documents, Bureau, Images, Vidéos, Musique ;
- Favoris ;
- Récemment ouverts ;
- Fréquemment utilisés ;
- Étiquetés ;

---

## [2.0.0-alpha.5] - January 2026

**Résumé :** Opérations sur les fichiers, recherche globale et personnalisation des raccourcis.

### Recherche globale

Recherche puissante sur tout le disque qui indexe et recherche des fichiers sur tous vos lecteurs. Comprend la correspondance approximative pour trouver des fichiers même avec des fautes de frappe, la ré-indexation automatique périodique, l'indexation prioritaire des répertoires fréquemment utilisés et l'analyse parallèle optionnelle pour une indexation plus rapide.

![Recherche globale](./public/changelog/assets/alpha-5/search.png)

### Opérations sur les fichiers

Support complet des opérations sur les fichiers avec copie, déplacement et suppression incluant le suivi de la progression. Inclut également le renommage de fichiers et dossiers sur place.

### Éditeur de raccourcis

Personnalisez tous les raccourcis clavier de l'application. Visualisez les associations actuelles, détectez les conflits et réinitialisez les valeurs par défaut.

### Améliorations du navigateur

Ajout de l'option d'afficher les icônes système natives pour les fichiers et répertoires au lieu de glyphes minimalistes. Les onglets de navigation des paramètres restent désormais fixés en haut de la page lors du défilement.

---

## [2.0.0-alpha.4] - January 2026

**Résumé :** Page d'accueil, effets visuels et options de personnalisation utilisateur.

### Page d'accueil

Une belle page d'accueil avec une bannière média animée, une liste de lecteurs et un accès rapide aux répertoires utilisateur courants comme Documents, Téléchargements, Images et plus encore.

### Effets visuels

Section d'effets visuels personnalisables dans les paramètres qui ajoute du flou, de l'opacité et des effets de bruit à l'arrière-plan de l'application. Supporte des paramètres différents pour chaque page.

### Éditeur de répertoires utilisateur

Personnalisez vos cartes de répertoires utilisateur avec des titres, icônes et chemins personnalisés. Personnalisez l'apparence de vos répertoires d'accès rapide sur la page d'accueil.

### Éditeur de position de la bannière

Ajustez finement la position de vos arrière-plans de bannière de la page d'accueil. Ajustez le zoom, le positionnement horizontal et vertical pour un rendu parfait.

### Améliorations des paramètres

- La recherche dans les paramètres fonctionne désormais dans toutes les langues, pas seulement la langue courante ;
- L'application restaure le dernier onglet de paramètres visité au rechargement au lieu d'ouvrir le premier à chaque fois ;

---

## [2.0.0-alpha.3] - December 2025

**Résumé :** Vue du navigateur avec onglets, espaces de travail et un nouveau système de design.

### Vue du navigateur

L'expérience de navigation de fichiers principale avec un système d'onglets moderne supportant les espaces de travail, un nouveau design de barre d'outils de fenêtre avec des contrôles intégrés, et une navigation à double panneau pour une gestion efficace des fichiers.

### Miniatures vidéo

Ajout de miniatures d'aperçu pour les fichiers vidéo dans le navigateur.

### Migration du système de design

Migration de l'application de Vuetify vers Sigma-UI pour un design plus spacieux et moderne avec une qualité de code améliorée.

---

## [2.0.0-alpha.1] - January 2024

**Résumé :** Réécriture complète utilisant des technologies modernes.

### Migration Tauri

Sigma File Manager v2 a été reconstruit de zéro en utilisant Vue 3 Composition API, TypeScript et Tauri v2. La taille d'installation de l'application est passée de 153 Mo à seulement 4 Mo sur Windows. La taille de l'application installée est passée de 419 Mo à 12 Mo.

### Panneaux redimensionnables

Ajout de la fonctionnalité de panneaux redimensionnables qui permet de diviser la vue du navigateur en deux et de travailler avec 2 répertoires côte à côte.

### Fonctionnalités initiales

Navigation de fichiers basique avec listing de répertoires, gestion de fenêtre avec les contrôles réduire, agrandir et fermer, et une structure initiale de page de paramètres.
