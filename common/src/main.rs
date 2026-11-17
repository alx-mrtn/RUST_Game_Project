// From https://github.com/not-fl3/macroquad/blob/master/examples/input_keys.rs
use macroquad::prelude::*;

//Global variables
const  WALKING_SPEED: f32 = 2.0;
const SPRINTING_SPEED: f32 = 3.0;

//Modules
mod enemy;
mod map;
mod player;


//Title of the window
#[macroquad::main("InputKeysssss")]

// From https://github.com/not-fl3/macroquad/blob/master/examples/input_keys.rs
async fn main() {
    let mut x = screen_width() / 20.0;
    let mut y = screen_height() / 20.0;

    loop {
        clear_background(LIGHTGRAY);

        if is_key_down(KeyCode::D) {
            x += WALKING_SPEED;
        }
        if is_key_down(KeyCode::A) || is_key_down(KeyCode::Q) {
            x -= WALKING_SPEED;
        }
        if is_key_down(KeyCode::S) {
            y += WALKING_SPEED;
        }
        if is_key_down(KeyCode::W) || is_key_down(KeyCode::Z) {
            y -= WALKING_SPEED;
        }
        if is_key_down(KeyCode::LeftShift) && is_key_down(KeyCode::Z) {
            y -= SPRINTING_SPEED;
        }
        if is_key_down(KeyCode::LeftShift) && is_key_down(KeyCode::S) {
            y += SPRINTING_SPEED;
        }
        if is_key_down(KeyCode::LeftShift) && is_key_down(KeyCode::D) {
            x += SPRINTING_SPEED;
        }
        if is_key_down(KeyCode::LeftShift) && is_key_down(KeyCode::A) {
            x -= SPRINTING_SPEED;
        }

        draw_circle(x, y, 15.0, BLUE);
        next_frame().await
    }
}