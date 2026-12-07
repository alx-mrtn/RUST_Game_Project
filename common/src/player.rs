use crate::map::Map;
use macroquad::prelude::*;

const WALKING_SPEED: f32 = 3.0;
const SPRINTING_SPEED: f32 = 5.0;
pub const RADIUS: f32 = 12.0;

pub struct Player {
    pub pos: Vec2,
}

impl Player {
    pub fn new(pos: Vec2) -> Self {
        Self { pos }
    }

    pub fn update(&mut self, map: &Map) {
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
        let delta = dir.normalize_or_zero() * speed;

        // Collisions : X puis Y séparément => on glisse le long des murs
        let try_x = vec2(self.pos.x + delta.x, self.pos.y);
        if !map.hits_circle(try_x, RADIUS) {
            self.pos.x = try_x.x;
        }
        let try_y = vec2(self.pos.x, self.pos.y + delta.y);
        if !map.hits_circle(try_y, RADIUS) {
            self.pos.y = try_y.y;
        }

        // Rester dans la fenêtre
        self.pos.x = self.pos.x.clamp(RADIUS, screen_width() - RADIUS);
        self.pos.y = self.pos.y.clamp(RADIUS, screen_height() - RADIUS);
    }

    pub fn draw(&self) {
        draw_circle(self.pos.x, self.pos.y, RADIUS, BLUE);
    }
}
