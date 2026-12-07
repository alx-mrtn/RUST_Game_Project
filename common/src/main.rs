// Base : https://github.com/not-fl3/macroquad/blob/master/examples/input_keys.rs
use macroquad::prelude::*;

// Modules
mod map;
mod player;
mod enemy;

use enemy::Enemies;
use map::Map;
use player::Player;

const OBSTACLE_COUNT: usize = 12;

// Titre de la fenêtre
#[macroquad::main("Infiltration")]
async fn main() {
    rand::srand(miniquad::date::now() as u64); // graine différente à chaque lancement

    let start = vec2(screen_width() / 20.0, screen_height() / 20.0);
    let start_zone = Rect::new(0.0, 0.0, 150.0, 150.0); // zone sans obstacle

    let mut map = Map::new(OBSTACLE_COUNT, start_zone);
    let mut player = Player::new(start);
    let mut enemies = Enemies::new(&map, start);
    let mut game_over = false;

    loop {
        // R : nouvelle carte
        if is_key_pressed(KeyCode::R) {
            map.regenerate(OBSTACLE_COUNT, start_zone);
            player = Player::new(start);
            enemies.regenerate(&map, start);
            game_over = false;
        }

        if !game_over {
            player.update(&map);
            if enemies.detects_player(&player) {
                game_over = true;
                println!("Game Over !");
            }
        }

        clear_background(LIGHTGRAY);
        map.draw();
        enemies.draw();
        player.draw();
        draw_text("ZQSD : bouger | Shift : sprint | R : regenerer", 10.0, 20.0, 24.0, BLACK);

        next_frame().await
    }
}
