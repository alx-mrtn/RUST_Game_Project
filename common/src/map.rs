use macroquad::prelude::*;

pub const TILE: f32 = 32.0; // taille d'une case en pixels (= taille des textures PNG)

// Taille de la carte, indépendante de la fenêtre
const MAP_COLS: i32 = 100;
const MAP_ROWS: i32 = 100;

// Génération
const ROOM_ATTEMPTS: usize = 400; // essais de placement (beaucoup échouent, c'est normal)
const MAX_ROOMS: usize = 16; // on s'arrête quand on a assez de salles
const MAX_GAP: i32 = 3; // épaisseur de mur max entre deux salles reliées = longueur max d'un couloir
const LOOP_CHANCE: f32 = 0.5; // chance de relier deux salles voisines en plus (crée des boucles)

// ---------------------------------------------------------------
// 1. La carte est une grille de cases : mur ou sol
// ---------------------------------------------------------------
#[derive(Clone, Copy, PartialEq)]
enum Tile {
    Wall,
    Floor,
    Crate, // caisse posée dans une salle : solide comme un mur
}

#[derive(Clone, Copy)]
struct Room {
    x: i32,
    y: i32,
    w: i32,
    h: i32,
}

type RoomCover = (i32, i32, i32, i32, (i32, i32));

impl Room {
    fn center(&self) -> (i32, i32) {
        (self.x + self.w / 2, self.y + self.h / 2)
    }

    // marge d'une case : deux salles ne doivent pas se toucher
    fn overlaps(&self, o: &Room) -> bool {
        self.x - 1 < o.x + o.w
            && self.x + self.w + 1 > o.x
            && self.y - 1 < o.y + o.h
            && self.y + self.h + 1 > o.y
    }
}

pub struct Map {
    cols: i32,
    rows: i32,
    tiles: Vec<Tile>, // cols * rows cases, rangées ligne par ligne
    rooms: Vec<Room>,
    start: Vec2,       // point d'arrivée du joueur (coin d'une salle à l'extrémité)
    bomb_pos: Vec2,    // centre (en pixels) de la bombe : un bloc de 2x2 cases
    variants: Vec<u8>, // numéro de texture (0, 1 ou 2) de chaque case
    textures: Textures,
}

impl Map {
    /// Génère une carte de taille fixe (MAP_COLS x MAP_ROWS).
    pub fn new() -> Self {
        let mut map = Self {
            cols: MAP_COLS,
            rows: MAP_ROWS,
            tiles: Vec::new(),
            rooms: Vec::new(),
            start: Vec2::ZERO,
            bomb_pos: Vec2::ZERO,
            variants: Vec::new(),
            textures: Textures::load(),
        };
        map.regenerate();
        map
    }

    // ---------------------------------------------------------------
    // 2. Génération : on fait POUSSER les salles les unes contre les autres
    // ---------------------------------------------------------------
    pub fn regenerate(&mut self) {
        self.tiles = vec![Tile::Wall; (self.cols * self.rows) as usize];
        self.rooms.clear();

        // Première salle : n'importe où
        loop {
            let first = self.random_size_room_at_random_place();
            if self.fits(&first) {
                self.carve_room(&first);
                self.rooms.push(first);
                break;
            }
        }

        // Les suivantes : collées à une salle existante, à 1-3 cases de distance
        for _ in 0..ROOM_ATTEMPTS {
            if self.rooms.len() >= MAX_ROOMS {
                break;
            }

            let parent = self.rooms[rand::gen_range(0, self.rooms.len())];
            let w = rand::gen_range(3, 9); // 3 à 8 cases de large
            let h = rand::gen_range(3, 6); // 3 à 5 cases de haut
            let gap = rand::gen_range(1, MAX_GAP + 1); // murs entre les deux salles

            // On choisit un côté du parent. Sur l'axe perpendiculaire, la nouvelle
            // salle est décalée au hasard mais garde au moins 1 case "en face" du parent :
            // c'est ce qui permet de percer une porte droite entre les deux.
            let (x, y) = match rand::gen_range(0, 4) {
                0 => (
                    parent.x + parent.w + gap,
                    rand::gen_range(parent.y - h + 1, parent.y + parent.h),
                ), // à droite
                1 => (
                    parent.x - gap - w,
                    rand::gen_range(parent.y - h + 1, parent.y + parent.h),
                ), // à gauche
                2 => (
                    rand::gen_range(parent.x - w + 1, parent.x + parent.w),
                    parent.y + parent.h + gap,
                ), // en dessous
                _ => (
                    rand::gen_range(parent.x - w + 1, parent.x + parent.w),
                    parent.y - gap - h,
                ), // au dessus
            };
            let room = Room { x, y, w, h };

            if !self.fits(&room) {
                continue;
            }
            // On vérifie qu'on SAIT relier la salle avant de la creuser,
            // sinon elle resterait isolée.
            let Some(link) = self.link_tiles(&parent, &room) else {
                continue;
            };

            self.carve_room(&room);
            for (lx, ly) in link {
                self.carve(lx, ly);
            }
            self.rooms.push(room);
        }

        // Boucles : on relie au hasard des salles déjà voisines
        for a in 0..self.rooms.len() {
            for b in (a + 1)..self.rooms.len() {
                if rand::gen_range(0.0, 1.0) < LOOP_CHANCE
                    && let Some(link) = self.link_tiles(&self.rooms[a], &self.rooms[b])
                {
                    for (lx, ly) in link {
                        self.carve(lx, ly);
                    }
                }
            }
        }

        self.add_cover();
        self.place_start();
        self.place_bomb_site();

        // Variante de texture de chaque case, tirée UNE seule fois ici :
        // elle ne change donc pas d'une frame à l'autre.
        self.variants = self
            .tiles
            .iter()
            .map(|t| match t {
                Tile::Wall => pick_variant(0.70, 0.86),
                _ => pick_variant(0.76, 0.92),
            })
            .collect();
    }

    /// Choisit où le joueur arrive : on s'infiltre par une entrée discrète, à l'extrémité
    /// de la base, pas au milieu. On prend la salle la plus éloignée du centre de gravité
    /// de toutes les salles, puis son coin le plus à l'extérieur.
    fn place_start(&mut self) {
        let n = self.rooms.len() as f32;
        let (mut gx, mut gy) = (0.0, 0.0);
        for r in &self.rooms {
            let (cx, cy) = r.center();
            gx += cx as f32 / n;
            gy += cy as f32 / n;
        }
        let dist2 = |x: i32, y: i32| (x as f32 - gx).powi(2) + (y as f32 - gy).powi(2);

        let entry = self
            .rooms
            .iter()
            .max_by(|a, b| {
                let (ax, ay) = a.center();
                let (bx, by) = b.center();
                dist2(ax, ay).total_cmp(&dist2(bx, by))
            })
            .copied()
            .unwrap_or(self.rooms[0]);

        // les 4 coins de la salle : on garde le plus loin du centre de la base
        let (x0, y0, x1, y1) = (entry.x, entry.y, entry.x + entry.w - 1, entry.y + entry.h - 1);
        let (cx, cy) = [(x0, y0), (x1, y0), (x0, y1), (x1, y1)]
            .into_iter()
            .max_by(|a, b| dist2(a.0, a.1).total_cmp(&dist2(b.0, b.1)))
            .unwrap();
        // un coin n'a jamais de caisse (add_cover exige 8 voisins libres), mais on s'en assure
        self.carve(cx, cy);
        self.start = vec2((cx as f32 + 0.5) * TILE, (cy as f32 + 0.5) * TILE);
    }

    /// Choisit l'emplacement de la bombe : un bloc de 2x2 cases au centre de la salle
    /// la plus éloignée du point de départ. Les caisses éventuelles y sont retirées.
    /// La bombe ne bloque pas le passage (on peut marcher dessus), donc elle ne peut
    /// jamais boucher une porte ni isoler une partie de la carte.
    fn place_bomb_site(&mut self) {
        // la salle la plus éloignée de l'entrée : la bombe est à l'autre bout de la base
        let (sx, sy) = (self.start.x / TILE, self.start.y / TILE);
        let far = self
            .rooms
            .iter()
            .max_by(|a, b| {
                let d = |r: &Room| {
                    let (cx, cy) = r.center();
                    (cx as f32 - sx).powi(2) + (cy as f32 - sy).powi(2)
                };
                d(a).total_cmp(&d(b))
            })
            .copied()
            .unwrap_or(self.rooms[0]);

        let (cx, cy) = far.center();
        for (dx, dy) in [(0, 0), (1, 0), (0, 1), (1, 1)] {
            self.carve(cx + dx, cy + dy); // sol libre (efface une éventuelle caisse)
        }
        // le bloc 2x2 couvre les cases cx..=cx+1 et cy..=cy+1 : son centre est à (cx+1, cy+1)
        self.bomb_pos = vec2((cx + 1) as f32 * TILE, (cy + 1) as f32 * TILE);
    }

    fn random_size_room_at_random_place(&self) -> Room {
        let w = rand::gen_range(10, 17); // tailles des rooms
        let h = rand::gen_range(3, 10);
        let x = rand::gen_range(1, self.cols - w - 1);
        let y = rand::gen_range(1, self.rows - h - 1);
        Room { x, y, w, h }
    }

    /// La salle tient dans la carte et ne touche aucune autre salle.
    fn fits(&self, r: &Room) -> bool {
        r.x >= 1
            && r.y >= 1
            && r.x + r.w <= self.cols - 1
            && r.y + r.h <= self.rows - 1
            && !self.rooms.iter().any(|o| o.overlaps(r))
    }

    /// Si les salles `a` et `b` sont voisines (1 à MAX_GAP murs entre elles) et
    /// se font face sur au moins une case, renvoie les cases du passage à creuser :
    /// une porte (1 case) ou un petit couloir (2-3 cases). Sinon `None`.
    fn link_tiles(&self, a: &Room, b: &Room) -> Option<Vec<(i32, i32)>> {
        // Côte à côte (l'une à gauche de l'autre)
        let (l, r) = if a.x < b.x { (a, b) } else { (b, a) };
        let gap = r.x - (l.x + l.w);
        let lo = a.y.max(b.y);
        let hi = (a.y + a.h).min(b.y + b.h);
        if (1..=MAX_GAP).contains(&gap) && lo < hi {
            let row = rand::gen_range(lo, hi);
            let tiles: Vec<(i32, i32)> = ((l.x + l.w)..r.x).map(|x| (x, row)).collect();
            if tiles.iter().all(|&(x, y)| self.is_wall(x, y)) {
                return Some(tiles);
            }
        }

        // L'une au-dessus de l'autre
        let (t, d) = if a.y < b.y { (a, b) } else { (b, a) };
        let gap = d.y - (t.y + t.h);
        let lo = a.x.max(b.x);
        let hi = (a.x + a.w).min(b.x + b.w);
        if (1..=MAX_GAP).contains(&gap) && lo < hi {
            let col = rand::gen_range(lo, hi);
            let tiles: Vec<(i32, i32)> = ((t.y + t.h)..d.y).map(|y| (col, y)).collect();
            if tiles.iter().all(|&(x, y)| self.is_wall(x, y)) {
                return Some(tiles);
            }
        }

        None
    }

    /// Ajoute des piliers/caisses dans les salles pour les "fermer" :
    /// des murs isolés qui cassent les lignes de vue et servent de couverture.
    /// Une case n'est transformée en mur que si ses 8 voisines sont du sol,
    /// donc on ne bloque jamais un passage et deux piliers ne se touchent pas.
    fn add_cover(&mut self) {
        let rooms: Vec<RoomCover> = self
            .rooms
            .iter()
            .map(|r| (r.x, r.y, r.w, r.h, r.center()))
            .collect();

        for (rx, ry, rw, rh, center) in rooms {
            for _ in 0..(rw * rh / 6) {
                // on reste à l'intérieur de la salle (marge d'une case)
                if rw < 3 || rh < 3 {
                    continue;
                }
                let x = rand::gen_range(rx + 1, rx + rw - 1);
                let y = rand::gen_range(ry + 1, ry + rh - 1);
                if (x, y) == center {
                    continue; // le centre reste libre (point de départ du joueur)
                }
                if self.all_neighbors_floor(x, y) {
                    let i = (y * self.cols + x) as usize;
                    self.tiles[i] = Tile::Crate;
                }
            }
        }
    }

    fn all_neighbors_floor(&self, x: i32, y: i32) -> bool {
        for dy in -1..=1 {
            for dx in -1..=1 {
                if self.is_wall(x + dx, y + dy) {
                    return false;
                }
            }
        }
        true
    }

    fn carve(&mut self, x: i32, y: i32) {
        let i = (y * self.cols + x) as usize;
        self.tiles[i] = Tile::Floor;
    }

    fn carve_room(&mut self, r: &Room) {
        for y in r.y..r.y + r.h {
            for x in r.x..r.x + r.w {
                self.carve(x, y);
            }
        }
    }

    // ---------------------------------------------------------------
    // 3. Requêtes sur la grille
    // ---------------------------------------------------------------

    /// Vrai si la case est solide (mur ou caisse). Hors de la carte, c'est un mur.
    fn is_wall(&self, x: i32, y: i32) -> bool {
        if x < 0 || y < 0 || x >= self.cols || y >= self.rows {
            return true;
        }
        self.tiles[(y * self.cols + x) as usize] != Tile::Floor
    }

    /// Centre (en pixels) de la bombe.
    pub fn bomb_pos(&self) -> Vec2 {
        self.bomb_pos
    }

    /// Taille totale de la carte en pixels (sert à borner la caméra).
    pub fn pixel_size(&self) -> Vec2 {
        vec2(self.cols as f32 * TILE, self.rows as f32 * TILE)
    }

    /// Point d'arrivée du joueur : un coin de salle à l'extrémité de la carte.
    pub fn start_pos(&self) -> Vec2 {
        self.start
    }

    /// Vrai si un cercle (centre + rayon) touche un mur.
    /// On ne teste QUE les cases que le cercle recouvre, pas toute la carte.
    pub fn hits_circle(&self, center: Vec2, radius: f32) -> bool {
        let min_x = ((center.x - radius) / TILE).floor() as i32;
        let max_x = ((center.x + radius) / TILE).floor() as i32;
        let min_y = ((center.y - radius) / TILE).floor() as i32;
        let max_y = ((center.y + radius) / TILE).floor() as i32;

        for ty in min_y..=max_y {
            for tx in min_x..=max_x {
                if self.is_wall(tx, ty) {
                    let tile = Rect::new(tx as f32 * TILE, ty as f32 * TILE, TILE, TILE);
                    if circle_hits_rect(center, radius, &tile) {
                        return true;
                    }
                }
            }
        }
        false
    }

    /// Retourne une position aléatoire qui accueille entièrement un cercle.
    pub fn random_walkable_position(&self, radius: f32) -> Option<Vec2> {
        for _ in 0..200 {
            let col = rand::gen_range(1, self.cols - 1);
            let row = rand::gen_range(1, self.rows - 1);
            let position = vec2((col as f32 + 0.5) * TILE, (row as f32 + 0.5) * TILE);
            if !self.hits_circle(position, radius) {
                return Some(position);
            }
        }
        None
    }

    /// Plus court chemin entre deux positions sur les cases de sol.
    pub fn shortest_path(&self, from: Vec2, to: Vec2) -> Option<Vec<Vec2>> {
        let start_col = (from.x / TILE).floor() as i32;
        let start_row = (from.y / TILE).floor() as i32;
        let goal_col = (to.x / TILE).floor() as i32;
        let goal_row = (to.y / TILE).floor() as i32;

        if self.is_wall(start_col, start_row) || self.is_wall(goal_col, goal_row) {
            return None;
        }

        let start = (start_col, start_row);
        let goal = (goal_col, goal_row);
        let mut queue = std::collections::VecDeque::from([start]);
        let mut previous = std::collections::HashMap::new();
        previous.insert(start, None);

        while let Some((col, row)) = queue.pop_front() {
            if (col, row) == goal {
                break;
            }

            for (next_col, next_row) in [
                (col + 1, row),
                (col - 1, row),
                (col, row + 1),
                (col, row - 1),
            ] {
                let next = (next_col, next_row);
                if previous.contains_key(&next) || self.is_wall(next_col, next_row) {
                    continue;
                }
                previous.insert(next, Some((col, row)));
                queue.push_back(next);
            }
        }

        if !previous.contains_key(&goal) {
            return None;
        }

        let mut tile_path = Vec::new();
        let mut current = goal;
        loop {
            tile_path.push(current);
            if current == start {
                break;
            }
            let next = previous.get(&current).and_then(|value| *value)?;
            current = next;
        }
        tile_path.reverse();

        Some(
            tile_path
                .into_iter()
                .map(|(col, row)| vec2((col as f32 + 0.5) * TILE, (row as f32 + 0.5) * TILE))
                .collect(),
        )
    }

    /// Lance un rayon dans la carte et renvoie le premier point bloqué,
    /// ou le point atteignant la longueur maximale si aucun mur n'est rencontré.
    pub fn raycast(&self, from: Vec2, direction: Vec2, max_distance: f32) -> Vec2 {
        let direction = direction.normalize_or_zero();
        if direction == Vec2::ZERO {
            return from;
        }

        let step = 2.0;
        let steps = (max_distance / step).ceil() as i32;
        for index in 1..=steps {
            let point = from + direction * (index as f32 * step).min(max_distance);
            let tile_x = (point.x / TILE).floor() as i32;
            let tile_y = (point.y / TILE).floor() as i32;
            if self.is_wall(tile_x, tile_y) {
                return point;
            }
        }

        from + direction * max_distance
    }

    /// Indique si deux positions sont visibles l'une depuis l'autre.
    pub fn has_line_of_sight(&self, from: Vec2, to: Vec2) -> bool {
        let offset = to - from;
        let distance = offset.length();
        if distance == 0.0 {
            return true;
        }

        let hit = self.raycast(from, offset / distance, distance);
        (hit - to).length_squared() <= 4.0
    }

    // ---------------------------------------------------------------
    // 4. Rendu : sol, murs et caisses, seulement dans la vue
    // ---------------------------------------------------------------
    /// `view` = zone du monde visible à l'écran (en pixels monde).
    pub fn draw(&self, view: Rect) {
        let x0 = (view.x / TILE).floor().max(0.0) as i32;
        let x1 = (((view.x + view.w) / TILE).ceil() as i32).min(self.cols);
        let y0 = (view.y / TILE).floor().max(0.0) as i32;
        let y1 = (((view.y + view.h) / TILE).ceil() as i32).min(self.rows);

        for y in y0..y1 {
            for x in x0..x1 {
                let i = (y * self.cols + x) as usize;
                let v = self.variants[i] as usize;
                let (px, py) = (x as f32 * TILE, y as f32 * TILE);

                match self.tiles[i] {
                    Tile::Wall => draw_texture(&self.textures.walls[v], px, py, WHITE),
                    Tile::Floor => draw_texture(&self.textures.floors[v], px, py, WHITE),
                    Tile::Crate => {
                        // la caisse est posée sur un sol normal
                        draw_texture(&self.textures.floors[0], px, py, WHITE);
                        draw_texture(&self.textures.crate_tex, px, py, WHITE);
                    }
                }
            }
        }
    }
}

/// Point du rectangle le plus proche du centre du cercle :
/// s'il est à moins d'un rayon, il y a collision.
fn circle_hits_rect(c: Vec2, radius: f32, r: &Rect) -> bool {
    let closest = vec2(c.x.clamp(r.x, r.x + r.w), c.y.clamp(r.y, r.y + r.h));
    (c - closest).length_squared() < radius * radius
}

/// Textures PNG, intégrées au programme à la compilation (include_bytes!) :
/// le jeu marche quel que soit le dossier d'où on le lance, et quand tu retouches
/// un PNG dans Aseprite, le prochain `cargo run` le reprend automatiquement.
struct Textures {
    floors: [Texture2D; 3],
    walls: [Texture2D; 3],
    crate_tex: Texture2D,
}

impl Textures {
    fn load() -> Self {
        Self {
            floors: [
                load_png(include_bytes!("../assets/floor_1.png")),
                load_png(include_bytes!("../assets/floor_2.png")),
                load_png(include_bytes!("../assets/floor_3.png")),
            ],
            walls: [
                load_png(include_bytes!("../assets/wall_1.png")),
                load_png(include_bytes!("../assets/wall_2.png")),
                load_png(include_bytes!("../assets/wall_3.png")),
            ],
            crate_tex: load_png(include_bytes!("../assets/crate.png")),
        }
    }
}

fn load_png(bytes: &[u8]) -> Texture2D {
    let tex = Texture2D::from_file_with_format(bytes, None);
    tex.set_filter(FilterMode::Nearest); // pixels nets, pas de flou
    tex
}

/// Tire une variante : 0 avec la probabilité `a`, 1 jusqu'à `b`, sinon 2.
/// La variante 0 est la plus courante, les autres sont plus rares (plus naturel).
fn pick_variant(a: f32, b: f32) -> u8 {
    let r = rand::gen_range(0.0, 1.0);
    if r < a {
        0
    } else if r < b {
        1
    } else {
        2
    }
}
