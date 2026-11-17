// From https://github.com/not-fl3/macroquad/blob/master/examples/input_keys.rs
use macroquad::prelude::*;




// From https://github.com/not-fl3/macroquad/blob/master/examples/input_keys.rs
#[macroquad::main("InputKeys")]
async fn main() {
    let mut x = screen_width() / 2.0;
    let mut y = screen_height() / 2.0;

    loop {
        clear_background(LIGHTGRAY);

        if is_key_down(KeyCode::D) {
            x += 1.0;
        }
        if is_key_down(KeyCode::A) || is_key_down(KeyCode::Q) {
            x -= 1.0;
        }
        if is_key_down(KeyCode::S) {
            y += 1.0;
        }
        if is_key_down(KeyCode::W) || is_key_down(KeyCode::Z) {
            y -= 1.0;
        }

        draw_circle(x, y, 15.0, BLUE);
        next_frame().await
    }
}