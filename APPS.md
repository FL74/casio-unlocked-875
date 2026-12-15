# Les apps pour la calculatrice jailbreakée

Toutes les apps (add-ins `.g3a`) qu'on peut lancer depuis le menu du jailbreak : **HOME, puis TOOLS**.

**Les fichiers ne sont pas dans ce dépôt.** Les apps appartiennent à leurs auteurs. DOOM et la vidéo Bad Apple!!
sont protégés, CGDoom et Abyss sont sous licence GPL, et le projet d'origine ne publie pas non plus ces fichiers.
Elles sont toutes dans la version **officielle** de Casio Unlocked (son téléchargement Linux ou Windows), d'où
on les récupère comme ceci :

```sh
python3 -I tools/payload-from-release.py casio-unlocked-linux-x86_64/casio-unlocked   # une seule fois
zstd -d payload/Prizoop.g3a.zst -o Prizoop.g3a                                         # une app (ici Prizoop)
```

Puis, pour l'installer : tape `casio`, branche la calculatrice en **Flash USB**, glisse le ou les fichiers à la
**racine** de la calculatrice dans l'explorateur qui s'ouvre (ou dans Casio Drop), et tape `casio eject` avant de
débrancher. Voir le [README](README.md#installer-les-outils-linux).

**Place :** la calculatrice a environ **4,5 Mo** libres pour les apps : toutes ne tiennent pas en même temps.

**Sur une 875 (ancien écran)**, l'application officielle désactive les apps, car aucune n'avait été testée sur
cet écran. Testé sur une 875 en 02.20 : **CG100+** et **DOOM** marchent. Pour les autres, c'est à tes risques :
si une app plante ou s'affiche mal, appuie sur **RESET** au dos de la calculatrice (avec une pointe). Elle
redémarre normalement ; supprime l'app, et ouvre une issue ici pour le dire.

*Bêta* : portée sur la CG100 mais jamais jouée dessus par les auteurs du projet d'origine.

---

## Calculs

### CG100+ — `CGOS.g3a` (1,4 Mo)
L'OS de CASIO refait en app, avec en plus des **résultats exacts** (fractions, racines) et le détail des
étapes : Calcul, Équations, Graphes et plus. C'est l'app principale du jailbreak.
Par : Casio Unlocked. Testée sur la 875 en 02.20 : **marche**.

## Jeux

### DOOM — `CGDoom.g3a` + `DOOM1.WAD` (530 Ko)
L'épisode gratuit (shareware) du jeu de tir de 1993, en entier. Les deux fichiers sont nécessaires.
Par : id Software (DOOM) ; CGDoom par MPoupe et Lephenixnoir (GPL) ; portage CG100 : Casio Unlocked.
[Page sur Planète Casio](https://www.planet-casio.com/Fr/forums/topic16905-1-cgdoom-10-doom-finalement-porte-sur-graph-90e.html).
Testé sur la 875 en 02.20 : **marche**.

### Pips — `Pips.g3a` (280 Ko)
Un roguelike de dés : on marque des points avec des combinaisons, on collecte des charmes, et il faut battre
8 niveaux (« antes »).
Par : Casio Unlocked.

### Abyss — `Abyss.g3a` + `ABYSS.DAT` (1,6 Mo)
Un quiz où **la bonne réponse la plus rare gagne**, inspiré de Krillion. Le fichier `ABYSS.DAT` contient les
mots ; les deux fichiers sont nécessaires, et ils prennent beaucoup de place.
Par : ~TanksForDying (GPL-2.0-or-later), [source](https://github.com/TheoPetreanu/abyss-cg100) ; données
CC BY-SA 4.0 (wordfreq de Robyn Speer, SCOWL).

### Duet *(bêta)* — `Duet.g3a` (150 Ko)
Deux points tournent autour d'un cercle : il faut les faire passer entre des blocs qui tombent.
Par : Yatis et Lephenixnoir ; portage CG100 : Casio Unlocked.
[Page sur Planète Casio](https://www.planet-casio.com/Fr/programmes/programme4173-1-duet-yatis-lephe-jeux-add-ins.html).

### Maverick Bird *(bêta)* — `Maverick.g3a` (135 Ko)
Il faut voler entre les murs, à la Flappy Bird, avec une épreuve tous les 6 murs.
Par : Lephenixnoir, d'après Terry Cavanagh ; portage CG100 : Casio Unlocked.
[Page sur Planète Casio](https://www.planet-casio.com/Fr/programmes/programme4268-1-maverick-bird-lephenixnoir-jeux-add-ins.html).

### Momento *(bêta)* — `MOMENTO.g3a` (170 Ko)
Un jeu de plateformes aux niveaux courts et difficiles.
Par : KikooDX ; portage CG100 : Casio Unlocked.
[Page sur Planète Casio](https://www.planet-casio.com/Fr/programmes/programme4154-1-momento-kikoodx-jeux-actionsport.html).

### ProtoMine *(bêta)* — `ProtoMin.g3a` (105 Ko)
Il faut creuser vers la droite pour ne pas se faire rattraper par l'écran, et ramasser de l'or au passage.
Par : KikooDX ; portage CG100 : Casio Unlocked.
[Page sur Planète Casio](https://www.planet-casio.com/Fr/programmes/programme4157-1-protomine-kikoodx-jeux-add-ins.html).

### DCGE *(bêta)* — `DCGE.g3a` (100 Ko)
Dumb Clicker Goto Edition : un jeu « clicker » où on appuie sur SHIFT… beaucoup.
Par : KikooDX ; portage CG100 : Casio Unlocked.
[Page sur Planète Casio](https://www.planet-casio.com/Fr/programmes/programme4137-1-dumb-clicker-goto-edition-kikoodx-jeux-add-ins.html).

## Vidéo

### Bad Apple — `BadApple.g3a` + `BADAPPLE.BIN` (100 Ko)
Les 20 premières secondes de la célèbre vidéo animée Bad Apple!!, rejouées sur l'écran de la calculatrice.
Les deux fichiers sont nécessaires.
Par : ZUN et Alstroemeria Records (musique), Anira (vidéo) ; lecteur : Casio Unlocked.

## Émulateurs

Les jeux ne sont **pas** fournis : utilise seulement des jeux que tu as le droit d'avoir (jeux libres
« homebrew », copies de tes propres cartouches). Mets-les à la **racine** de la calculatrice avec un **nom court** :
**8 caractères maximum, seulement des minuscules et des chiffres**, puis `.gb`, `.gbc` ou `.nes`. Par exemple
`mariodx.gbc`, pas `Super Mario Bros. Deluxe (USA, Europe).gbc` : avec un nom long, Prizoop peut montrer le jeu
dans sa liste mais refuser de l'ouvrir. Casio Drop renomme tout seul ; sinon, F2 dans Dolphin. Pour copier tes
propres cartouches, utilise un lecteur de cartouches USB (voir le [README](README.md#le-game-boy-avec-prizoop)).

### Prizoop — `Prizoop.g3a` (265 Ko)
Émulateur **Game Boy et Game Boy Color** : il lit les jeux `.gb`, `.gbc` (et `.gbz`). Ouvre Prizoop, puis choisis
le jeu dans sa liste (le jeu n'apparaît pas dans TOOLS lui-même). Mode d'emploi complet : voir
[Le Game Boy avec Prizoop](README.md#le-game-boy-avec-prizoop).
Par : Tim Williamson (licence MIT), [source](https://github.com/tswilliamson/prizoop) ; portage CG100 : xamero.
**À corriger avant de l'installer** : la version officielle se fige en pleine partie dans presque tous les jeux.
`python3 -I tools/prizoop-fix.py Prizoop.g3a Prizoop-corrige.g3a` la répare : voir [PRIZOOP.md](PRIZOOP.md), qui
explique aussi ce qu'est un émulateur. Sur la 875 en 02.20 : **marche une fois corrigé** (essayé avec Zelda: Link's
Awakening DX).

### NESizm — `NESizm.g3a` (235 Ko)
Émulateur **NES** : il lit les jeux `.nes`, avec des noms courts. S'utilise comme Prizoop.
Par : Tim Williamson (licence MIT), [source](https://github.com/tswilliamson/nesizm) ; portage CG100 : xamero.

---

## D'autres add-ins

Les add-ins `.g3a` faits pour la **fx-CG100 / Graph Math+** s'installent de la même façon (par exemple sur
[Planète Casio](https://www.planet-casio.com/Fr/programmes/)). Ceux faits pour l'ancienne Graph 90+E / fx-CG50
ne marchent pas forcément : l'écran et l'OS ne sont pas les mêmes. Avant d'en installer un, vérifie qu'il vient
d'une source fiable.
