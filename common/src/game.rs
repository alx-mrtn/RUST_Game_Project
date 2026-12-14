// Tout ce qui compose UNE partie : carte, joueur, gardes, caméra, chrono.
// Regrouper ça dans une struct évite de répéter le "reset" à chaque endroit
// (touche R, bouton Jouer, bouton Recommencer...).
use crate::enemy::Enemies;
use crate::map::Map;
use crate::player::Player;
use macroquad::prelude::*;

// Zone morte : fraction de l'écran, de chaque côté du centre, où le joueur
// peut bouger SANS que la caméra bouge. 0.2 => il circule librement dans les
// 40 % centraux de l'écran ; la caméra ne réagit que s'il en sort.
const DEAD_ZONE: f32 = 0.2;

pub struct Game {
    map: Map,
    player: Player,
    enemies: Enemies,
    cam: Vec2, // centre de la caméra, en pixels monde
    pub elapsed: f32, // temps de la partie en cours
}

impl Game {
    pub fn new() -> Self {
        let map = Map::new();
        let start = map.start_pos();
        let player = Player::new(start);
        let enemies = Enemies::new(&map, start);
        Self { map, player, enemies, cam: start, elapsed: 0.0 }
    }

    /// Nouvelle carte, nouveaux gardes, joueur et caméra replacés, chrono à zéro.
    pub fn reset(&mut self) {
        self.map.regenerate();
        let start = self.map.start_pos();
        self.player = Player::new(start);
        self.enemies.regenerate(&self.map, start);
        self.cam = start;
        self.elapsed = 0.0;
    }

    /// Fait avancer le monde d'une frame. Renvoie `true` si un garde a repéré le joueur.
    pub fn update(&mut self) -> bool {
        self.player.update(&self.map);
        let delta_time = get_frame_time();
        self.elapsed += delta_time;
        self.enemies.update(delta_time, &self.map);
        self.enemies.detects_player(&self.player, &self.map)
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
        self.player.draw();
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
