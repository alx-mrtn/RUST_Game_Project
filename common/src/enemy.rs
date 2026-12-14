use crate::map::{Map, TILE};
use crate::player::{Player, RADIUS as PLAYER_RADIUS};
use macroquad::prelude::*;

const ENEMY_COUNT: usize = 10;
pub const RADIUS: f32 = 12.0;
const COLLISION_MARGIN: f32 = 2.0;
const VISION_LENGTH: f32 = 200.0;
const VISION_HALF_ANGLE: f32 = std::f32::consts::PI / 6.0;
const VISION_SEGMENTS: usize = 32;
const TURN_SPEED: f32 = 0.75;
const SPAWN_DISTANCE: f32 = 150.0;
const SPAWN_DISTANCE_FROM_PLAYER: f32 = 180.0;
const LONG_VISION_LENGTH: f32 = 400.0;
const LONG_VISION_HALF_ANGLE: f32 = std::f32::consts::PI / 18.0;
const BOMB_CLEARANCE: f32 = 100.0; // aucun garde n'apparaît à moins de ça de la bombe

#[derive(Clone, Copy, PartialEq)]
enum EnemyType {
    Classic,
    LongRange,
}

struct Enemy {
    pos: Vec2,
    direction: Vec2,
    turn_speed: f32,
    enemy_type: EnemyType,
}

impl Enemy {
    fn new(pos: Vec2, safe_position: Vec2) -> Self {
        let turn_direction = if rand::gen_range(0, 2) == 0 {
            -1.0
        } else {
            1.0
        };
        let mut enemy = Self {
            pos,
            direction: Vec2::ZERO,
            turn_speed: TURN_SPEED * turn_direction,
            enemy_type: EnemyType::Classic,
        };
        loop {
            let angle = rand::gen_range(0.0, std::f32::consts::TAU);
            enemy.direction = vec2(angle.cos(), angle.sin());
            if !enemy.sees_position(safe_position) {
                return enemy;
            }
        }
    }

    fn update(&mut self, delta_time: f32) {
        let angle = self.direction.y.atan2(self.direction.x) + self.rotation_speed() * delta_time;
        self.direction = vec2(angle.cos(), angle.sin());
    }

    fn rotation_speed(&self) -> f32 {
        match self.enemy_type {
            EnemyType::Classic => self.turn_speed,
            EnemyType::LongRange => self.turn_speed * 0.5,
        }
    }

    fn touches_player(&self, player: &Player) -> bool {
        let collision_distance = RADIUS + PLAYER_RADIUS - COLLISION_MARGIN;
        (self.pos - player.pos).length_squared() <= collision_distance * collision_distance
    }

    fn sees_player_with_map(&self, player: &Player, map: &Map) -> bool {
        self.sees_position(player.pos) && map.has_line_of_sight(self.pos, player.pos)
    }

    fn sees_position(&self, position: Vec2) -> bool {
        let offset = position - self.pos;
        let distance_squared = offset.length_squared();
        let vision_length = self.vision_length();
        if distance_squared > vision_length * vision_length || distance_squared == 0.0 {
            return false;
        }

        self.direction.dot(offset) >= self.vision_half_angle().cos() * distance_squared.sqrt()
    }

    fn vision_length(&self) -> f32 {
        match self.enemy_type {
            EnemyType::Classic => VISION_LENGTH,
            EnemyType::LongRange => LONG_VISION_LENGTH,
        }
    }

    fn vision_half_angle(&self) -> f32 {
        match self.enemy_type {
            EnemyType::Classic => VISION_HALF_ANGLE,
            EnemyType::LongRange => LONG_VISION_HALF_ANGLE,
        }
    }

    fn draw(&self) {
        let color = match self.enemy_type {
            EnemyType::Classic => RED,
            EnemyType::LongRange => Color::from_rgba(150, 0, 0, 255),
        };
        draw_circle(self.pos.x, self.pos.y, RADIUS, color);
    }

    fn draw_vision(&self, map: &Map) {
        let vision_length = self.vision_length();
        let vision_half_angle = self.vision_half_angle();
        let start_angle = self.direction.y.atan2(self.direction.x) - vision_half_angle;
        let angle_step = vision_half_angle * 2.0 / VISION_SEGMENTS as f32;
        let first_direction = vec2(start_angle.cos(), start_angle.sin());
        let mut previous_point = map.raycast(self.pos, first_direction, vision_length);
        let color = match self.enemy_type {
            EnemyType::Classic => Color::from_rgba(255, 70, 70, 100),
            EnemyType::LongRange => Color::from_rgba(150, 40, 40, 100),
        };

        for segment in 1..=VISION_SEGMENTS {
            let angle = start_angle + angle_step * segment as f32;
            let direction = vec2(angle.cos(), angle.sin());
            let next_point = map.raycast(self.pos, direction, vision_length);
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

    pub fn update(&mut self, delta_time: f32) {
        for enemy in &mut self.enemies {
            enemy.update(delta_time);
        }
    }

    pub fn regenerate(&mut self, map: &Map, player_start: Vec2) {
        let previous_positions: Vec<Vec2> = self.enemies.iter().map(|enemy| enemy.pos).collect();
        self.enemies = create_enemies(map, player_start, &previous_positions);
    }

    pub fn detects_player(&self, player: &Player, map: &Map) -> bool {
        self.enemies
            .iter()
            .any(|enemy| enemy.touches_player(player) || enemy.sees_player_with_map(player, map))
    }

    pub fn draw(&self, map: &Map) {
        for enemy in &self.enemies {
            enemy.draw_vision(map);
        }
        for enemy in &self.enemies {
            enemy.draw();
        }
    }
}

fn create_enemies(map: &Map, player_start: Vec2, previous_positions: &[Vec2]) -> Vec<Enemy> {
    let spawn_distance_squared = SPAWN_DISTANCE * SPAWN_DISTANCE;
    let player_distance_squared = SPAWN_DISTANCE_FROM_PLAYER * SPAWN_DISTANCE_FROM_PLAYER;
    let map_size = map.pixel_size();
    let cols = (map_size.x / TILE) as i32;
    let rows = (map_size.y / TILE) as i32;
    let bomb = map.bomb_pos();
    let bomb_clearance_squared = BOMB_CLEARANCE * BOMB_CLEARANCE;
    let mut candidates = Vec::new();

    for row in 0..rows {
        for col in 0..cols {
            let position = vec2((col as f32 + 0.5) * TILE, (row as f32 + 0.5) * TILE);
            if !map.hits_circle(position, RADIUS)
                && (position - player_start).length_squared() > player_distance_squared
                && !previous_positions.contains(&position)
                && (position - bomb).length_squared() > bomb_clearance_squared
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
                        (enemy.pos - *position).length_squared() >= spawn_distance_squared
                    })
                    .then_some(index)
            })
            .collect();

        if available.is_empty() {
            break;
        }

        let choice = if enemies.is_empty() {
            rand::gen_range(0, available.len() as i32) as usize
        } else {
            let mut best_choice = 0;
            let mut best_score = -1.0;

            for (available_index, &candidate_index) in available.iter().enumerate() {
                let candidate = candidates[candidate_index];
                let nearest_enemy_distance = enemies
                    .iter()
                    .map(|enemy| (enemy.pos - candidate).length_squared())
                    .fold(f32::INFINITY, f32::min);

                if nearest_enemy_distance > best_score {
                    best_score = nearest_enemy_distance;
                    best_choice = available_index;
                }
            }

            best_choice
        };

        let position = candidates.swap_remove(available[choice]);
        enemies.push(Enemy::new(position, player_start));
    }

    // Un garde de plus dans la salle de la bombe : il faut chronométrer son passage
    if let Some(guard) = guard_near_bomb(map, bomb, player_start) {
        enemies.push(guard);
    }

    assign_enemy_types(&mut enemies);
    enemies
}

/// Cherche une place libre autour de la bombe, avec vue dégagée dessus.
fn guard_near_bomb(map: &Map, bomb: Vec2, player_start: Vec2) -> Option<Enemy> {
    let first_angle = rand::gen_range(0.0, std::f32::consts::TAU);
    for distance in [90.0, 120.0, 150.0, 70.0, 180.0] {
        for step in 0..24 {
            let angle = first_angle + step as f32 * std::f32::consts::TAU / 24.0;
            let position = bomb + vec2(angle.cos(), angle.sin()) * distance;
            if !map.hits_circle(position, RADIUS) && map.has_line_of_sight(position, bomb) {
                return Some(Enemy::new(position, player_start));
            }
        }
    }
    None
}

fn long_range_enemy_count(total: usize) -> usize {
    total * 30 / 100
}

fn assign_enemy_types(enemies: &mut [Enemy]) {
    let long_range_count = long_range_enemy_count(enemies.len());
    let mut candidates: Vec<usize> = (0..enemies.len()).collect();

    for _ in 0..long_range_count {
        let choice = rand::gen_range(0, candidates.len() as i32) as usize;
        let enemy_index = candidates.swap_remove(choice);
        enemies[enemy_index].enemy_type = EnemyType::LongRange;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn vision_is_limited_by_angle_and_distance() {
        let enemy = Enemy {
            pos: Vec2::ZERO,
            direction: vec2(1.0, 0.0),
            turn_speed: TURN_SPEED,
            enemy_type: EnemyType::Classic,
        };

        assert!(enemy.sees_position(vec2(100.0, 0.0)));
        assert!(!enemy.sees_position(vec2(100.0, 100.0)));
        assert!(!enemy.sees_position(vec2(VISION_LENGTH + 1.0, 0.0)));
    }

    #[test]
    fn enemy_turns_without_moving() {
        let mut enemy = Enemy {
            pos: vec2(100.0, 200.0),
            direction: vec2(1.0, 0.0),
            turn_speed: TURN_SPEED,
            enemy_type: EnemyType::Classic,
        };
        let original_position = enemy.pos;

        enemy.update(std::f32::consts::PI / 2.0 / TURN_SPEED);

        assert_eq!(enemy.pos, original_position);
        assert!(enemy.direction.x.abs() < 0.0001);
        assert!(enemy.direction.y > 0.9999);
    }

    #[test]
    fn spaced_positions_are_not_too_close() {
        let positions = [
            vec2(0.0, 0.0),
            vec2(SPAWN_DISTANCE, 0.0),
            vec2(SPAWN_DISTANCE * 2.0, 0.0),
        ];

        for (index, position) in positions.iter().enumerate() {
            for other in positions.iter().skip(index + 1) {
                assert!((*position - *other).length_squared() >= SPAWN_DISTANCE * SPAWN_DISTANCE);
            }
        }
    }

    #[test]
    fn long_range_type_is_limited_to_thirty_percent() {
        assert_eq!(long_range_enemy_count(10), 3);
        assert_eq!(long_range_enemy_count(7), 2);
        assert_eq!(long_range_enemy_count(3), 0);
    }

    #[test]
    fn long_range_enemy_has_narrower_and_longer_vision() {
        let classic = Enemy {
            pos: Vec2::ZERO,
            direction: vec2(1.0, 0.0),
            turn_speed: TURN_SPEED,
            enemy_type: EnemyType::Classic,
        };
        let long_range = Enemy {
            enemy_type: EnemyType::LongRange,
            ..classic
        };

        assert_eq!(classic.vision_length(), VISION_LENGTH);
        assert_eq!(long_range.vision_length(), LONG_VISION_LENGTH);
        assert!(long_range.vision_half_angle() < classic.vision_half_angle());
    }

    #[test]
    fn long_range_enemy_rotates_at_half_speed() {
        let classic = Enemy {
            pos: Vec2::ZERO,
            direction: vec2(1.0, 0.0),
            turn_speed: TURN_SPEED,
            enemy_type: EnemyType::Classic,
        };
        let long_range = Enemy {
            enemy_type: EnemyType::LongRange,
            ..classic
        };

        assert_eq!(classic.rotation_speed(), TURN_SPEED);
        assert_eq!(long_range.rotation_speed(), TURN_SPEED * 0.5);
    }
}
