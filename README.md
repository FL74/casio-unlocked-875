# Casio Unlocked pour la 875 en OS 02.20

> **Version modifiée, non officielle (fork), mise à jour le 15 décembre 2026**, de
> [PointOfPressure/casio-unlocked](https://github.com/PointOfPressure/casio-unlocked) 0.5.14, par FL74.
> Elle n'est ni faite ni vérifiée par les auteurs d'origine. Même licence : LGPL-3.0-or-later.

Casio Unlocked est l'application qui jailbreake la CASIO fx-CG100 / Graph Math+ : elle installe l'OS de CASIO avec
un menu d'add-ins (HOME, puis TOOLS), puis copie des apps et des jeux (CG100+, DOOM, émulateurs…). Le projet
d'origine est de l'équipe Casio Unlocked : tout le mérite du jailbreak leur revient.

> 🤖 **Pas à l'aise avec Linux ou la compilation ? Fais-toi guider par ton IA.** Ouvre
> [**AIDE-IA.md**](AIDE-IA.md), copie tout le fichier et colle-le dans ton assistant IA (ChatGPT, Claude,
> Gemini…), puis dis-lui ce que tu veux faire. Il contient toutes les étapes, les commandes, les erreurs connues et
> les règles de sécurité de ce projet : ton IA pourra t'accompagner pas à pas, sous Linux comme sous Windows.

## Ce que cette version ajoute

**1. Le modèle 875 déjà passé en OS 02.20.2202.** L'application officielle le refuse (« Model 875 on 02.20.2202
isn't supported yet ») : elle n'accepte la 875 qu'en 02.00. Ici, une 875 en 02.20.2202 reste en 02.20 (pas de
retour en 02.00) et reçoit l'OS 02.20 de CASIO avec le menu.

Pourquoi c'est le bon OS :
- La mise à jour officielle 2.20 de CASIO (« fx-CG100 GRAPH MATH+ fx-1AU GRAPH OS Ver.2.20 Update ») contient
  **une seule image de l'OS pour tous les modèles**, marquée 875. Sa taille et son CRC-32 sont exactement ceux de
  l'image utilisée ici. Le programme d'écriture de CASIO (le flasher) correspond aussi.
- Le « .2202 » n'est pas dans l'OS : c'est la marque des Graph Math+ (une Graph Math+ neuve affiche 01.00.2202).
- La zone du numéro de modèle n'est pas couverte par la somme de contrôle de CASIO, et l'application y recopie de
  toute façon l'identifiant de la calculatrice avant d'écrire, comme le fait l'outil de CASIO.
- Toutes les vérifications de l'application d'origine sont gardées (SHA-256 de chaque fichier, somme de contrôle
  CASIO, modèle), avec de nouveaux tests sur la calculatrice simulée.

**2. Des outils pour copier des fichiers sur la calculatrice sous Linux**, quand le PC ne l'ouvre pas tout seul.
Le stockage de la calculatrice renvoie des erreurs sur les gros transferts USB, ce qui empêche Linux de l'ouvrir
et la fait se déconnecter au bout de 30 secondes. Ces outils l'ouvrent tout de suite, en petits transferts
(16 Ko), copient, relisent chaque fichier pour vérifier, puis la ferment proprement :
- la commande `casio` : monte la calculatrice depuis n'importe quel terminal (`casio eject` pour la démonter) ;
- la fenêtre **Casio Drop** (`tools/calc-drop.py`) : on y glisse ses jeux (.gb, .gbc, .nes) et apps (.g3a) ;

Elles s'installent avec `install.sh` : voir [Installer les outils Linux](#installer-les-outils-linux).

**3. Une correction pour Prizoop, l'émulateur Game Boy.** Un émulateur imite une console : Prizoop fait lire à la
calculatrice les jeux Game Boy et Game Boy Color. Celui de la version officielle se fige en pleine partie dans
presque tous les jeux. `tools/prizoop-fix.py` le répare : voir [**PRIZOOP.md**](PRIZOOP.md).

## Ce qui a été testé sur une vraie calculatrice

Une seule calculatrice : fx-CG100 / Graph Math+ modèle 875, OS 02.20.2202, sous Linux.

Le 10 décembre 2026, avec cette version (0.5.14) et les fichiers officiels 0.5.14 :
- ✔ Essai à blanc du retour à l'OS d'origine (`dryrun restore`) : bonne image, rien n'est écrit.
- ✔ **Retour à l'OS d'origine** (« Restore stock OS ») : écrit et validé ; la calculatrice démarre sur l'OS de
  CASIO et le menu des add-ins ne s'ouvre plus.
- ✔ **Jailbreak** : écrit et validé ; l'OS démarre, HOME puis TOOLS ouvre le nouveau menu.
- ✔ **Mode examen** : les add-ins sont bloqués ; après la sortie du mode examen, ils remarchent.

Le 8 décembre 2026, avec les fichiers 0.5.12 : jailbreak, CG100+, DOOM et Prizoop marchaient, mais en mode
examen certains add-ins se lançaient encore (le verrouillage n'existe que depuis la 0.5.13). Utilise donc les
fichiers officiels les plus récents.

Le 15 décembre 2026, avec [Prizoop corrigé](PRIZOOP.md) :
- ✔ Zelda: Link's Awakening DX, qui se figeait dans l'intro, ne se fige plus.

- ✗ **Pas testé** : Windows, toute autre 875 en 02.20.

**Bientôt dans la version officielle.** L'auteur de Casio Unlocked a accepté d'intégrer cette modification et de
créditer FL74 ([issue #1](https://github.com/PointOfPressure/casio-unlocked/issues/1)). La version propre qui lui
est destinée (0.5.14 + seulement `src/` et `tools/pack-payload.sh`) est dans la branche
[`pour-pressure-0.5.14`](https://github.com/FL74/casio-unlocked-875/tree/pour-pressure-0.5.14). Quand elle sera
dans l'officielle, utilise simplement l'application officielle.

Si tu l'essaies sur ta calculatrice, ouvre une « issue » ici pour dire ce qui a marché ou pas.

## L'utiliser

Il n'y a pas de téléchargement prêt à l'emploi : l'application contient l'OS de CASIO, qui ne peut pas être
publié ici. Il faut la compiler soi-même. On la compile toujours depuis Linux, comme le projet d'origine ; pour
Windows, voir [Sous Windows](#sous-windows) plus bas.

### Sous Linux

1. Installer Rust (https://rustup.rs) et les bibliothèques de GPUI (xkbcommon, wayland, vulkan, fontconfig,
   freetype).
2. Télécharger la version **officielle** de Casio Unlocked depuis le site de ses auteurs et la décompresser.
   Elle contient les fichiers de CASIO et les apps, que l'outil suivant récupère et vérifie avec la liste
   d'empreintes (SHA-256) du programme officiel (marche avec le programme Linux ou avec `casio-unlocked.exe`) :
   ```sh
   python3 -I tools/payload-from-release.py casio-unlocked-linux-x86_64/casio-unlocked
   ```
   Ces fichiers restent sur ton PC (dossier `payload/`) : ne les publie jamais.
3. Compiler, puis lancer le test sur la calculatrice simulée :
   ```sh
   cargo build --release
   target/release/casio-unlocked selftest
   ```
4. Calculatrice chargée, branchée, en mode **OS Update** : d'abord un essai à blanc, qui n'écrit rien :
   ```sh
   sudo target/release/casio-unlocked dryrun
   ```
   Puis l'application : `CU_NO_UPDATE=1 target/release/casio-unlocked`, bouton **Jailbreak**, environ
   3 minutes sans toucher au câble. (`CU_NO_UPDATE=1` évite qu'elle se remplace par la version officielle.)
5. Ensuite, en mode **Flash USB**, copier le menu et les apps (l'application le propose, ou avec les outils
   ci-dessus).

Sans le dossier `payload/`, `tools/stub-payload.sh` permet de compiler pour vérifier le code, mais cette
version ne peut rien écrire.

**Version officielle utilisée.** Cette version est basée sur la **0.5.14** et testée avec ses fichiers. Le site
officiel ne propose que la dernière version : si elle est plus récente que la 0.5.14 et que
`payload-from-release.py` refuse ses fichiers, c'est qu'ils ont changé : ouvre une issue.

### Sous Windows

Comme pour l'application officielle, le programme Windows (`casio-unlocked.exe`) se **fabrique depuis Linux**,
puis on le copie sur le PC Windows. Pas besoin d'un PC Linux : **WSL** (le Linux intégré à Windows 10/11, à
installer avec `wsl --install` dans PowerShell) suffit.

1. Dans Linux ou WSL (Ubuntu), installer Rust, MinGW (pour fabriquer un programme Windows) et la cible Windows :
   ```sh
   sudo apt install mingw-w64
   rustup target add x86_64-pc-windows-gnu
   ```
2. Récupérer les fichiers de CASIO (étape 2 ci-dessus, avec la version officielle Linux ou Windows).
3. Fabriquer le `.exe` :
   ```sh
   CARGO_TARGET_X86_64_PC_WINDOWS_GNU_LINKER=x86_64-w64-mingw32-gcc \
     cargo build --release --target x86_64-pc-windows-gnu
   ```
   Le programme est dans `target/x86_64-pc-windows-gnu/release/casio-unlocked.exe`. Il contient l'OS de CASIO :
   garde-le pour toi, ne le publie pas.
4. Sous Windows : lancer `casio-unlocked.exe` et accepter la demande d'administrateur (il n'est pas signé : si
   Windows affiche « Windows a protégé votre PC », cliquer sur Informations complémentaires, puis Exécuter
   quand même). Calculatrice en mode **OS Update**, bouton **Jailbreak**. Pour les apps, en mode **Flash
   USB** : Windows ouvre la calculatrice tout seul, l'application copie le menu et les apps.

**État pour Windows :** la modification pour la 875 est dans la partie commune du code, la même pour Linux et
Windows. GitHub vérifie à chaque mise à jour que le programme Windows se compile (onglet « Actions »). Mais il
n'a **pas encore été essayé sur un vrai Windows avec une calculatrice** : si tu le fais, dis-le dans une issue.

## Ce que permet le jailbreak

Le jailbreak ajoute un **menu d'add-ins** à la calculatrice : HOME, puis TOOLS. Ce menu lance des programmes
`.g3a` (des « add-ins ») posés à la racine de la calculatrice en mode Flash USB. L'OS de CASIO, lui, continue de
marcher normalement (calculs, graphes, Python…).

**➜ Toutes les apps, expliquées une par une, avec leurs auteurs et comment les installer : [APPS.md](APPS.md).**

Les apps fournies avec Casio Unlocked (dans la version officielle, donc dans ton `payload/` une fois récupéré) :

| App | Ce que c'est | Fichiers à copier |
|---|---|---|
| **CG100+** | L'OS de CASIO refait en app, avec résultats exacts : calculs, équations, graphes… | `CGOS.g3a` |
| **DOOM** | L'épisode gratuit (shareware) de DOOM. | `CGDoom.g3a` + `DOOM1.WAD` |
| **Bad Apple** | Les 20 premières secondes de la vidéo Bad Apple!!. | `BadApple.g3a` + `BADAPPLE.BIN` |
| **Prizoop** | Émulateur Game Boy et Game Boy Color (jeux non fournis). À [corriger](PRIZOOP.md) avant usage. | `Prizoop.g3a` |
| **NESizm** | Émulateur NES (jeux non fournis, noms courts). | `NESizm.g3a` |
| **Abyss** | Quiz où la bonne réponse la plus rare gagne. | `Abyss.g3a` + `ABYSS.DAT` |
| **Pips** | Roguelike de dés : combos, charmes, 8 niveaux. | `Pips.g3a` |
| Duet *(bêta)* | Deux points qui tournent pour éviter des blocs. | `Duet.g3a` |
| Maverick Bird *(bêta)* | Passer entre les murs, avec une épreuve tous les 6 murs. | `Maverick.g3a` |
| Momento *(bêta)* | Plateformes, niveaux courts et difficiles. | `MOMENTO.g3a` |
| DCGE *(bêta)* | Dumb Clicker Goto Edition : appuyer sur SHIFT, beaucoup. | `DCGE.g3a` |
| ProtoMine *(bêta)* | Creuser vers la droite pour échapper à l'écran, et miner de l'or. | `ProtoMin.g3a` |

*Bêta* : porté sur la CG100 mais jamais joué dessus par les auteurs. Sur une **875**, l'application officielle
désactive toutes les apps, car aucune n'avait été testée sur l'ancien écran. Testé ici sur une 875 en 02.20 :
**CG100+ et DOOM marchent**. Les autres sont à tes risques : si une app plante, appuie sur **RESET** au dos de la
calculatrice. Elle redémarre normalement, et il suffit de supprimer l'app.

Les autres add-ins `.g3a` faits pour la fx-CG100 / Graph Math+ (par exemple sur
[Planète Casio](https://www.planet-casio.com/Fr/)) s'installent de la même façon. Ceux faits pour l'ancienne
Graph 90+E / fx-CG50 ne marchent pas forcément.

**Récupérer les fichiers des apps.** Après l'étape 2 de « L'utiliser » (`payload-from-release.py`), les apps sont
compressées dans `payload/`. Pour en sortir une, par exemple CG100+ :
```sh
zstd -d payload/CGOS.g3a.zst -o CGOS.g3a
```
Puis copie-la sur la calculatrice avec `casio` ou Casio Drop (voir plus bas). La place est limitée (environ
4,5 Mo) : toutes les apps ne tiennent pas en même temps.

## Le Game Boy avec Prizoop

Prizoop est un émulateur Game Boy / Game Boy Color de Tim Williamson (licence MIT), porté sur la CG100 par
xamero. Il fait « semblant » d'être une Game Boy : il faut lui donner des **jeux** (des fichiers **ROM**, `.gb`
ou `.gbc`), comme on met une cartouche dans la console.

1. **Récupérer Prizoop** (depuis ton `payload/`) **et le corriger**, sinon les jeux se figent
   ([pourquoi](PRIZOOP.md)) :
   ```sh
   zstd -d payload/Prizoop.g3a.zst -o Prizoop.g3a
   python3 -I tools/prizoop-fix.py Prizoop.g3a Prizoop-corrige.g3a
   mv Prizoop-corrige.g3a Prizoop.g3a
   ```
2. **Trouver un jeu légal** : des jeux « homebrew » gratuits et libres (beaucoup sur itch.io, en cherchant
   « Game Boy homebrew »), ou une copie de tes propres cartouches. **Copier sa cartouche** se fait avec un lecteur de cartouches USB
   (GBxCart RW, Epilogue GB Operator, Joey Jr…), qui crée le fichier depuis ta cartouche. Même si tu as la
   cartouche, télécharger le jeu sur internet n'est pas légal (en France et dans l'UE). Si le jeu est dans un `.zip`, décompresse-le pour garder le `.gb` ou `.gbc`.
3. **Le nom du jeu doit être court et simple**, sinon Prizoop peut le montrer dans sa liste mais **refuser de
   l'ouvrir** (constaté sur la 875 avec un nom de 42 caractères) :
   - **8 caractères maximum** avant l'extension ;
   - seulement des **lettres minuscules et des chiffres** : pas d'espaces, de parenthèses, de crochets, de
     points, d'accents ni de tirets ;
   - l'extension reste `.gb` ou `.gbc` (`.nes` pour NESizm).

   | ✔ Bon nom | ✘ Mauvais nom |
   |---|---|
   | `mariodx.gbc` | `Super Mario Bros. Deluxe (USA, Europe).gbc` |
   | `mk4.gbc` | `Mortal Kombat 4 (USA, Europe) (SGB Enhanced).gbc` |
   | `ucity.gbc` | `µCity v1.3.gbc` |

   Pour renommer : dans Dolphin, sélectionne le fichier et appuie sur **F2**. Casio Drop le fait tout seul.
4. **Copier Prizoop et le jeu à la racine de la calculatrice** : tape `casio`, branche la calculatrice en
   Flash USB, et glisse `Prizoop.g3a` et ton jeu dans la fenêtre de l'explorateur qui s'ouvre (ou dans
   Casio Drop). Puis `casio eject` avant de débrancher. Prizoop cherche les jeux (`.gb`, `.gbc`, `.gbz`) à la
   racine : ne les mets pas dans un sous-dossier.
5. **Jouer** : débranche, HOME, puis TOOLS, puis **Prizoop**, et choisis le jeu dans sa liste. Le jeu
   n'apparaît pas dans le menu TOOLS lui-même : c'est Prizoop qui le liste.

Pour quitter un jeu, appuie sur **HOME** : c'est là que la sauvegarde est enregistrée.

Sans la correction, presque tous les jeux finissent par se figer. Avec elle, Zelda: Link's Awakening DX ne se fige
plus sur la 875 en 02.20. Super Mario Bros. Deluxe, qui plantait après le premier tuyau, n'a pas encore été réessayé.
Si un jeu se fige ou s'affiche mal : RESET au dos, et ouvre une issue ici. NESizm (la NES) s'installe de la même façon, avec des jeux `.nes`.

## Installer les outils Linux

Ces outils servent à **copier des jeux et des apps** sur la calculatrice (mode Flash USB). Ils ne touchent pas à
l'OS et ne font pas le jailbreak : ils marchent aussi sur une calculatrice déjà jailbreakée avec l'application
officielle.

**Linux seulement.** `install.sh` et `casio` sont des scripts **shell** (fichiers `.sh`,
lancés par `bash`) : c'est le langage de commandes du terminal Linux. Ils ne marchent que sous Linux, parce
qu'ils utilisent des choses propres à Linux : `/sys/block` pour reconnaître la calculatrice et régler la taille
des transferts, `mount` pour l'ouvrir, `pkexec`/`sudo` pour les droits administrateur, `~/.bashrc` pour la
commande `casio`. Ils ne marchent pas sous Windows ni sous macOS. Sous Windows, ils ne sont de toute façon pas
nécessaires : Windows ouvre la calculatrice tout seul, et l'application officielle copie le menu et les apps.

**Pourquoi ils existent.** Sur certains PC Linux, la calculatrice branchée en Flash USB ne s'ouvre pas toute seule
(« not a mountable filesystem »), puis se déconnecte au bout d'environ 30 secondes. La cause : son stockage
renvoie des erreurs quand Linux lui envoie de gros morceaux de données d'un coup (jusqu'à 120 Ko). La toute
première lecture échoue, Linux en conclut qu'il n'y a « pas de système de fichiers » et abandonne.

**Comment ils règlent ça.** Dès que la calculatrice apparaît, ils demandent à Linux de lui parler en petits
morceaux (16 Ko, réglage `max_sectors_kb`, seulement pour elle et seulement tant qu'elle est branchée), puis ils
la montent eux-mêmes tout de suite, avant qu'elle ne se déconnecte. Pour copier, ils relisent chaque fichier
depuis la calculatrice et le comparent à l'original, puis la démontent proprement. Le mot de passe est demandé
parce que monter un disque demande les droits administrateur.

**Installer** (depuis le dossier du projet, sans être administrateur) :
```sh
./install.sh
```
Le script :
1. copie la commande `casio` dans `~/.local/bin` ;
2. copie Casio Drop dans `~/.local/share/casio-unlocked` et l'ajoute au menu des applications ;
3. ajoute `~/.local/bin` aux dossiers où le terminal cherche les commandes (une ligne marquée à la fin de
   `~/.bashrc`, et de `~/.zshrc` s'il existe) ;
4. vérifie ce qui manque (`sudo`, `pkexec`, `python3`, et `python-gobject` pour Casio Drop).

Ouvre ensuite un **nouveau** terminal. Pour tout enlever : `./install.sh --uninstall`.

Testé sur la vraie calculatrice : la méthode (montage immédiat en petits transferts), d'abord avec un premier
script qui a copié et vérifié le menu, CG100+, DOOM et Prizoop, puis avec la commande `casio`, qui a servi à
installer le menu 0.5.14. La dernière version de Casio Drop n'a pas encore été essayée calculatrice branchée ;
`install.sh` a été testé dans un dossier personnel de test.

**Utiliser :**
- `casio` : tape ton mot de passe, branche la calculatrice en **Flash USB** ; elle est montée dans `/mnt/casio`
  et le dossier s'ouvre. Glisse tes fichiers dedans.
- `casio eject` : **avant de débrancher**. Attends « Tu peux débrancher ».
- `casio list` : ce qu'il y a sur la calculatrice. `casio aide` : l'aide.
- **Casio Drop** (menu des applications) : glisse tes fichiers dans la fenêtre, clique sur « Copier sur la
  calculatrice », tape ton mot de passe, branche la calculatrice. Les jeux reçoivent un nom court
  (`Mon Super Jeu (Europe).gbc` devient `monsuper.gbc`), car les émulateurs préfèrent des noms simples.

Les jeux pour les émulateurs (Prizoop pour la Game Boy, NESizm pour la NES) ne sont pas fournis : utilise
seulement des jeux que tu as le droit d'avoir (jeux libres « homebrew », copies de tes propres cartouches).

## Attention

- Tu fais ça à tes risques. Un jailbreak raté peut obliger à réinstaller l'OS avec l'outil officiel de CASIO
  (Windows ou Mac) : sur l'écran « OS ERROR », appuyer sur RESET au dos, puis lancer la mise à jour de CASIO.
- Pendant l'écriture (environ 3 minutes), ne débranche pas le câble.
- Pour un examen, c'est à toi de remettre l'OS d'origine avant.
- Les apps sont désactivées par défaut sur la 875 dans l'application, comme dans l'officielle.
- La case « Storage unlock » de la 0.5.14 (stockage de 15 Mo, expérimental) ne concerne que la 876 : elle n'est
  pas proposée pour la 875.

## Pour les développeurs

Ce que ce fork change, en bref : `src/payload.rs` (le kit `M875Os220`, la règle 875 + 02.20.2202 et deux images
dérivées d'un patch de 18 octets), `src/job.rs` et `src/ui.rs` (pour distinguer les deux kits 875),
`src/selftest.rs` (les nouveaux tests), `tools/pack-payload.sh`, et les nouveaux outils dans `tools/`. Le reste
est celui du projet d'origine : voir son
[README](https://github.com/PointOfPressure/casio-unlocked/blob/main/README.md) et `AGENTS.md`.

## Crédits (du projet d'origine)

This would not exist without [Planète Casio](https://www.planet-casio.com/Fr/).

- [gint](https://git.planet-casio.com/Lephenixnoir/gint) and the [fxSDK](https://git.planet-casio.com/Lephenixnoir/fxsdk) by Lephenixnoir.
- [CGDoom](https://www.planet-casio.com/Fr/forums/topic16905-1-cgdoom-10-doom-finalement-porte-sur-graph-90e.html) by MPoupe and Lephenixnoir, from id Software's DOOM.
- [Duet](https://www.planet-casio.com/Fr/programmes/programme4173-1-duet-yatis-lephe-jeux-add-ins.html) by Yatis and Lephenixnoir.
- [Maverick Bird](https://www.planet-casio.com/Fr/programmes/programme4268-1-maverick-bird-lephenixnoir-jeux-add-ins.html) by Lephenixnoir, after Terry Cavanagh.
- [Momento](https://www.planet-casio.com/Fr/programmes/programme4154-1-momento-kikoodx-jeux-actionsport.html), [Dumb Clicker Goto Edition](https://www.planet-casio.com/Fr/programmes/programme4137-1-dumb-clicker-goto-edition-kikoodx-jeux-add-ins.html) and [ProtoMine](https://www.planet-casio.com/Fr/programmes/programme4157-1-protomine-kikoodx-jeux-add-ins.html) by KikooDX.
- Bad Apple!! by ZUN and Alstroemeria Records, video by Anira.
- [NESizm](https://github.com/tswilliamson/nesizm) and [Prizoop](https://github.com/tswilliamson/prizoop) by Tim Williamson (MIT), CG100 ports by xamero.
- [Abyss](https://github.com/TheoPetreanu/abyss-cg100) by ~TanksForDying (GPL-2.0-or-later), after Krillion. ABYSS.DAT is CC BY-SA 4.0, with word frequencies from [wordfreq](https://github.com/rspeer/wordfreq) by Robyn Speer and words from [SCOWL](http://wordlist.aspell.net/).

The other CG100 ports, CG100+, Pips and the Bad Apple player are by Casio Unlocked. The originals and their authors are on
Planète Casio.

## Licence

LGPL-3.0-or-later : voir `LICENSE` (GNU Lesser General Public License v3) et `COPYING` (la GNU General Public
License v3 sur laquelle elle s'appuie). Les fichiers de CASIO et les apps (`payload/`) ne sont pas couverts par
cette licence et ne sont pas dans ce dépôt.

Sans lien avec CASIO. Projet d'origine : [PointOfPressure/casio-unlocked](https://github.com/PointOfPressure/casio-unlocked).
