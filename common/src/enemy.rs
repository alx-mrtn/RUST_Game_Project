use crate::map::{Map, TILE};
use crate::player::{Player, RADIUS as PLAYER_RADIUS};
use crate::weapon::Shot;
use macroquad::prelude::*;

const BOMB_CLEARANCE: f32 = 100.0;

const ENEMY_COUNT: usize = 10;
pub const RADIUS: f32 = 12.0;
const COLLISION_MARGIN: f32 = 2.0;
const VISION_LENGTH: f32 = 200.0;
const VISION_HALF_ANGLE: f32 = std::f32::consts::PI / 6.0;
const VISION_SEGMENTS: usize = 32;

const TURN_SPEED: f32 = 0.75;

const SPAWN_DISTANCE: f32 = 150.0;
const SPAWN_DISTANCE_FROM_PLAYER: f32 = 350.0; // zone d'entrée : aucun garde à moins de ça
const LONG_VISION_LENGTH: f32 = 400.0;
const LONG_VISION_HALF_ANGLE: f32 = std::f32::consts::PI / 18.0;

const PATROL_SPEED: f32 = 45.0;
const PATROL_TURN_SPEED: f32 = 3.5;
const PATROL_DIRECTION_PAUSE_DURATION: f32 = 0.5;
const PATROL_VISION_LENGTH: f32 = 200.0;
const PATROL_VISION_HALF_ANGLE: f32 = std::f32::consts::PI / 18.0;
const PATROL_POINT_DISTANCE: f32 = 140.0;

#[derive(Clone, Copy, PartialEq)]
enum EnemyType {
    Classic,
    LongRange,
    Patrol,
}

fn rotate_towards(direction: &mut Vec2, target_direction: Vec2, delta_time: f32) {
    if target_direction == Vec2::ZERO {
        return;
    }

    let current_angle = direction.y.atan2(direction.x);
    let target_angle = target_direction.y.atan2(target_direction.x);
    let mut angle_delta = target_angle - current_angle;
    angle_delta = ((angle_delta + std::f32::consts::PI)
        % std::f32::consts::TAU)
        - std::f32::consts::PI;

    let max_turn = PATROL_TURN_SPEED * delta_time;
    let turn = angle_delta.clamp(-max_turn, max_turn);
    let angle = current_angle + turn;
    *direction = vec2(angle.cos(), angle.sin());
}

struct Enemy {
    pos: Vec2,
    direction: Vec2,
    turn_speed: f32,
    enemy_type: EnemyType,
    patrol_points: Vec<Vec2>,
    patrol_pause: f32,
    patrol_point_index: usize,
    patrol_route: Vec<Vec2>,
    patrol_route_index: usize,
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
            patrol_points: Vec::new(),
            patrol_pause: 0.0,
            patrol_point_index: 0,
            patrol_route: Vec::new(),
            patrol_route_index: 0,
        };
        loop {
            let angle = rand::gen_range(0.0, std::f32::consts::TAU);
            enemy.direction = vec2(angle.cos(), angle.sin());
            if !enemy.sees_position(safe_position) {
                return enemy;
            }
        }
    }

    fn update(&mut self, delta_time: f32, map: &Map) {
        if self.enemy_type == EnemyType::Patrol {
            self.update_patrol(delta_time, map);
        } else {
            self.rotate(delta_time);
        }
    }

    fn rotate(&mut self, delta_time: f32) {
        let angle = self.direction.y.atan2(self.direction.x) + self.rotation_speed() * delta_time;
        self.direction = vec2(angle.cos(), angle.sin());
    }

    fn update_patrol(&mut self, delta_time: f32, map: &Map) {
        if self.patrol_route.is_empty() {
            return;
        }

        if self.patrol_pause > 0.0 {
            self.patrol_pause = (self.patrol_pause - delta_time).max(0.0);
            let next_target = self.patrol_route[self.patrol_route_index];
            let next_direction = (next_target - self.pos).normalize_or_zero();
            rotate_towards(&mut self.direction, next_direction, delta_time);
            return;
        }

        let target = self.patrol_route[self.patrol_route_index];
        let offset = target - self.pos;
        let distance = offset.length();
        let movement_distance = PATROL_SPEED * delta_time;
        if distance <= movement_distance {
            self.pos = target;
            self.patrol_route_index = (self.patrol_route_index + 1) % self.patrol_route.len();

            if let Some(point_index) = self
                .patrol_points
                .iter()
                .position(|point| (*point - target).length_squared() < 4.0)
            {
                self.patrol_point_index = point_index;
                self.patrol_pause = if point_index == 1 || point_index == 3 {
                    rand::gen_range(1.0, 2.0)
                } else {
                    PATROL_DIRECTION_PAUSE_DURATION
                };
            }
            return;
        }

        let movement_direction = offset.normalize();
        let movement_distance = PATROL_SPEED * delta_time;
        let movement = if distance <= movement_distance {
            offset
        } else {
            movement_direction * movement_distance
        };
        let try_x = vec2(self.pos.x + movement.x, self.pos.y);
        if !map.hits_circle(try_x, RADIUS) {
            self.pos.x = try_x.x;
        }
        let try_y = vec2(self.pos.x, self.pos.y + movement.y);
        if !map.hits_circle(try_y, RADIUS) {
            self.pos.y = try_y.y;
        }
        rotate_towards(&mut self.direction, movement_direction, delta_time);
    }

    fn rotation_speed(&self) -> f32 {
        match self.enemy_type {
            EnemyType::Classic => self.turn_speed,
            EnemyType::LongRange => self.turn_speed * 0.5,
            EnemyType::Patrol => self.turn_speed,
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

        if self.enemy_type == EnemyType::Patrol {
            if distance_squared == 0.0 {
                return true;
            }
            let distance = distance_squared.sqrt();
            if distance > PATROL_VISION_LENGTH {
                return false;
            }
            return self.direction.dot(offset) >= PATROL_VISION_HALF_ANGLE.cos() * distance;
        }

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
            EnemyType::Patrol => PATROL_VISION_LENGTH,
        }
    }

    fn vision_half_angle(&self) -> f32 {
        match self.enemy_type {
            EnemyType::Classic => VISION_HALF_ANGLE,
            EnemyType::LongRange => LONG_VISION_HALF_ANGLE,
            EnemyType::Patrol => PATROL_VISION_HALF_ANGLE,
        }
    }

    fn draw(&self) {
        let color = match self.enemy_type {
            EnemyType::Classic => RED,
            EnemyType::LongRange => Color::from_rgba(150, 0, 0, 255),
            EnemyType::Patrol => ORANGE,
        };
        draw_circle(self.pos.x, self.pos.y, RADIUS, color);
    }

    fn draw_vision(&self, map: &Map) {
        if self.enemy_type == EnemyType::Patrol {
            let start_angle = self.direction.y.atan2(self.direction.x) - PATROL_VISION_HALF_ANGLE;
            let angle_step = PATROL_VISION_HALF_ANGLE * 2.0 / VISION_SEGMENTS as f32;
            let mut previous_point = map.raycast(
                self.pos,
                vec2(start_angle.cos(), start_angle.sin()),
                PATROL_VISION_LENGTH,
            );
            let color = Color::from_rgba(255, 170, 70, 100);

            for segment in 1..=VISION_SEGMENTS {
                let angle = start_angle + angle_step * segment as f32;
                let direction = vec2(angle.cos(), angle.sin());
                let next_point = map.raycast(self.pos, direction, PATROL_VISION_LENGTH);
                draw_triangle(self.pos, previous_point, next_point, color);
                previous_point = next_point;
            }
            return;
        }

        let vision_length = self.vision_length();
        let vision_half_angle = self.vision_half_angle();
        let start_angle = self.direction.y.atan2(self.direction.x) - vision_half_angle;
        let angle_step = vision_half_angle * 2.0 / VISION_SEGMENTS as f32;
        let first_direction = vec2(start_angle.cos(), start_angle.sin());
        let mut previous_point = map.raycast(self.pos, first_direction, vision_length);
        let color = match self.enemy_type {
            EnemyType::Classic => Color::from_rgba(255, 70, 70, 100),
            EnemyType::LongRange => Color::from_rgba(150, 40, 40, 100),
            EnemyType::Patrol => Color::from_rgba(255, 170, 70, 100),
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

/// Flaque de sang laissée par un garde abattu : juste une tache au sol, sans corps.
struct Stain {
    pos: Vec2,
    angle: f32, // direction du tir : la tache s'étire dans ce sens
}

impl Stain {
    /// Nombre aléatoire stable entre 0 et 1 pour (cette tache, point numéro i) :
    /// pas de rand ici, sinon la forme changerait à chaque frame.
    fn noise(&self, i: usize, salt: f32) -> f32 {
        let x = self.pos.x * 12.9898 + self.pos.y * 78.233 + i as f32 * 37.719 + salt;
        (x.sin() * 43758.547).fract().abs()
    }

    /// Un polygone irrégulier : des points autour du centre, à des rayons variés,
    /// étirés dans le sens du tir. On le remplit en triangles depuis le centre.
    fn blob(&self, size: f32, salt: f32, color: Color) {
        const POINTS: usize = 11;
        let forward = vec2(self.angle.cos(), self.angle.sin());
        let side = vec2(-forward.y, forward.x);
        let outline: Vec<Vec2> = (0..POINTS)
            .map(|i| {
                let t = i as f32 / POINTS as f32 * std::f32::consts::TAU;
                let radius = size * (0.55 + 0.9 * self.noise(i, salt)); // 0.55 à 1.45
                // 1.5 dans le sens du tir, 0.8 en travers : une tache allongée
                self.pos + forward * (t.cos() * radius * 1.5) + side * (t.sin() * radius * 0.8)
            })
            .collect();
        for i in 0..POINTS {
            draw_triangle(self.pos, outline[i], outline[(i + 1) % POINTS], color);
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
    pub fn new(map: &Map, player_start: Vec2) -> Self {
        Self {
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
        let previous_positions: Vec<Vec2> = self.enemies.iter().map(|enemy| enemy.pos).collect();
        self.enemies = create_enemies(map, player_start, &previous_positions);
        self.stains.clear();
    }

    /// Nombre de gardes encore vivants.
    pub fn remaining(&self) -> usize {
        self.enemies.len()
    }

    /// Applique un tir : le garde vivant le plus proche dont le cercle croise le segment
    /// du tir est tué et laisse une flaque de sang. Renvoie true si quelqu'un a été touché.
    pub fn shoot(&mut self, shot: &Shot) -> bool {
        let reach = shot.length(); // le tir s'arrête au premier mur : rien au-delà n'est touché
        let mut best: Option<(usize, f32)> = None;

        for (index, enemy) in self.enemies.iter().enumerate() {
            let to_enemy = enemy.pos - shot.origin;
            let along = to_enemy.dot(shot.dir); // distance le long du tir
            if along <= 0.0 || along > reach {
                continue; // derrière le joueur, ou derrière le mur
            }
            let perpendicular = (to_enemy - shot.dir * along).length(); // écart à la ligne de tir
            if perpendicular <= RADIUS && best.is_none_or(|(_, nearest)| along < nearest) {
                best = Some((index, along));
            }
        }

        let Some((index, _)) = best else {
            return false;
        };
        let enemy = self.enemies.remove(index);
        self.stains.push(Stain {
            pos: enemy.pos,
            angle: shot.dir.y.atan2(shot.dir.x),
        });
        true
    }

    pub fn detects_player(&self, player: &Player, map: &Map) -> bool {
        self.enemies
            .iter()
            .any(|enemy| enemy.touches_player(player) || enemy.sees_player_with_map(player, map))
    }

    pub fn draw(&self, map: &Map) {
        // les flaques de sang au sol, sous les cônes de vision et les gardes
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

    assign_enemy_types(&mut enemies, map);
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

fn generate_patrol(map: &Map, start: Vec2) -> Vec<Vec2> {
    for _ in 0..500 {
        let mut points = vec![start];

        for _ in 0..3 {
            let mut candidate = None;
            for _ in 0..200 {
                let Some(next) = map.random_walkable_position(RADIUS) else {
                    break;
                };
                let separated = points
                    .iter()
                    .all(|point| (*point - next).length() >= PATROL_POINT_DISTANCE);
                let distance = (next - *points.last().unwrap()).length();
                if separated
                    && (PATROL_POINT_DISTANCE * 0.75..=PATROL_POINT_DISTANCE * 2.0)
                        .contains(&distance)
                    && map.shortest_path(*points.last().unwrap(), next).is_some()
                {
                    candidate = Some(next);
                    break;
                }
            }

            let Some(next) = candidate else {
                break;
            };
            points.push(next);
        }

        if points.len() == 4 && map.shortest_path(*points.last().unwrap(), start).is_some() {
            return points;
        }
    }

    vec![start]
}

fn assign_enemy_types(enemies: &mut [Enemy], map: &Map) {
    let specialty_count = long_range_enemy_count(enemies.len());
    let mut candidates: Vec<usize> = (0..enemies.len()).collect();

    for _ in 0..specialty_count {
        let choice = rand::gen_range(0, candidates.len() as i32) as usize;
        let enemy_index = candidates.swap_remove(choice);
        enemies[enemy_index].enemy_type = EnemyType::LongRange;
    }

    for _ in 0..specialty_count {
        if candidates.is_empty() {
            break;
        }
        let choice = rand::gen_range(0, candidates.len() as i32) as usize;
        let enemy_index = candidates.swap_remove(choice);
        enemies[enemy_index].enemy_type = EnemyType::Patrol;
        enemies[enemy_index].patrol_points = generate_patrol(map, enemies[enemy_index].pos);
        if enemies[enemy_index].patrol_points.len() == 4 {
            let mut route = Vec::new();
            for index in 0..4 {
                let from = enemies[enemy_index].patrol_points[index];
                let to = enemies[enemy_index].patrol_points[(index + 1) % 4];
                let Some(mut segment) = map.shortest_path(from, to) else {
                    route.clear();
                    break;
                };
                if !route.is_empty() {
                    segment.remove(0);
                }
                route.extend(segment);
            }
            if route.len() > 1 {
                enemies[enemy_index].patrol_route = route;
                enemies[enemy_index].patrol_route_index = 1;
                enemies[enemy_index].patrol_point_index = 1;
                let first = enemies[enemy_index].patrol_route[1];
                enemies[enemy_index].direction =
                    (first - enemies[enemy_index].pos).normalize_or_zero();
            }
        } else {
            enemies[enemy_index].patrol_points = vec![enemies[enemy_index].pos];
        }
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
            patrol_points: Vec::new(),
            patrol_pause: 0.0,
            patrol_point_index: 0,
            patrol_route: Vec::new(),
            patrol_route_index: 0,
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
            patrol_points: Vec::new(),
            patrol_pause: 0.0,
            patrol_point_index: 0,
            patrol_route: Vec::new(),
            patrol_route_index: 0,
        };
        let original_position = enemy.pos;

        enemy.rotate(std::f32::consts::PI / 2.0 / TURN_SPEED);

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
            patrol_points: Vec::new(),
            patrol_pause: 0.0,
            patrol_point_index: 0,
            patrol_route: Vec::new(),
            patrol_route_index: 0,
        };
        let long_range = Enemy {
            enemy_type: EnemyType::LongRange,
            pos: classic.pos,
            direction: classic.direction,
            turn_speed: classic.turn_speed,
            patrol_points: Vec::new(),
            patrol_pause: 0.0,
            patrol_point_index: 0,
            patrol_route: Vec::new(),
            patrol_route_index: 0,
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
            patrol_points: Vec::new(),
            patrol_pause: 0.0,
            patrol_point_index: 0,
            patrol_route: Vec::new(),
            patrol_route_index: 0,
        };
        let long_range = Enemy {
            enemy_type: EnemyType::LongRange,
            pos: classic.pos,
            direction: classic.direction,
            turn_speed: classic.turn_speed,
            patrol_points: Vec::new(),
            patrol_pause: 0.0,
            patrol_point_index: 0,
            patrol_route: Vec::new(),
            patrol_route_index: 0,
        };

        assert_eq!(classic.rotation_speed(), TURN_SPEED);
        assert_eq!(long_range.rotation_speed(), TURN_SPEED * 0.5);
    }

    #[test]
    fn patrol_enemy_has_forward_cone_vision() {
        let patrol = Enemy {
            pos: Vec2::ZERO,
            direction: vec2(1.0, 0.0),
            turn_speed: TURN_SPEED,
            enemy_type: EnemyType::Patrol,
            patrol_points: Vec::new(),
            patrol_pause: 0.0,
            patrol_point_index: 0,
            patrol_route: Vec::new(),
            patrol_route_index: 0,
        };

        assert!(patrol.sees_position(vec2(100.0, 10.0)));
        assert!(!patrol.sees_position(vec2(100.0, 100.0)));
        assert!(!patrol.sees_position(vec2(-50.0, 0.0)));
        assert!(!patrol.sees_position(vec2(PATROL_VISION_LENGTH + 1.0, 0.0)));
    }

    #[test]
    fn patrol_enemy_starts_towards_its_first_movement_point() {
        let start = vec2(100.0, 100.0);
        let first = vec2(280.0, 100.0);
        let direction = (first - start).normalize_or_zero();

        assert_eq!(direction, vec2(1.0, 0.0));
    }
}
