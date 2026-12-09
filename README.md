# Casio Unlocked pour la 875 en OS 02.20

> **Version modifiée, non officielle (fork), 9 décembre 2026**, de
> [PointOfPressure/casio-unlocked](https://github.com/PointOfPressure/casio-unlocked) 0.5.12, par FL74.
> Elle n'est ni faite ni vérifiée par les auteurs d'origine. Même licence : LGPL-3.0-or-later.

Casio Unlocked est l'application qui jailbreake la CASIO fx-CG100 / Graph Math+ : elle installe l'OS de CASIO avec
un menu d'add-ins (HOME, puis TOOLS), puis copie des apps et des jeux (CG100+, DOOM, émulateurs…). Le projet
d'origine est de l'équipe Casio Unlocked : tout le mérite du jailbreak leur revient.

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
- `tools/calc-drop.py` : une petite fenêtre où on glisse ses jeux (.gb, .gbc, .nes) et apps (.g3a).
- `tools/copy-to-calc.sh` : la même chose en ligne de commande (`--mount` / `--unmount` pour l'ouvrir à la main).

## Ce qui a été testé sur une vraie calculatrice

Une seule calculatrice : fx-CG100 / Graph Math+ modèle 875, OS 02.20.2202, sous Linux, le 8 décembre 2026.

- ✔ Essai à blanc (`dryrun`) : bonne image choisie, toutes les vérifications passent, rien n'est écrit.
- ✔ Jailbreak : écrit et validé par la calculatrice. L'OS démarre et calcule normalement.
- ✔ HOME puis TOOLS ouvre le menu des add-ins. CG100+ et DOOM fonctionnent.
- ✗ **Pas testé** : « Restore stock OS » (retour à l'OS d'origine) sur ce modèle, Windows, et toute autre 875
  en 02.20.

Si tu l'essaies sur ta calculatrice, ouvre une « issue » ici pour dire ce qui a marché ou pas.

## L'utiliser

Il n'y a pas de téléchargement prêt à l'emploi : l'application contient l'OS de CASIO, qui ne peut pas être
publié ici. Il faut la compiler, sous Linux :

1. Installer Rust (https://rustup.rs) et les bibliothèques de GPUI (xkbcommon, wayland, vulkan, fontconfig,
   freetype).
2. Télécharger la version Linux **officielle** de Casio Unlocked depuis le site de ses auteurs et la décompresser.
   Elle contient les fichiers de CASIO et les apps, que l'outil suivant récupère et vérifie :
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

## Attention

- Tu fais ça à tes risques. Un jailbreak raté peut obliger à réinstaller l'OS avec l'outil officiel de CASIO
  (Windows ou Mac) : sur l'écran « OS ERROR », appuyer sur RESET au dos, puis lancer la mise à jour de CASIO.
- Pendant l'écriture (environ 3 minutes), ne débranche pas le câble.
- Pour un examen, c'est à toi de remettre l'OS d'origine avant.
- Les apps sont désactivées par défaut sur la 875 dans l'application, comme dans l'officielle.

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
