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

#### Détail du travail sur les gardes

Les gardes ont été construits **étape par étape**, en ajoutant une fonctionnalité à la fois :

1. **Garde statique** : un disque rouge immobile. Le contact avec le joueur provoque la défaite (test cercle contre cercle, sur les distances au carré pour éviter une racine carrée). Une petite marge (`COLLISION_MARGIN`) rend le contact moins sensible.
2. **Apparition aléatoire** : les gardes sont placés sur des cases libres tirées au hasard (`rand::gen_range`).
3. **Champ de vision** : d'abord un triangle, puis un cône. Le test « le joueur est dans le cône » utilise un **produit scalaire** comparé au cosinus du demi-angle (fonction `can_see_position`), ce qui évite un calcul d'arc cosinus.
4. **Vision et murs** : le cône est découpé en 32 segments, on lance un `raycast` pour chacun et on dessine les triangles avec `draw_triangle`. Le joueur n'est détecté que s'il est dans le cône **et** si `has_line_of_sight` confirme qu'aucun mur n'est entre eux.
5. **Rotation** : on récupère l'angle avec `atan2`, on lui ajoute la vitesse × `delta_time`, puis on reconvertit avec `cos` et `sin`. Le sens de rotation est tiré au hasard pour chaque garde.
6. **Répartition** : `create_enemies` liste les centres de cases libres, puis retire à chaque tirage les cases trop proches des gardes déjà placés (`SPAWN_DISTANCE`) ou du point de départ du joueur (`SPAWN_DISTANCE_FROM_PLAYER`). Un garde est aussi réorienté à sa création s'il voyait le joueur dès le départ.
7. **Garde longue portée** : vision plus longue et plus étroite, rotation deux fois plus lente, disque plus foncé. Les types sont gérés par une énumération `EnemyType` et des `match`.
8. **Équilibrage et tests** : réglage des distances et des vitesses, puis ajout de tests unitaires (`cargo test`) sur la rotation.

**Le garde « Patrouille »**

- Son circuit est une **boucle de 4 points** générés au hasard (`create_patrol_points`), séparés d'une distance minimale (`PATROL_POINT_DISTANCE`) et tous reliés entre eux.
- Entre deux points, le trajet suit le **plus court chemin** (`shortest_path` de `map.rs`). Les 4 trajets sont mis bout à bout (`patrol_route`) sans doublon aux jonctions.
- Le garde avance à vitesse constante (`PATROL_SPEED`) avec les collisions testées **axe par axe** : il longe les murs sans rester bloqué.
- Il se tourne progressivement vers sa direction de marche (`turn_towards`), par la rotation la plus courte et à vitesse limitée.
- Il **fait une pause** à chaque point (0,5 s, et 1,5 s aux 2e et 4e points) pour « regarder autour de lui ».
- Son cône est plus petit que celui des autres gardes. Si aucun circuit complet n'est trouvé, il reste immobile et ne bloque pas la partie.

**La logique de détection**

- `sees_player` : le joueur est dans le cône (produit scalaire et portée) **et** il y a une ligne de vue dégagée.
- `touches_player` : contact direct avec le garde.
- `detects_player` parcourt tous les gardes et renvoie `true` dès que l'un des deux tests réussit.

**Répartition des types** : `give_types_to_enemies` donne 30 % de gardes longue portée et 30 % de patrouilleurs, tirés au hasard. Le reste est classique.

**Affichage** : on dessine d'abord les flaques, puis les cônes, puis les disques, pour que les gardes restent visibles au-dessus des cônes transparents.

**Nouvelle partie** : `regenerate` recrée les gardes en excluant les positions de la partie précédente, pour que la disposition change réellement. `remaining` renvoie le nombre de gardes vivants, utilisé pour la condition de victoire.

**Tests unitaires**

- `turn_towards` pivote bien par le chemin le plus court.
- 30 % de 10 gardes donne bien 3 gardes.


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
- Le travail sur la génération de la map a été réalisé sur une autre branche.
- Le travail sur les ennemis (vision, type « Patrouille ») a été également réalisé sur une autre branche, puis les deux versions ont été fusionnées.

### Les parties réalisées sur les ennemis

Travail réalisé sur une autre branche, puis fusionné avec le reste du projet. Il porte sur tout le document `enemy.rs` : les trois types de gardes (classique, longue portée, patrouille), leur vision, leur déplacement et la détection du joueur. Le détail est en section 5.5.

**Comment :**

- Par **petites étapes**, en testant chacune avant de passer à la suivante : garde immobile, apparition aléatoire, cône, murs, rotation, espacement, nouveaux types.
- Chaque réglage (distances, vitesses, nombre de gardes) a été ajusté en jouant, car certains réglages rendaient le jeu injouable (contact trop sensible, gardes trop groupés, carte trop vide).
- Le comportement du garde patrouilleur s'appuie sur des fonctions de `map.rs` écrites par ailleurs (`raycast`, `has_line_of_sight`, `shortest_path`, `hits_circle`).

**Ce qu'on a appris :**

- À détecter un cône de vision avec un **produit scalaire**, sans trigonométrie inverse.
- À utiliser `delta_time` pour que les vitesses ne dépendent pas du nombre d'images par seconde.
- À faire tourner un garde par la **rotation la plus courte** sans erreur au passage de −π à π.
- À gérer les collisions **axe par axe** pour glisser le long des murs.
- À écrire des **tests unitaires** en Rust (`#[cfg(test)]`, `cargo test`).
- À utiliser les énumérations et `match` de Rust pour représenter les types de gardes.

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
