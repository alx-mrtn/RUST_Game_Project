use crate::map::{Map, TILE};
use crate::player::{Player, RADIUS as PLAYER_RADIUS};
use macroquad::prelude::*;

const ENEMY_COUNT: usize = 5;
pub const RADIUS: f32 = 12.0;
const COLLISION_MARGIN: f32 = 2.0;

struct Enemy {
    pos: Vec2,
}

impl Enemy {
    fn new(pos: Vec2) -> Self {
        Self { pos }
    }

    fn touches_player(&self, player: &Player) -> bool {
        let collision_distance = RADIUS + PLAYER_RADIUS - COLLISION_MARGIN;
        (self.pos - player.pos).length_squared() <= collision_distance * collision_distance
    }

    fn draw(&self) {
        draw_circle(self.pos.x, self.pos.y, RADIUS, RED);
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

    pub fn touches_player(&self, player: &Player) -> bool {
        self.enemies
            .iter()
            .any(|enemy| enemy.touches_player(player))
    }

    pub fn draw(&self) {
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
        enemies.push(Enemy::new(position));
    }

    enemies
}
