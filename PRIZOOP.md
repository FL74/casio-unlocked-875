# Prizoop corrigé : l'émulateur Game Boy qui ne se fige plus

## C'est quoi, un émulateur ?

Prizoop **n'est pas un jeu**. C'est un **émulateur** : un programme qui imite une console, ici la **Game Boy** et la
**Game Boy Color**. Il refait en logiciel le processeur, l'écran et la mémoire de la console, pour que la calculatrice
lise ses jeux.

- **L'émulateur** (`Prizoop.g3a`), c'est la console.
- **La ROM** (`.gb` ou `.gbc`), c'est la cartouche. Aucune n'est fournie ici : utilise des jeux libres
  (« homebrew ») ou des copies de tes propres cartouches.

C'est pour ça que les jeux n'apparaissent pas dans le menu TOOLS : on ouvre Prizoop, puis on choisit le jeu dedans.

## Le problème

Avec le Prizoop fourni par Casio Unlocked (0.5.12 à 0.5.15), presque tous les jeux finissaient par se **figer** :
image bloquée, aucun message, la touche HOME ne répond plus, il faut faire RESET.

**La cause.** Prizoop dessine l'écran ligne par ligne, dans une zone de mémoire de 180 octets. Quand un jeu affiche
une « fenêtre » (un calque de la Game Boy) tout à droite de l'écran, il écrit jusqu'à 182 octets. Les 2 octets en
trop tombent sur le réglage voisin : le nombre d'images à sauter. Il devient énorme, donc Prizoop saute toutes les
images et ne lit plus HOME. Le jeu, lui, continue de tourner derrière.

## Ce que la correction change

1. **La zone est agrandie** (512 octets, avec de la marge) : c'est ce qui règle le blocage.
2. **Le jeu est chargé en entier dans la RAM** au lancement, au lieu d'être lu dans le stockage pendant la partie.
3. **Les noms de fichiers trop longs** ne font plus planter Prizoop : il refuse simplement d'ouvrir le jeu.
4. **Un écran d'erreur** s'affiche si un jeu déraille, au lieu d'une image figée sans explication.

## L'installer

Il faut Python 3 et le `Prizoop.g3a` officiel (voir [APPS.md](APPS.md)). Depuis le dossier du projet :

```sh
zstd -d payload/Prizoop.g3a.zst -o Prizoop.g3a
python3 -I tools/prizoop-fix.py Prizoop.g3a Prizoop-corrige.g3a
```

Copie ensuite `Prizoop-corrige.g3a` à la racine de la calculatrice **sous le nom `Prizoop.g3a`**, à la place de
l'ancien, puis `casio eject`. L'outil vérifie le fichier avant et après (SHA-256) et refuse tout autre fichier. Il ne
touche ni à l'OS ni au jailbreak.

Donne aux jeux un nom court, par exemple `zelda.gbc`. Pour quitter un jeu, appuie sur **HOME** : c'est là que la
sauvegarde est enregistrée. Avec RESET, elle est perdue.

## Ce qui a été testé (15 décembre 2026)

- ✔ **Sur une vraie calculatrice** (875, OS 02.20.2202) : Zelda: Link's Awakening DX, qui se figeait dans l'intro,
  ne se fige plus.
- ✔ **Sur une calculatrice simulée** (le vrai `Prizoop.g3a`) : l'ancien se fige toujours à la 221e image de Zelda ;
  le corrigé tient 2 400 images sur Zelda et sur Mortal Kombat 4. Sauvegarder, charger, quitter et reprendre marchent.
- ✗ **Pas testé** : la 876, les autres versions de l'OS, les fichiers `.gbz`, et Super Mario Bros. Deluxe, qui
  plantait après le premier tuyau avec l'ancienne version.

Un jeu se fige encore ? Ouvre une issue avec le nom du jeu, le moment où ça arrive et une photo de l'écran.

## Crédits

Prizoop : [Tim Williamson](https://github.com/tswilliamson/prizoop) (licence MIT), portage CG100 : xamero.
Correction : FL74, avec l'aide de Claude. Version modifiée non officielle : elle n'est ni faite ni vérifiée par eux.
