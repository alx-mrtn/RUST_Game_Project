// Base : https://github.com/not-fl3/macroquad/blob/master/examples/input_keys.rs
use macroquad::prelude::*;

// Modules
mod bomb;
mod enemy;
mod game;
mod hud;
mod map;
mod player;
mod scores;
mod weapon;

use game::{Event, Game, Mode, draw_dead_zone};
use hud::MenuNav;
use scores::Scores;

/// Les écrans du jeu. Chaque état décide de ce qui est mis à jour et dessiné.
#[derive(Clone, Copy, PartialEq)]
enum State {
    Menu,
    EnterName,
    Commands,
    Scores,
    Playing,
    Paused,
    Dead,
    Won,
}

fn main_items(mode: Mode) -> Vec<String> {
    vec![
        "Jouer".to_string(),
        format!("Mode : {}", mode.label()),
        "Changer de nom".to_string(),
        "Commandes".to_string(),
        "Scores".to_string(),
        "Quitter".to_string(),
    ]
}

fn pause_items() -> Vec<String> {
    vec![
        "Reprendre".to_string(),
        "Recommencer".to_string(),
        "Menu principal".to_string(),
    ]
}

/// Vide la file des caractères tapés (sinon des lettres tapées plus tôt
/// se retrouveraient dans le champ du nom).
fn flush_chars() {
    while get_char_pressed().is_some() {}
}

// Titre de la fenêtre
#[macroquad::main("Infiltration")]
async fn main() {
    rand::srand(miniquad::date::now() as u64); // graine différente à chaque lancement

    let mut mode = Mode::Defuse;
    let mut game = Game::new(mode);
    let mut state = State::Menu;
    let mut nav = MenuNav::new();
    let mut name = String::new(); // survit aux parties : on ne retape pas son nom
    let mut name_next = State::Playing; // où aller une fois le nom validé
    let mut show_zone = false;
    let mut cursor_hidden = false;
    let mut end_title = "VOUS ETES MORT"; // texte de l'écran de défaite
    let mut scores = Scores::load();
    let mut win_rank: Option<usize> = None; // place de la dernière victoire dans le classement

    loop {
        // G : zone morte de la caméra (debug), seulement quand on voit le monde
        if matches!(
            state,
            State::Playing | State::Paused | State::Dead | State::Won
        ) && is_key_pressed(KeyCode::G)
        {
            show_zone = !show_zone;
        }

        // --- Entrées et logique, selon l'état (UN seul match par frame) ---
        match state {
            State::Menu => {
                // gauche/droite sur l'entrée "Mode" : change de mode sans valider
                let side = is_key_pressed(KeyCode::Left)
                    || is_key_pressed(KeyCode::Right)
                    || is_key_pressed(KeyCode::Q)
                    || is_key_pressed(KeyCode::D);
                if nav.selected == 1 && side {
                    mode = mode.toggle();
                }

                if let Some(i) = nav.update(main_items(mode).len()) {
                    match i {
                        0 => {
                            if name.is_empty() {
                                name_next = State::Playing;
                                flush_chars();
                                state = State::EnterName;
                            } else {
                                game.reset(mode);
                                state = State::Playing;
                            }
                        }
                        1 => mode = mode.toggle(),
                        2 => {
                            name_next = State::Menu;
                            flush_chars();
                            state = State::EnterName;
                        }
                        3 => state = State::Commands,
                        4 => state = State::Scores,
                        _ => break, // Quitter : on sort de la boucle, la fenêtre se ferme
                    }
                }
            }

            State::EnterName => {
                // get_char_pressed : file des caractères tapés (gère AZERTY et majuscules)
                while let Some(c) = get_char_pressed() {
                    if (c.is_alphanumeric() || c == ' ') && name.chars().count() < hud::NAME_MAX {
                        name.push(c);
                    }
                }
                if is_key_pressed(KeyCode::Backspace) {
                    name.pop();
                }

                if is_key_pressed(KeyCode::Escape) {
                    state = State::Menu;
                    nav.reset();
                } else if is_key_pressed(KeyCode::Enter) && !name.trim().is_empty() {
                    name = name.trim().to_string();
                    if name_next == State::Playing {
                        game.reset(mode);
                    } else {
                        nav.reset();
                    }
                    state = name_next;
                }
            }

            State::Commands | State::Scores => {
                if is_key_pressed(KeyCode::Escape)
                    || is_key_pressed(KeyCode::Enter)
                    || is_mouse_button_pressed(MouseButton::Left)
                {
                    state = State::Menu;
                    nav.reset();
                }
            }

            State::Playing => {
                if is_key_pressed(KeyCode::Escape) {
                    state = State::Paused;
                    nav.reset();
                } else {
                    if is_key_pressed(KeyCode::R) {
                        game.reset(mode);
                    }
                    // Le monde n'avance que dans cet état : en pause ou mort, tout est figé
                    match game.update() {
                        Event::None => {}
                        Event::Spotted => {
                            end_title = "VOUS AVEZ ETE REPERE";
                            state = State::Dead;
                        }
                        Event::Exploded => {
                            end_title = "LA BOMBE A EXPLOSE";
                            state = State::Dead;
                        }
                        Event::Won => {
                            // victoire : le temps entre (ou pas) dans le classement du mode
                            win_rank = scores.add(mode, &name, game.elapsed);
                            state = State::Won;
                        }
                    }
                }
            }

            State::Paused => {
                if is_key_pressed(KeyCode::Escape) {
                    state = State::Playing;
                } else if let Some(i) = nav.update(pause_items().len()) {
                    match i {
                        0 => state = State::Playing,
                        1 => {
                            game.reset(mode);
                            state = State::Playing;
                        }
                        _ => {
                            state = State::Menu;
                            nav.reset();
                        }
                    }
                }
            }

            State::Dead | State::Won => {
                if is_key_pressed(KeyCode::Escape) {
                    state = State::Menu;
                    nav.reset();
                } else if is_key_pressed(KeyCode::R) {
                    game.reset(mode);
                    state = State::Playing;
                }
            }
        }

        // Curseur système caché en jeu (remplacé par le viseur), visible dans les menus
        let hide_cursor = state == State::Playing;
        if hide_cursor != cursor_hidden {
            show_mouse(!hide_cursor);
            cursor_hidden = hide_cursor;
        }

        // --- Rendu monde (coordonnées monde) : seulement quand une partie existe ---
        if matches!(
            state,
            State::Playing | State::Paused | State::Dead | State::Won
        ) {
            clear_background(LIGHTGRAY);
            game.update_camera();
            game.draw_world();
            if show_zone {
                draw_dead_zone();
            }
        } else {
            clear_background(Color::from_rgba(20, 22, 28, 255));
        }

        // --- Rendu interface (coordonnées écran, fixe) ---
        match state {
            State::Menu => hud::draw_main_menu(&main_items(mode), nav.selected, &name),
            State::EnterName => hud::draw_name_entry(&name),
            State::Commands => hud::draw_commands(),
            State::Scores => hud::draw_scores(scores.list(Mode::Defuse), scores.list(Mode::Kill)),
            State::Playing => {
                hud::draw_playing(
                    &name,
                    mode.label(),
                    game.elapsed,
                    game.countdown(),
                    game.guards_left(),
                    game.charges(),
                );
                hud::draw_crosshair();
            }
            State::Paused => hud::draw_pause(&pause_items(), nav.selected),
            State::Dead => hud::draw_dead(end_title, &name, game.elapsed),
            State::Won => hud::draw_won(mode.win_title(), &name, game.elapsed, win_rank),
        }

        next_frame().await
    }
}
