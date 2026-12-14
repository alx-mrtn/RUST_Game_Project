use crate::map::Map;
use crate::weapon::{Shot, Weapon};
use macroquad::prelude::*;

const WALKING_SPEED: f32 = 180.0;
const SPRINTING_SPEED: f32 = 300.0;
pub const RADIUS: f32 = 12.0;

pub struct Player {
    pub pos: Vec2,
    pub aim: Vec2, // direction visée (vecteur unitaire)
    pub weapon: Weapon,
}

impl Player {
    pub fn new(pos: Vec2) -> Self {
        Self {
            pos,
            aim: vec2(1.0, 0.0),
            weapon: Weapon::new(),
        }
    }

    pub fn update(&mut self, map: &Map, delta_time: f32) {
        // Direction demandée
        let mut dir = Vec2::ZERO;
        if is_key_down(KeyCode::D) {
            dir.x += 1.0;
        }
        if is_key_down(KeyCode::A) || is_key_down(KeyCode::Q) {
            dir.x -= 1.0;
        }
        if is_key_down(KeyCode::S) {
            dir.y += 1.0;
        }
        if is_key_down(KeyCode::W) || is_key_down(KeyCode::Z) {
            dir.y -= 1.0;
        }

        // Une seule vitesse, choisie selon Shift
        let speed = if is_key_down(KeyCode::LeftShift) {
            SPRINTING_SPEED
        } else {
            WALKING_SPEED
        };
        let delta = dir.normalize_or_zero() * speed * delta_time;

        // Collisions : X puis Y séparément => on glisse le long des murs
        let try_x = vec2(self.pos.x + delta.x, self.pos.y);
        if !map.hits_circle(try_x, RADIUS) {
            self.pos.x = try_x.x;
        }
        let try_y = vec2(self.pos.x, self.pos.y + delta.y);
        if !map.hits_circle(try_y, RADIUS) {
            self.pos.y = try_y.y;
        }
        // Plus de clamp sur la fenêtre : le bord de la carte est un mur (is_wall).
    }

    /// Tourne le joueur vers un point du monde (la souris).
    pub fn aim_at(&mut self, target: Vec2) {
        let dir = (target - self.pos).normalize_or_zero();
        if dir != Vec2::ZERO {
            self.aim = dir;
        }
    }

    /// Recharge, cadence et effets de l'arme (à appeler à chaque frame).
    pub fn update_weapon(&mut self, dt: f32) {
        self.weapon.update(dt);
    }

    /// Tente de tirer dans la direction visée.
    pub fn fire(&mut self, map: &Map) -> Option<Shot> {
        self.weapon.try_fire(self.pos, self.aim, RADIUS, map)
    }

    pub fn draw(&self, map: &Map) {
        draw_circle(self.pos.x, self.pos.y, RADIUS, BLUE);
        self.weapon.draw(self.pos, self.aim, RADIUS, map);
    }
}
