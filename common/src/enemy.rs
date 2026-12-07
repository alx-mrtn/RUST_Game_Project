use crate::map::{Map, TILE};
use crate::player::{Player, RADIUS as PLAYER_RADIUS};
use macroquad::prelude::*;

const ENEMY_COUNT: usize = 5;
pub const RADIUS: f32 = 12.0;
const COLLISION_MARGIN: f32 = 2.0;
const VISION_LENGTH: f32 = 200.0;
const VISION_HALF_ANGLE: f32 = std::f32::consts::PI / 6.0;
const VISION_SEGMENTS: usize = 32;

struct Enemy {
    pos: Vec2,
    direction: Vec2,
}

impl Enemy {
    fn new(pos: Vec2, safe_position: Vec2) -> Self {
        let mut enemy = Self {
            pos,
            direction: Vec2::ZERO,
        };
        loop {
            let angle = rand::gen_range(0.0, std::f32::consts::TAU);
            enemy.direction = vec2(angle.cos(), angle.sin());
            if !enemy.sees_position(safe_position) {
                return enemy;
            }
        }
    }

    fn touches_player(&self, player: &Player) -> bool {
        let collision_distance = RADIUS + PLAYER_RADIUS - COLLISION_MARGIN;
        (self.pos - player.pos).length_squared() <= collision_distance * collision_distance
    }

    fn sees_player(&self, player: &Player) -> bool {
        self.sees_position(player.pos)
    }

    fn sees_position(&self, position: Vec2) -> bool {
        let offset = position - self.pos;
        let distance_squared = offset.length_squared();
        if distance_squared > VISION_LENGTH * VISION_LENGTH || distance_squared == 0.0 {
            return false;
        }

        self.direction.dot(offset) >= VISION_HALF_ANGLE.cos() * distance_squared.sqrt()
    }

    fn draw(&self) {
        draw_circle(self.pos.x, self.pos.y, RADIUS, RED);
    }

    fn draw_vision(&self) {
        let start_angle = self.direction.y.atan2(self.direction.x) - VISION_HALF_ANGLE;
        let angle_step = VISION_HALF_ANGLE * 2.0 / VISION_SEGMENTS as f32;
        let mut previous_point =
            self.pos + vec2(start_angle.cos(), start_angle.sin()) * VISION_LENGTH;
        let color = Color::from_rgba(255, 70, 70, 100);

        for segment in 1..=VISION_SEGMENTS {
            let angle = start_angle + angle_step * segment as f32;
            let next_point = self.pos + vec2(angle.cos(), angle.sin()) * VISION_LENGTH;
            draw_triangle(self.pos, previous_point, next_point, color);
            previous_point = next_point;
        }
    }
}

pub struct Enemies {
    enemies: Vec<Enemy>,
}

impl Enemies {
    pub fn new(map: &Map, player_start: Vec2) -> Self {
        Self {
            enemies: create_enemies(map, player_start, &[]),
        }
    }

    pub fn regenerate(&mut self, map: &Map, player_start: Vec2) {
        let previous_positions: Vec<Vec2> = self.enemies.iter().map(|enemy| enemy.pos).collect();
        self.enemies = create_enemies(map, player_start, &previous_positions);
    }

    pub fn detects_player(&self, player: &Player) -> bool {
        self.enemies
            .iter()
            .any(|enemy| enemy.touches_player(player) || enemy.sees_player(player))
    }

    pub fn draw(&self) {
        for enemy in &self.enemies {
            enemy.draw_vision();
        }
        for enemy in &self.enemies {
            enemy.draw();
        }
    }
}

fn create_enemies(map: &Map, player_start: Vec2, previous_positions: &[Vec2]) -> Vec<Enemy> {
    let min_distance_squared = (RADIUS * 2.0).powi(2);
    let cols = (screen_width() / TILE) as i32;
    let rows = (screen_height() / TILE) as i32;
    let mut candidates = Vec::new();

    for row in 0..rows {
        for col in 0..cols {
            let position = vec2((col as f32 + 0.5) * TILE, (row as f32 + 0.5) * TILE);
            if !map.hits_circle(position, RADIUS)
                && (position - player_start).length_squared() > min_distance_squared
                && !previous_positions.contains(&position)
            {
                candidates.push(position);
            }
        }
    }

    let mut enemies = Vec::with_capacity(ENEMY_COUNT);
    for _ in 0..ENEMY_COUNT {
        let available: Vec<usize> = candidates
            .iter()
            .enumerate()
            .filter_map(|(index, position)| {
                enemies
                    .iter()
                    .all(|enemy: &Enemy| {
                        (enemy.pos - *position).length_squared() >= min_distance_squared
                    })
                    .then_some(index)
            })
            .collect();

        assert!(
            !available.is_empty(),
            "Impossible de placer tous les ennemis sur cette carte."
        );
        let choice = rand::gen_range(0, available.len() as i32) as usize;
        let position = candidates.swap_remove(available[choice]);
        enemies.push(Enemy::new(position, player_start));
    }

    enemies
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn vision_is_limited_by_angle_and_distance() {
        let enemy = Enemy {
            pos: Vec2::ZERO,
            direction: vec2(1.0, 0.0),
        };

        assert!(enemy.sees_position(vec2(100.0, 0.0)));
        assert!(!enemy.sees_position(vec2(100.0, 100.0)));
        assert!(!enemy.sees_position(vec2(VISION_LENGTH + 1.0, 0.0)));
    }

    #[test]
    fn player_is_detected_by_vision_or_contact() {
        let enemies = Enemies {
            enemies: vec![Enemy {
                pos: Vec2::ZERO,
                direction: vec2(1.0, 0.0),
            }],
        };

        assert!(enemies.detects_player(&Player::new(vec2(100.0, 0.0))));
        assert!(enemies.detects_player(&Player::new(vec2(-10.0, 0.0))));
        assert!(!enemies.detects_player(&Player::new(vec2(-100.0, 0.0))));
    }
}
