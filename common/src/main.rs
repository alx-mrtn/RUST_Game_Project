// Base : https://github.com/not-fl3/macroquad/blob/master/examples/input_keys.rs
use macroquad::prelude::*;

// Modules
mod enemy;
mod map;
mod player;

use enemy::Enemies;
use map::Map;
use player::Player;

// Zone morte : fraction de l'écran, de chaque côté du centre, où le joueur
// peut bouger SANS que la caméra bouge. 0.2 => il circule librement dans les
// 40 % centraux de l'écran ; la caméra ne réagit que s'il en sort.
const DEAD_ZONE: f32 = 0.2;

/// Met à jour le centre de la caméra : elle ne bouge que si le joueur sort
/// de la zone morte, et seulement de la distance de dépassement.
fn follow(cam: &mut Vec2, target: Vec2) {
    let half = vec2(screen_width() * DEAD_ZONE, screen_height() * DEAD_ZONE);
    let d = target - *cam; // où est le joueur par rapport au centre de la caméra

    if d.x > half.x {
        cam.x += d.x - half.x;
    } else if d.x < -half.x {
        cam.x += d.x + half.x;
    }
    if d.y > half.y {
        cam.y += d.y - half.y;
    } else if d.y < -half.y {
        cam.y += d.y + half.y;
    }
}

/// Empêche la caméra de montrer le vide hors de la carte.
fn clamp_axis(v: f32, view: f32, map: f32) -> f32 {
    if map <= view {
        map / 2.0 // carte plus petite que l'écran : on la centre
    } else {
        v.clamp(view / 2.0, map - view / 2.0)
    }
}

// Titre de la fenêtre
#[macroquad::main("Infiltration")]
async fn main() {
    rand::srand(miniquad::date::now() as u64); // graine différente à chaque lancement

    let mut map = Map::new();
    let start = map.start_pos();
    let mut player = Player::new(start);
    let mut enemies = Enemies::new(&map, start);
    let mut cam = start;
    let mut game_over = false;
    let mut show_zone = false;

    loop {
        // R : nouvelle carte, joueur et caméra replacés
        if is_key_pressed(KeyCode::R) {
            map.regenerate();
            let start = map.start_pos();
            player = Player::new(start);
            enemies.regenerate(&map, start);
            cam = start;
            game_over = false;
        }
        if is_key_pressed(KeyCode::G) {
            show_zone = !show_zone;
        }

        enemies.update(get_frame_time());

        if !game_over {
            player.update(&map);
            if enemies.detects_player(&player, &map) {
                game_over = true;
                println!("Game Over !");
            }
        }

        // --- Caméra : suit le joueur seulement hors de la zone morte ---
        follow(&mut cam, player.pos);
        let size = map.pixel_size();
        cam.x = clamp_axis(cam.x, screen_width(), size.x);
        cam.y = clamp_axis(cam.y, screen_height(), size.y);

        let view = Rect::new(
            cam.x - screen_width() / 2.0,
            cam.y - screen_height() / 2.0,
            screen_width(),
            screen_height(),
        );
        // Caméra construite à la main : on contrôle le sens de l'axe Y
        // (from_display_rect l'inversait ici, d'où les déplacements inversés).
        let camera = Camera2D {
            target: cam,
            zoom: vec2(2.0 / screen_width(), 2.0 / screen_height()),
            ..Default::default()
        };

        // Position de la souris dans le MONDE (utile pour le laser plus tard) :
        // let mouse_world = camera.screen_to_world(mouse_position().into());

        // --- Rendu monde (coordonnées monde) ---
        clear_background(LIGHTGRAY);
        set_camera(&camera);
        map.draw(view);
        player.draw();
        enemies.draw(&map);

        // --- Rendu interface (coordonnées écran, fixe) ---
        set_default_camera();
        if show_zone {
            let w = screen_width() * DEAD_ZONE * 2.0;
            let h = screen_height() * DEAD_ZONE * 2.0;
            draw_rectangle_lines(
                (screen_width() - w) / 2.0,
                (screen_height() - h) / 2.0,
                w,
                h,
                2.0,
                RED,
            );
        }
        draw_text(
            "ZQSD : bouger | Shift : sprint | R : regenerer | G : zone morte",
            10.0,
            20.0,
            24.0,
            WHITE,
        );

        next_frame().await
    }
}
