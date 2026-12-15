# Infiltration - rapport de projet

Jeu 2D en vue du dessus, écrit en **Rust** avec la bibliothèque **macroquad**.

## 1. Objectif visé

Le projet est un jeu 2D (vue du dessus) où le joueur est un **agent infiltré dans un repère ennemi**.

- Le repère est rempli de **gardes**, qui peuvent être statiques ou dynamiques (certains tournent sur eux-mêmes, d'autres patrouillent).
- Chaque garde a un **champ de vision** (un cône). Si le joueur entre dedans, le garde lui tire dessus et le joueur **meurt**.
- Il y a évidemment des **obstacles** dans le repère (murs, caisses) qui servent de couverture.
- Le joueur se déplace avec **ZQSD** et vise avec la **souris**. Il peut **tirer**, avec un **laser** qui indique la direction de son arme.

Deux modes de jeu :

1. **Désamorcer la bombe** : rejoindre la bombe et la désamorcer avant l'explosion.
2. **Éliminer les gardes** : tuer tous les gardes.

Ce qu'il fallait trouver pour y arriver : la bibliothèque (macroquad), une façon de gérer les images (textures PNG) et une façon de générer la carte.

## 2. Lancer le jeu

Depuis le dossier `common/` :

```
cargo run
```

Le projet utilise l'édition Rust 2024 (version de Rust fixée à 1.90.0 dans `rust-toolchain.toml`) et `macroquad 0.4`.

## 3. Commandes

| Touche | Action |
|---|---|
| Z Q S D | se déplacer |
| Shift | sprinter |
| Souris | viser |
| Clic gauche | tirer (6 charges) |
| E (maintenu) | désamorcer la bombe |
| R | recommencer (nouvelle carte) |
| Echap | pause / retour |
| G | afficher la zone morte de la caméra (pour tester) |

## 4. Organisation du code

Tout est dans `common/src/` :

| Fichier | Rôle |
|---|---|
| `main.rs` | boucle du jeu et menus : un seul `match` sur l'état du jeu à chaque image |
| `map.rs` | la carte : génération des salles, murs, sols, caisses, bombe, point de départ, `raycast` |
| `player.rs` | le joueur : déplacement, collisions, visée |
| `enemy.rs` | les gardes : vision, patrouille, détection, mort |
| `weapon.rs` | l'arme : charges, tir, laser |
| `bomb.rs` | la bombe et son désamorçage |
| `game.rs` | une partie : relie la carte, le joueur, les gardes, la bombe et la caméra |
| `hud.rs` | tout l'affichage à l'écran : menus, HUD, écrans de fin, scores |
| `scores.rs` | le tableau des scores |

Les images sont dans `common/assets/` (sols, murs, caisse, bombe) et sont intégrées au programme au moment de la compilation (`include_bytes!`).

## 5. Étapes de réalisation

Les figures sont des captures d'écran de notre travail, sauf la figure 3 (le schéma des écrans), réalisé par IA générative.

### 5.1 La carte : de la liste de rectangles à une grille

Au départ, les obstacles étaient des rectangles (`Vec<Rect>`) et il fallait parcourir **tous** les rectangles pour vérifier si le joueur les touche.

Étape 1 : on balaie tous les rectangles pour vérifier si le joueur est en contact.
Étape 2 : on crée une **carte en tableau** (`Vec<Tile>`). Chaque case est un mur, un sol ou une caisse. On ne vérifie plus chaque rectangle : on regarde seulement les cases autour du joueur.

On est donc passé de `Vec<Rect>` à `Vec<Tile>`.

### 5.2 La génération des salles

On crée une carte **plus grande que l'écran** (100 x 100 cases de 32 pixels). Le principe :

- on remplit la carte entière de blocs (murs), puis on **creuse** pour faire les salles et les couloirs ;
- on place une première salle, puis les suivantes **collées** à une salle existante, à 1 à 3 cases de distance (pour qu'elles ne se touchent pas et qu'il n'y ait pas trop de couloirs) ;
- on relie les salles par des portes ou de petits couloirs, et on ajoute quelques liaisons en plus pour créer des **boucles** ;
- on pose des **caisses** dans les salles, uniquement là où toutes les cases voisines sont libres, pour ne jamais boucher un passage.

La carte a été texturée avec des images (sols, murs, caisses de style entrepôt souterrain). Les textures sont choisies **une seule fois** à la génération pour ne pas changer d'une image à l'autre.

![Carte texturée avec le HUD](docs/images/03_carte_texturee_hud.png)

*Figure 1 - Carte texturée avec le HUD (capture d'écran de notre jeu).*

### 5.3 La caméra avec zone morte

La carte est plus grande que l'écran, donc la caméra doit suivre le joueur. Mais pas exactement : on utilise une **zone morte**.

- Le carré rouge (visible avec la touche G) est la zone morte.
- Le joueur peut se déplacer librement dans ce rectangle. S'il pousse sur le bord, la caméra se déplace.
- La caméra est donc fixe par rapport au centre de la zone.
- Cas limite : en bout de carte, le joueur a le droit de sortir du rectangle rouge.

![Carte et zone morte de la caméra (carré rouge)](docs/images/01_carte_zone_morte.png)

*Figure 2 - La carte et la zone morte de la caméra, le carré rouge (capture d'écran de notre jeu).*

### 5.4 Le HUD et les menus

Comme la caméra ne bouge plus, on peut fixer le **HUD** par-dessus.

- Un **nom d'utilisateur** est demandé (avec `get_char_pressed()`) : il sert à sauvegarder le temps.
- Pour **centrer un texte**, on mesure sa longueur et on ajuste sa position.
- Quand on meurt, on met un **voile noir** pour assombrir la carte et prévenir que l'on est mort.

Les écrans fonctionnent comme une **machine à états** : à chaque image, un seul `match` regarde dans quel état on est et décide de ce qu'il faut mettre à jour et dessiner.

![Schéma des écrans du jeu](docs/images/08_schema_etats.svg)

*Figure 3 - Les écrans du jeu et le passage de l'un à l'autre (schéma réalisé par IA générative).*

Depuis l'écran de mort ou de victoire, la touche R relance directement une partie.

### 5.5 Les ennemis

Les gardes ont un champ de vision en forme de cône. Le cône s'arrête aux murs (on utilise `raycast` pour savoir jusqu'où il voit). Trois types :

- **Classique** : tourne sur lui-même, vision moyenne ;
- **Longue portée** : vision plus longue mais plus étroite ;
- **Patrouille** : se déplace entre des points et fait une pause à chacun.

Si le joueur entre dans un cône (ou touche un garde), la partie est perdue. Les gardes n'apparaissent jamais trop près de la bombe ni du point d'arrivée du joueur.

![Premier test des gardes avec leurs cônes de vision](docs/images/02_ennemis_premier_test.png)

*Figure 4 - Premier test des gardes avec leurs cônes de vision (capture d'écran de notre jeu).*

> **À compléter par mon collègue** : détail du type « Patrouille » (points de passage, pauses) et de la logique de détection qu'il a écrite.

### 5.6 La bombe (mode « Désamorcer »)

- Le but est de **maintenir une touche** (E) près de la bombe, 3 secondes. Le joueur est immobile pendant ce temps, donc exposé aux gardes.
- La bombe doit être **loin du début de partie** : dans `map.rs`, on la place au centre de la salle la plus éloignée de l'arrivée du joueur. On enlève les caisses de la salle pour avoir de l'espace.
- Un garde est placé près de la bombe : il faut chronométrer son passage.
- Un **compte à rebours de 150 secondes** tourne : si la bombe explose, c'est perdu.

![La bombe (bloc de 2 x 2 cases)](docs/images/04_bombe.png)

*Figure 5 - La bombe, un bloc de 2 x 2 cases (capture d'écran de notre jeu).*

### 5.7 L'arme

- **Visée** : on prend la position de la souris. Avec notre caméra, 1 pixel du monde = 1 pixel de l'écran, donc c'est simple : point visé = centre de la caméra + écart de la souris au centre de l'écran. Le personnage et le canon tournent vers ce point, et un **laser** va jusqu'au premier mur (grâce à `map.raycast`).
- **Tir** : au clic, le tir est **instantané** (« hitscan »), il n'y a pas de balle qui voyage. C'est plus simple, et ça évite les retards face à des ennemis en mouvement. Un éclair jaune montre l'effet du tir.
- **Charges** : le joueur a **6 charges** (affichées en bas à droite). Une charge revient toute seule toutes les 1,5 seconde, et il faut 0,25 seconde minimum entre deux tirs.

![Visée à la souris, laser, viseur et charges](docs/images/05_arme_laser_charges.png)

*Figure 6 - Visée à la souris, laser, viseur et charges (capture d'écran de notre jeu).*

### 5.8 Éliminer un ennemi

Pour éliminer un ennemi, il faut lui tirer dessus. On fait un **test de touche** par rapport à la distance détectée :

- on regarde, pour chaque garde, sa distance le long du tir et son écart par rapport à la ligne du tir (il est touché s'il est à moins de son rayon) ;
- le tir s'arrête au premier mur : on ne touche pas un garde derrière un mur ;
- un tir tue **au plus un garde**, le plus proche sur la ligne.

Quand un garde est éliminé, on marque l'endroit avec une **flaque de sang** irrégulière, pour une question de réalisme. En mode « Éliminer les gardes », la partie est gagnée quand il n'en reste plus.

![Tir sur un garde et flaque de sang](docs/images/06_tir_et_flaque.png)

*Figure 7 - Tir sur un garde et flaque de sang (capture d'écran de notre jeu).*

### 5.9 Le point d'arrivée (spawn)

En infiltration, on arrive souvent par des entrées cachées, aux bords, là où il y a peu de monde. Une fonction `place_start` (dans `map.rs`) :

- cherche la salle la plus éloignée du **centre de la base** ;
- place le joueur dans le coin de cette salle le plus à l'extérieur ;
- et aucun garde n'apparaît à moins de 350 pixels de ce point.

La bombe est ensuite placée dans la salle la plus éloignée de cette arrivée, donc de l'autre côté de la base.

### 5.10 Le tableau des scores

Un tableau des scores est accessible depuis le menu principal. Il garde les **10 meilleurs temps de victoire** pour chaque mode (désamorçage, élimination des gardes).

Les scores sont sauvegardés **en local** dans un fichier `scores.txt` (créé à l'endroit où on lance le jeu, donc dans `common/`). Il est réécrit à chaque nouveau score qui entre dans le classement. Chaque ordinateur a donc son propre classement. Une défaite n'enregistre rien.

![Écran des scores](docs/images/07_scores.png)

*Figure 8 - L'écran des scores (capture d'écran de notre jeu).*

## 6. Comment on a travaillé

- La carte (blocs, murs, sols, caisses) et les textures ont été réalisées avec l'aide de l'IA.
- Le code a été fait par étapes : on comprend la technique, puis on l'intègre dans le projet.
- Un collègue a travaillé sur les ennemis (vision, type « Patrouille ») sur une autre branche, puis les deux versions ont été fusionnées.

> **À compléter par mon collègue** : les parties qu'il a réalisées (ce qu'il a fait, comment, et ce qu'il a appris).

## 7. Idées pour la suite

- Le bruit des tirs, qui alerterait les gardes proches.
- Des gardes qui repèrent les cadavres ou les flaques.
- Une vraie porte d'entrée dessinée au point d'arrivée.
- D'autres niveaux ou d'autres types de gardes.

## 8. Liste des figures

| Figure | Contenu | Origine |
|---|---|---|
| 1 | Carte texturée avec le HUD | capture d'écran de notre jeu |
| 2 | La carte et la zone morte de la caméra | capture d'écran de notre jeu |
| 3 | Schéma des écrans du jeu | schéma réalisé par IA générative |
| 4 | Premier test des gardes et de leurs cônes de vision | capture d'écran de notre jeu |
| 5 | La bombe | capture d'écran de notre jeu |
| 6 | Visée, laser, viseur et charges | capture d'écran de notre jeu |
| 7 | Tir sur un garde et flaque de sang | capture d'écran de notre jeu |
| 8 | L'écran des scores | capture d'écran de notre jeu |
