// Base : https://github.com/not-fl3/macroquad/blob/master/examples/input_keys.rs
use macroquad::prelude::*;

// Modules
// mod enemy; // à décommenter quand enemy.rs existera
mod map;
mod player;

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

    loop {
        // R : nouvelle carte
        if is_key_pressed(KeyCode::R) {
            map.regenerate(OBSTACLE_COUNT, start_zone);
            player = Player::new(start);
        }

        player.update(&map);

        clear_background(LIGHTGRAY);
        map.draw();
        player.draw();
        draw_text("ZQSD : bouger | Shift : sprint | R : regenerer", 10.0, 20.0, 24.0, BLACK);

        next_frame().await
    }
}
