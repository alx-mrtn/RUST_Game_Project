// Tout ce qui compose UNE partie : carte, joueur, gardes, bombe, caméra, chrono.
// Regrouper ça dans une struct évite de répéter le "reset" à chaque endroit
// (touche R, bouton Jouer, bouton Recommencer...).
use crate::bomb::Bomb;
use crate::enemy::Enemies;
use crate::map::Map;
use crate::player::Player;
use macroquad::prelude::*;

// Zone morte : fraction de l'écran, de chaque côté du centre, où le joueur
// peut bouger SANS que la caméra bouge. 0.2 => il circule librement dans les
// 40 % centraux de l'écran ; la caméra ne réagit que s'il en sort.
const DEAD_ZONE: f32 = 0.2;

/// Temps (en secondes) avant que la bombe n'explose, en mode "Desamorcer la bombe".
const BOMB_COUNTDOWN: f32 = 150.0;

/// Mode de jeu choisi dans le menu.
#[derive(Clone, Copy, PartialEq)]
pub enum Mode {
    Defuse,
    Kill,
}

impl Mode {
    pub fn label(self) -> &'static str {
        match self {
            Mode::Defuse => "Desamorcer la bombe",
            Mode::Kill => "Eliminer les gardes",
        }
    }

    /// Titre de l'écran de victoire.
    pub fn win_title(self) -> &'static str {
        match self {
            Mode::Defuse => "BOMBE DESAMORCEE",
            Mode::Kill => "TOUS LES GARDES ELIMINES",
        }
    }

    pub fn toggle(self) -> Mode {
        match self {
            Mode::Defuse => Mode::Kill,
            Mode::Kill => Mode::Defuse,
        }
    }
}

/// Ce qui s'est passé pendant une frame de jeu.
#[derive(Clone, Copy, PartialEq)]
pub enum Event {
    None,
    Spotted,  // un garde a repéré le joueur
    Exploded, // le compte à rebours est arrivé à zéro
    Won,      // la bombe est désamorcée
}

pub struct Game {
    map: Map,
    player: Player,
    enemies: Enemies,
    bomb: Bomb,
    mode: Mode,
    cam: Vec2,        // centre de la caméra, en pixels monde
    pub elapsed: f32, // temps de la partie en cours
    time_left: f32,   // compte à rebours de la bombe
}

impl Game {
    pub fn new(mode: Mode) -> Self {
        let map = Map::new();
        let start = map.start_pos();
        let player = Player::new(start);
        let enemies = Enemies::new(&map, start);
        let bomb = Bomb::new(map.bomb_pos());
        Self {
            map,
            player,
            enemies,
            bomb,
            mode,
            cam: start,
            elapsed: 0.0,
            time_left: BOMB_COUNTDOWN,
        }
    }

    /// Nouvelle carte, nouveaux gardes, bombe réarmée, joueur et caméra replacés, chrono à zéro.
    pub fn reset(&mut self, mode: Mode) {
        self.mode = mode;
        self.map.regenerate();
        let start = self.map.start_pos();
        self.player = Player::new(start);
        self.enemies.regenerate(&self.map, start);
        self.bomb.reset(self.map.bomb_pos());
        self.cam = start;
        self.elapsed = 0.0;
        self.time_left = BOMB_COUNTDOWN;
    }

    /// Fait avancer le monde d'une frame et dit ce qui s'est passé.
    pub fn update(&mut self) -> Event {
        let delta_time = get_frame_time();

        // Pendant le désamorçage (E maintenu près de la bombe), le joueur est immobile :
        // c'est le risque du mode, il reste exposé aux gardes.
        let defusing = self.mode == Mode::Defuse && self.bomb.is_defusing(self.player.pos);
        if !defusing {
            self.player.update(&self.map, delta_time);
        }

        // Visée à la souris. Avec notre caméra, 1 pixel monde = 1 pixel écran : le point visé
        // est donc le centre de la caméra + l'écart de la souris au centre de l'écran.
        let (mouse_x, mouse_y) = mouse_position();
        let mouse_world = self.cam
            + vec2(
                mouse_x - screen_width() / 2.0,
                mouse_y - screen_height() / 2.0,
            );
        self.player.aim_at(mouse_world);

        // Arme : recharge, puis tir au clic gauche
        self.player.update_weapon(delta_time);
        if is_mouse_button_pressed(MouseButton::Left)
            && let Some(shot) = self.player.fire(&self.map)
        {
            // Le tir tue le premier garde sur sa ligne (s'il y en a un avant le mur)
            self.enemies.shoot(&shot);
        }

        self.elapsed += delta_time;
        self.enemies.update(delta_time, &self.map);
        if self.enemies.detects_player(&self.player, &self.map) {
            return Event::Spotted;
        }

        // Mode "Eliminer les gardes" : plus aucun garde vivant = victoire
        if self.mode == Mode::Kill && self.enemies.remaining() == 0 {
            return Event::Won;
        }

        if self.mode == Mode::Defuse {
            if self.bomb.update(self.player.pos, delta_time) {
                return Event::Won;
            }
            self.time_left -= delta_time;
            if self.time_left <= 0.0 {
                self.time_left = 0.0;
                return Event::Exploded;
            }
        }
        Event::None
    }

    /// Charges de l'arme et progression (0.0 à 1.0) vers la prochaine, pour le HUD.
    pub fn charges(&self) -> (u32, f32) {
        (
            self.player.weapon.charges(),
            self.player.weapon.recharge_progress(),
        )
    }

    /// Gardes encore vivants (None si le mode n'a pas d'objectif d'élimination).
    pub fn guards_left(&self) -> Option<usize> {
        (self.mode == Mode::Kill).then_some(self.enemies.remaining())
    }

    /// Temps restant avant l'explosion (None si le mode n'a pas de bombe).
    pub fn countdown(&self) -> Option<f32> {
        (self.mode == Mode::Defuse).then_some(self.time_left)
    }

    /// La caméra ne bouge que si le joueur sort de la zone morte,
    /// et seulement de la distance de dépassement.
    pub fn update_camera(&mut self) {
        let half = vec2(screen_width() * DEAD_ZONE, screen_height() * DEAD_ZONE);
        let d = self.player.pos - self.cam; // joueur par rapport au centre de la caméra

        if d.x > half.x {
            self.cam.x += d.x - half.x;
        } else if d.x < -half.x {
            self.cam.x += d.x + half.x;
        }
        if d.y > half.y {
            self.cam.y += d.y - half.y;
        } else if d.y < -half.y {
            self.cam.y += d.y + half.y;
        }

        // pas de vide hors de la carte
        let size = self.map.pixel_size();
        self.cam.x = clamp_axis(self.cam.x, screen_width(), size.x);
        self.cam.y = clamp_axis(self.cam.y, screen_height(), size.y);
    }

    /// Dessine le monde avec la caméra, puis repasse en coordonnées écran.
    pub fn draw_world(&self) {
        let view = Rect::new(
            self.cam.x - screen_width() / 2.0,
            self.cam.y - screen_height() / 2.0,
            screen_width(),
            screen_height(),
        );
        // Caméra construite à la main : on contrôle le sens de l'axe Y
        // (from_display_rect l'inversait ici, d'où les déplacements inversés).
        let camera = Camera2D {
            target: self.cam,
            zoom: vec2(2.0 / screen_width(), 2.0 / screen_height()),
            ..Default::default()
        };

        // Position de la souris dans le MONDE (utile pour le laser plus tard) :
        // let mouse_world = camera.screen_to_world(mouse_position().into());

        set_camera(&camera);
        self.map.draw(view);
        if self.mode == Mode::Defuse {
            self.bomb.draw(self.player.pos);
        }
        self.player.draw(&self.map);
        self.enemies.draw(&self.map);
        set_default_camera();
    }
}

/// Empêche la caméra de montrer le vide hors de la carte.
fn clamp_axis(v: f32, view: f32, map: f32) -> f32 {
    if map <= view {
        map / 2.0 // carte plus petite que l'écran : on la centre
    } else {
        v.clamp(view / 2.0, map - view / 2.0)
    }
}

/// Affiche (en coordonnées écran) le rectangle de la zone morte : outil de debug.
pub fn draw_dead_zone() {
    let w = screen_width() * DEAD_ZONE * 2.0;
    let h = screen_height() * DEAD_ZONE * 2.0;
    draw_rectangle_lines(
        (screen_width() - w) / 2.0,
        (screen_height() - h) / 2.0,
        w,
        h,
        2.0,
        RED,
    );
}
