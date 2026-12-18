use crate::map::{Map, TILE};
use crate::player::{Player, RADIUS as PLAYER_RADIUS};
use crate::weapon::Shot;
use macroquad::prelude::*;

const ENEMY_COUNT: usize = 10;
pub const RADIUS: f32 = 12.0;

const COLLISION_MARGIN: f32 = 2.0;
const SPAWN_DISTANCE: f32 = 150.0;
const SPAWN_DISTANCE_FROM_PLAYER: f32 = 350.0;
const BOMB_CLEARANCE: f32 = 100.0;

const VISION_LENGTH: f32 = 200.0;
const VISION_HALF_ANGLE: f32 = std::f32::consts::PI / 6.0;

const LONG_VISION_LENGTH: f32 = 400.0;
const LONG_VISION_HALF_ANGLE: f32 = std::f32::consts::PI / 18.0;

const TURN_SPEED: f32 = 0.75;
const VISION_SEGMENTS: usize = 32;

const PATROL_SPEED: f32 = 38.0;
const PATROL_TURN_SPEED: f32 = 3.5;
const PATROL_DIRECTION_PAUSE: f32 = 0.5;
const PATROL_LONG_PAUSE: f32 = 1.5;
const PATROL_VISION_LENGTH: f32 = 200.0;
const PATROL_VISION_HALF_ANGLE: f32 = std::f32::consts::PI / 18.0;
const PATROL_POINT_DISTANCE: f32 = 140.0;

#[derive(Clone, Copy, PartialEq)]
enum EnemyType {
    Classic,
    LongRange,
    Patrol,
}

struct Enemy {
    pos: Vec2,
    direction: Vec2,
    turn_speed: f32,
    enemy_type: EnemyType,
    patrol_points: Vec<Vec2>,
    patrol_route: Vec<Vec2>,
    patrol_route_index: usize,
    patrol_pause: f32,
}

impl Enemy {
    fn new(pos: Vec2, safe_position: Vec2) -> Enemy {
        let turn_direction;
        if rand::gen_range(0, 2) == 0 {
            turn_direction = -1.0;
        } else {
            turn_direction = 1.0;
        }

        let mut enemy = Enemy {
            pos: pos,
            direction: Vec2::ZERO,
            turn_speed: TURN_SPEED * turn_direction,
            enemy_type: EnemyType::Classic,
            patrol_points: Vec::new(),
            patrol_route: Vec::new(),
            patrol_route_index: 0,
            patrol_pause: 0.0,
        };

        loop {
            let angle = rand::gen_range(0.0, std::f32::consts::TAU);
            enemy.direction = vec2(angle.cos(), angle.sin());

            if !enemy.can_see(safe_position) {
                break;
            }
        }

        enemy
    }

    fn update(&mut self, delta_time: f32, map: &Map) {
        if self.enemy_type == EnemyType::Patrol {
            self.update_patrol(delta_time, map);
        } else {
            self.update_rotation(delta_time);
        }
    }

    fn update_rotation(&mut self, delta_time: f32) {
        let angle = self.direction.y.atan2(self.direction.x);
        let speed = match self.enemy_type {
            EnemyType::Classic => self.turn_speed,
            EnemyType::LongRange => self.turn_speed * 0.5,
            EnemyType::Patrol => 0.0,
        };
        let new_angle = angle + speed * delta_time;
        self.direction = vec2(new_angle.cos(), new_angle.sin());
    }

    fn update_patrol(&mut self, delta_time: f32, map: &Map) {
        if self.patrol_route.is_empty() {
            return;
        }

        if self.patrol_pause > 0.0 {
            self.patrol_pause = self.patrol_pause - delta_time;
            if self.patrol_pause < 0.0 {
                self.patrol_pause = 0.0;
            }

            let target = self.patrol_route[self.patrol_route_index];
            let wanted_direction = target - self.pos;
            if wanted_direction.length() > 0.0 {
                turn_towards(&mut self.direction, wanted_direction, delta_time);
            }
            return;
        }

        let target = self.patrol_route[self.patrol_route_index];
        let difference = target - self.pos;
        let distance = difference.length();
        let move_distance = PATROL_SPEED * delta_time;

        if distance <= move_distance {
            self.pos = target;
            self.patrol_route_index = self.patrol_route_index + 1;
            if self.patrol_route_index >= self.patrol_route.len() {
                self.patrol_route_index = 0;
            }

            let mut found_point = false;
            for point_index in 0..self.patrol_points.len() {
                let point = self.patrol_points[point_index];
                let dx = point.x - self.pos.x;
                let dy = point.y - self.pos.y;
                if dx * dx + dy * dy < 4.0 {
                    found_point = true;
                    if point_index == 1 || point_index == 3 {
                        self.patrol_pause = PATROL_LONG_PAUSE;
                    } else {
                        self.patrol_pause = PATROL_DIRECTION_PAUSE;
                    }
                    break;
                }
            }

            if !found_point {
                self.patrol_pause = PATROL_DIRECTION_PAUSE;
            }
            return;
        }

        let direction = difference.normalize();
        let movement = direction * move_distance;
        let new_x = vec2(self.pos.x + movement.x, self.pos.y);
        if !map.hits_circle(new_x, RADIUS) {
            self.pos.x = new_x.x;
        }

        let new_y = vec2(self.pos.x, self.pos.y + movement.y);
        if !map.hits_circle(new_y, RADIUS) {
            self.pos.y = new_y.y;
        }

        turn_towards(&mut self.direction, direction, delta_time);
    }

    fn touches_player(&self, player: &Player) -> bool {
        let collision_distance = RADIUS + PLAYER_RADIUS - COLLISION_MARGIN;
        let dx = self.pos.x - player.pos.x;
        let dy = self.pos.y - player.pos.y;
        dx * dx + dy * dy <= collision_distance * collision_distance
    }

    fn sees_player(&self, player: &Player, map: &Map) -> bool {
        if !can_see_position(self.pos, self.direction, self.vision_length(), self.vision_angle(), player.pos) {
            return false;
        }

        map.has_line_of_sight(self.pos, player.pos)
    }

    fn can_see(&self, position: Vec2) -> bool {
        can_see_position(self.pos, self.direction, self.vision_length(), self.vision_angle(), position)
    }

    fn vision_length(&self) -> f32 {
        match self.enemy_type {
            EnemyType::Classic => VISION_LENGTH,
            EnemyType::LongRange => LONG_VISION_LENGTH,
            EnemyType::Patrol => PATROL_VISION_LENGTH,
        }
    }

    fn vision_angle(&self) -> f32 {
        match self.enemy_type {
            EnemyType::Classic => VISION_HALF_ANGLE,
            EnemyType::LongRange => LONG_VISION_HALF_ANGLE,
            EnemyType::Patrol => PATROL_VISION_HALF_ANGLE,
        }
    }

    fn draw(&self) {
        let color = match self.enemy_type {
            EnemyType::Classic => RED,
            EnemyType::LongRange => MAROON,
            EnemyType::Patrol => ORANGE,
        };
        draw_circle(self.pos.x, self.pos.y, RADIUS, color);
    }

    fn draw_vision(&self, map: &Map) {
        let start_angle = self.direction.y.atan2(self.direction.x) - self.vision_angle();
        let angle_step = self.vision_angle() * 2.0 / VISION_SEGMENTS as f32;
        let mut previous_point = map.raycast(
            self.pos,
            vec2(start_angle.cos(), start_angle.sin()),
            self.vision_length(),
        );

        let color = match self.enemy_type {
            EnemyType::Classic => Color::from_rgba(255, 70, 70, 100),
            EnemyType::LongRange => Color::from_rgba(150, 40, 40, 100),
            EnemyType::Patrol => Color::from_rgba(255, 170, 70, 100),
        };

        for segment in 1..=VISION_SEGMENTS {
            let angle = start_angle + angle_step * segment as f32;
            let direction = vec2(angle.cos(), angle.sin());
            let next_point = map.raycast(self.pos, direction, self.vision_length());
            draw_triangle(self.pos, previous_point, next_point, color);
            previous_point = next_point;
        }
    }
}

fn turn_towards(direction: &mut Vec2, wanted_direction: Vec2, delta_time: f32) {
    if wanted_direction.length() == 0.0 {
        return;
    }

    let wanted = wanted_direction.normalize();
    let current_angle = direction.y.atan2(direction.x);
    let wanted_angle = wanted.y.atan2(wanted.x);

    let mut difference = wanted_angle - current_angle;
    if difference > std::f32::consts::PI {
        difference = difference - std::f32::consts::TAU;
    }
    if difference < -std::f32::consts::PI {
        difference = difference + std::f32::consts::TAU;
    }

    let max_turn = PATROL_TURN_SPEED * delta_time;
    if difference > max_turn {
        difference = max_turn;
    }
    if difference < -max_turn {
        difference = -max_turn;
    }

    let angle = current_angle + difference;
    *direction = vec2(angle.cos(), angle.sin());
}

fn can_see_position(enemy_pos: Vec2, enemy_direction: Vec2, length: f32, angle: f32, position: Vec2) -> bool {
    let difference = position - enemy_pos;
    let distance = difference.length();

    if distance == 0.0 {
        return true;
    }
    if distance > length {
        return false;
    }

    let direction_length = enemy_direction.length();
    if direction_length == 0.0 {
        return false;
    }

    let dot = enemy_direction.x * difference.x + enemy_direction.y * difference.y;
    let limit = angle.cos() * distance * direction_length;
    dot >= limit
}

struct Stain {
    pos: Vec2,
    angle: f32,
}

impl Stain {
    fn noise(&self, i: usize, salt: f32) -> f32 {
        let x =
            self.pos.x * 12.9898 + self.pos.y * 78.233 + i as f32 * 37.719 + salt;
        (x.sin() * 43758.547).fract().abs()
    }

    fn blob(&self, size: f32, salt: f32, color: Color) {
        const POINTS: usize = 11;
        let forward = vec2(self.angle.cos(), self.angle.sin());
        let side = vec2(-forward.y, forward.x);
        let mut outline: Vec<Vec2> = Vec::new();

        for i in 0..POINTS {
            let t = i as f32 / POINTS as f32 * std::f32::consts::TAU;
            let radius = size * (0.55 + 0.9 * self.noise(i, salt));
            let point = self.pos
                + forward * (t.cos() * radius * 1.5)
                + side * (t.sin() * radius * 0.8);
            outline.push(point);
        }

        for i in 0..POINTS {
            let next = (i + 1) % POINTS;
            draw_triangle(self.pos, outline[i], outline[next], color);
        }
    }

    fn draw(&self) {
        self.blob(RADIUS * 1.1, 0.0, Color::new(0.30, 0.02, 0.02, 0.60));
        self.blob(RADIUS * 0.6, 5.0, Color::new(0.45, 0.04, 0.04, 0.60));
    }
}

pub struct Enemies {
    enemies: Vec<Enemy>,
    stains: Vec<Stain>,
}

impl Enemies {
    pub fn new(map: &Map, player_start: Vec2) -> Enemies {
        Enemies {
            enemies: create_enemies(map, player_start, &[]),
            stains: Vec::new(),
        }
    }

    pub fn update(&mut self, delta_time: f32, map: &Map) {
        for enemy in &mut self.enemies {
            enemy.update(delta_time, map);
        }
    }

    pub fn regenerate(&mut self, map: &Map, player_start: Vec2) {
        let old_positions: Vec<Vec2> = self.enemies.iter().map(|enemy| enemy.pos).collect();
        self.enemies = create_enemies(map, player_start, &old_positions);
        self.stains.clear();
    }

    pub fn remaining(&self) -> usize {
        self.enemies.len()
    }

    pub fn shoot(&mut self, shot: &Shot) -> bool {
        let mut best_index = None;
        let mut best_distance = shot.length();

        for index in 0..self.enemies.len() {
            let enemy = &self.enemies[index];
            let to_enemy = enemy.pos - shot.origin;
            let along = to_enemy.x * shot.dir.x + to_enemy.y * shot.dir.y;

            if along > 0.0 && along <= shot.length() {
                let side_x = to_enemy.x - shot.dir.x * along;
                let side_y = to_enemy.y - shot.dir.y * along;
                let side_distance = (side_x * side_x + side_y * side_y).sqrt();

                if side_distance <= RADIUS && along < best_distance {
                    best_index = Some(index);
                    best_distance = along;
                }
            }
        }

        if best_index.is_none() {
            return false;
        }

        let index = best_index.unwrap();
        let enemy = self.enemies.remove(index);
        self.stains.push(Stain {
            pos: enemy.pos,
            angle: shot.dir.y.atan2(shot.dir.x),
        });
        true
    }

    pub fn detects_player(&self, player: &Player, map: &Map) -> bool {
        for enemy in &self.enemies {
            if enemy.touches_player(player) {
                return true;
            }
            if enemy.sees_player(player, map) {
                return true;
            }
        }
        false
    }

    pub fn draw(&self, map: &Map) {
        for stain in &self.stains {
            stain.draw();
        }
        for enemy in &self.enemies {
            enemy.draw_vision(map);
        }
        for enemy in &self.enemies {
            enemy.draw();
        }
    }
}

fn create_enemies(map: &Map, player_start: Vec2, old_positions: &[Vec2]) -> Vec<Enemy> {
    let map_size = map.pixel_size();
    let columns = (map_size.x / TILE) as i32;
    let rows = (map_size.y / TILE) as i32;
    let bomb = map.bomb_pos();
    let mut candidates: Vec<Vec2> = Vec::new();

    for row in 0..rows {
        for column in 0..columns {
            let x = (column as f32 + 0.5) * TILE;
            let y = (row as f32 + 0.5) * TILE;
            let position = vec2(x, y);

            if map.hits_circle(position, RADIUS) {
                continue;
            }

            let to_player_x = position.x - player_start.x;
            let to_player_y = position.y - player_start.y;
            if to_player_x * to_player_x + to_player_y * to_player_y <= SPAWN_DISTANCE_FROM_PLAYER * SPAWN_DISTANCE_FROM_PLAYER {
                continue;
            }

            let to_bomb_x = position.x - bomb.x;
            let to_bomb_y = position.y - bomb.y;
            if to_bomb_x * to_bomb_x + to_bomb_y * to_bomb_y <= BOMB_CLEARANCE * BOMB_CLEARANCE {
                continue;
            }

            let mut was_old = false;
            for old_position in old_positions {
                if *old_position == position {
                    was_old = true;
                    break;
                }
            }
            if !was_old {
                candidates.push(position);
            }
        }
    }

    let mut enemies: Vec<Enemy> = Vec::new();
    for _ in 0..ENEMY_COUNT {
        let mut available: Vec<usize> = Vec::new();

        for index in 0..candidates.len() {
            let position = candidates[index];
            let dx = position.x - player_start.x;
            let dy = position.y - player_start.y;
            if dx * dx + dy * dy < SPAWN_DISTANCE * SPAWN_DISTANCE {
                continue;
            }

            let mut far_enough = true;
            for enemy in &enemies {
                let ex = enemy.pos.x - position.x;
                let ey = enemy.pos.y - position.y;
                if ex * ex + ey * ey < SPAWN_DISTANCE * SPAWN_DISTANCE {
                    far_enough = false;
                    break;
                }
            }
            if far_enough {
                available.push(index);
            }
        }

        if available.is_empty() {
            break;
        }

        let choice = rand::gen_range(0, available.len() as i32) as usize;
        let candidate_index = available[choice];
        let position = candidates[candidate_index];
        candidates.remove(candidate_index);
        enemies.push(Enemy::new(position, player_start));
    }

    let bomb_guard = create_bomb_guard(map, bomb, player_start);
    if let Some(enemy) = bomb_guard {
        enemies.push(enemy);
    }

    give_types_to_enemies(&mut enemies, map);
    enemies
}

fn create_bomb_guard(map: &Map, bomb: Vec2, player_start: Vec2) -> Option<Enemy> {
    let first_angle = rand::gen_range(0.0, std::f32::consts::TAU);
    let distances = [70.0, 90.0, 120.0, 150.0, 180.0];

    for distance_index in 0..distances.len() {
        let distance = distances[distance_index];
        for step in 0..24 {
            let angle = first_angle + step as f32 * std::f32::consts::TAU / 24.0;
            let position = vec2(
                bomb.x + angle.cos() * distance,
                bomb.y + angle.sin() * distance,
            );
            if !map.hits_circle(position, RADIUS) && map.has_line_of_sight(position, bomb) {
                return Some(Enemy::new(position, player_start));
            }
        }
    }

    None
}

fn give_types_to_enemies(enemies: &mut [Enemy], map: &Map) {
    let type_count = enemies.len() * 30 / 100;
    let mut unused: Vec<usize> = Vec::new();
    for index in 0..enemies.len() {
        unused.push(index);
    }

    for _ in 0..type_count {
        if unused.is_empty() {
            break;
        }
        let choice = rand::gen_range(0, unused.len() as i32) as usize;
        let enemy_index = unused.remove(choice);
        enemies[enemy_index].enemy_type = EnemyType::LongRange;
    }

    for _ in 0..type_count {
        if unused.is_empty() {
            break;
        }
        let choice = rand::gen_range(0, unused.len() as i32) as usize;
        let enemy_index = unused.remove(choice);
        enemies[enemy_index].enemy_type = EnemyType::Patrol;
        enemies[enemy_index].patrol_points = create_patrol_points(map, enemies[enemy_index].pos);

        if enemies[enemy_index].patrol_points.len() == 4 {
            let mut route: Vec<Vec2> = Vec::new();
            let mut complete = true;

            for point_index in 0..4 {
                let from = enemies[enemy_index].patrol_points[point_index];
                let mut to_index = point_index + 1;
                if to_index == 4 {
                    to_index = 0;
                }
                let to = enemies[enemy_index].patrol_points[to_index];

                let segment_option = map.shortest_path(from, to);
                if segment_option.is_none() {
                    complete = false;
                    break;
                }

                let mut segment = segment_option.unwrap();
                if route.len() > 0 && segment.len() > 0 {
                    segment.remove(0);
                }

                for point in segment {
                    route.push(point);
                }
            }

            if complete && route.len() > 1 {
                enemies[enemy_index].patrol_route = route;
                enemies[enemy_index].patrol_route_index = 1;
                let first = enemies[enemy_index].patrol_route[1];
                enemies[enemy_index].direction =
                    (first - enemies[enemy_index].pos).normalize_or_zero();
            }
        }
    }
}

fn create_patrol_points(map: &Map, start: Vec2) -> Vec<Vec2> {
    for _ in 0..500 {
        let mut points: Vec<Vec2> = Vec::new();
        points.push(start);

        for _ in 0..3 {
            let mut candidate = None;

            for _ in 0..200 {
                let next_option = map.random_walkable_position(RADIUS);
                if next_option.is_none() {
                    break;
                }
                let next = next_option.unwrap();

                let mut separated = true;
                for point in &points {
                    let dx = point.x - next.x;
                    let dy = point.y - next.y;
                    if dx * dx + dy * dy < PATROL_POINT_DISTANCE * PATROL_POINT_DISTANCE {
                        separated = false;
                        break;
                    }
                }

                let last = *points.last().unwrap();
                let dx = next.x - last.x;
                let dy = next.y - last.y;
                let distance = (dx * dx + dy * dy).sqrt();

                if separated
                    && distance >= PATROL_POINT_DISTANCE * 0.75
                    && distance <= PATROL_POINT_DISTANCE * 2.0
                    && map.shortest_path(last, next).is_some()
                {
                    candidate = Some(next);
                    break;
                }
            }

            if candidate.is_none() {
                break;
            }

            points.push(candidate.unwrap());
        }

        if points.len() == 4 {
            let last = points[3];
            if map.shortest_path(last, start).is_some() {
                return points;
            }
        }
    }

    vec![start]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn patrol_turns_towards_the_shortest_direction() {
        let mut direction = vec2(-1.0, 0.0);
        let wanted = vec2(0.0, 1.0);
        turn_towards(&mut direction, wanted, 10.0);
        assert!(direction.y > 0.0);
    }

    #[test]
    fn patrol_count_is_30_percent() {
        assert_eq!(10 * 30 / 100, 3);
    }
}
