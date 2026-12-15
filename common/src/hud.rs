// HUD, menus et écrans : tout est dessiné en coordonnées ÉCRAN.
// Police par défaut de macroquad : on évite les accents (elle les gère mal).
use crate::scores::{Entry, MAX_ENTRIES};
use crate::weapon::MAX_CHARGES;
use macroquad::prelude::*;

pub const NAME_MAX: usize = 12; // longueur maximale du nom de l'agent

// ---------- petits outils de dessin ----------

/// Texte centré horizontalement (y = ligne de base du texte).
fn text_centered(text: &str, y: f32, size: u16, color: Color) {
    let d = measure_text(text, None, size, 1.0);
    draw_text(
        text,
        (screen_width() - d.width) / 2.0,
        y,
        size as f32,
        color,
    );
}

/// Texte aligné à droite, avec une marge.
fn text_right(text: &str, margin: f32, y: f32, size: u16, color: Color) {
    let d = measure_text(text, None, size, 1.0);
    draw_text(
        text,
        screen_width() - d.width - margin,
        y,
        size as f32,
        color,
    );
}

/// Voile noir semi-transparent sur tout l'écran.
fn veil(alpha: f32) {
    draw_rectangle(
        0.0,
        0.0,
        screen_width(),
        screen_height(),
        Color::new(0.0, 0.0, 0.0, alpha),
    );
}

// ---------- widget de menu (réutilisé par le menu principal et la pause) ----------

const ITEM_W: f32 = 420.0;
const ITEM_H: f32 = 48.0;
const ITEM_STEP: f32 = 56.0;

fn item_center_y(i: usize) -> f32 {
    screen_height() * 0.45 + i as f32 * ITEM_STEP
}

/// Rectangle de l'entrée `i` : sert à la fois au dessin et au test de la souris.
fn item_rect(i: usize) -> Rect {
    Rect::new(
        (screen_width() - ITEM_W) / 2.0,
        item_center_y(i) - ITEM_H / 2.0,
        ITEM_W,
        ITEM_H,
    )
}

/// Navigation clavier + souris dans une liste d'entrées.
pub struct MenuNav {
    pub selected: usize,
    last_mouse: Vec2,
}

impl MenuNav {
    pub fn new() -> Self {
        Self {
            selected: 0,
            last_mouse: Vec2::ZERO,
        }
    }

    pub fn reset(&mut self) {
        self.selected = 0;
    }

    /// À appeler une fois par frame. Renvoie `Some(i)` si l'entrée `i` est validée
    /// (Entrée ou clic), `None` sinon.
    pub fn update(&mut self, len: usize) -> Option<usize> {
        let (mx, my) = mouse_position();
        let mouse = vec2(mx, my);

        // La souris ne change la sélection que si elle BOUGE : sinon un curseur
        // immobile écraserait la sélection au clavier à chaque frame.
        if mouse != self.last_mouse {
            self.last_mouse = mouse;
            for i in 0..len {
                if item_rect(i).contains(mouse) {
                    self.selected = i;
                }
            }
        }

        if is_key_pressed(KeyCode::Down) || is_key_pressed(KeyCode::S) {
            self.selected = (self.selected + 1) % len;
        }
        if is_key_pressed(KeyCode::Up) || is_key_pressed(KeyCode::W) || is_key_pressed(KeyCode::Z) {
            self.selected = (self.selected + len - 1) % len;
        }

        if is_key_pressed(KeyCode::Enter) {
            return Some(self.selected);
        }
        if is_mouse_button_pressed(MouseButton::Left) {
            for i in 0..len {
                if item_rect(i).contains(mouse) {
                    self.selected = i;
                    return Some(i);
                }
            }
        }
        None
    }
}

fn draw_menu_items(items: &[String], selected: usize) {
    for (i, item) in items.iter().enumerate() {
        let r = item_rect(i);
        let baseline = item_center_y(i) + 10.0;
        if i == selected {
            draw_rectangle(r.x, r.y, r.w, r.h, Color::new(1.0, 1.0, 1.0, 0.10));
            draw_rectangle_lines(r.x, r.y, r.w, r.h, 2.0, YELLOW);
            text_centered(item, baseline, 30, YELLOW);
        } else {
            text_centered(item, baseline, 30, LIGHTGRAY);
        }
    }
}

// ---------- menu principal ----------

pub fn draw_main_menu(items: &[String], selected: usize, name: &str) {
    text_centered("INFILTRATION", screen_height() * 0.2 + 20.0, 72, WHITE);
    if !name.is_empty() {
        text_centered(
            &format!("Agent : {name}"),
            screen_height() * 0.2 + 60.0,
            26,
            LIGHTGRAY,
        );
    }
    draw_menu_items(items, selected);
    text_centered(
        "Fleches ou Z/S + Entree, ou souris",
        screen_height() - 20.0,
        20,
        GRAY,
    );
}

// ---------- écran de commandes ----------

pub fn draw_commands() {
    text_centered("COMMANDES", screen_height() * 0.2 + 20.0, 60, WHITE);

    let lines = [
        "ZQSD : se deplacer",
        "Shift : sprint",
        "Souris : viser | Clic gauche : tirer (6 charges)",
        "E (maintenu) : desamorcer la bombe",
        "Echap : pause / reprendre",
        "R : recommencer",
        "G : afficher la zone morte de la camera",
    ];
    for (i, line) in lines.iter().enumerate() {
        text_centered(line, screen_height() * 0.4 + i as f32 * 40.0, 28, LIGHTGRAY);
    }

    text_centered("Echap ou Entree : retour", screen_height() - 20.0, 20, GRAY);
}

// ---------- écran de saisie du nom ----------

pub fn draw_name_entry(name: &str) {
    veil(0.8);
    let cy = screen_height() / 2.0;

    text_centered("INFILTRATION", cy - 90.0, 70, WHITE);
    text_centered("Nom de l'agent :", cy - 30.0, 30, LIGHTGRAY);

    // boîte de saisie
    let (bw, bh) = (360.0, 50.0);
    let bx = (screen_width() - bw) / 2.0;
    let by = cy;
    draw_rectangle(bx, by, bw, bh, Color::new(1.0, 1.0, 1.0, 0.08));
    draw_rectangle_lines(bx, by, bw, bh, 2.0, WHITE);

    // curseur qui clignote (2 fois par seconde)
    let cursor = if (get_time() * 2.0) as i64 % 2 == 0 {
        "_"
    } else {
        ""
    };
    draw_text(
        format!("{name}{cursor}"),
        bx + 14.0,
        by + 34.0,
        32.0,
        YELLOW,
    );

    text_centered("Entree : valider | Echap : retour", cy + 100.0, 24, GRAY);
}

// ---------- HUD pendant la partie ----------

pub fn draw_playing(
    name: &str,
    mode: &str,
    elapsed: f32,
    countdown: Option<f32>,
    guards_left: Option<usize>,
    charges: (u32, f32),
) {
    // bandeau du haut
    draw_rectangle(
        0.0,
        0.0,
        screen_width(),
        36.0,
        Color::new(0.0, 0.0, 0.0, 0.5),
    );
    draw_text(format!("Agent : {name}"), 12.0, 25.0, 26.0, WHITE);
    text_centered(mode, 25.0, 22, LIGHTGRAY);

    match countdown {
        // mode bombe : compte à rebours, rouge clignotant sous 30 secondes
        Some(t) => {
            let urgent = t < 30.0 && (get_time() * 4.0) as i64 % 2 == 0;
            let color = if urgent { RED } else { WHITE };
            text_right(
                &format!("Explosion : {} s", t.ceil() as i32),
                12.0,
                25.0,
                26,
                color,
            );
        }
        // mode élimination : gardes restants et temps écoulé
        None => {
            let text = match guards_left {
                Some(n) => format!("Gardes : {n}   Temps : {elapsed:.1} s"),
                None => format!("Temps : {elapsed:.1} s"),
            };
            text_right(&text, 12.0, 25.0, 26, WHITE);
        }
    }

    // aide en bas à gauche
    draw_text(
        "ZQSD : bouger | Shift : sprint | Clic : tirer",
        12.0,
        screen_height() - 34.0,
        20.0,
        WHITE,
    );
    draw_text(
        "E : desamorcer | R : recommencer | Echap : pause",
        12.0,
        screen_height() - 12.0,
        20.0,
        WHITE,
    );

    draw_charges(charges.0, charges.1);
}

/// Les charges de l'arme, en bas à droite : une case pleine par charge disponible,
/// la suivante se remplit peu à peu pendant la recharge.
fn draw_charges(charges: u32, progress: f32) {
    let (w, h, gap) = (22.0, 12.0, 6.0);
    let n = MAX_CHARGES as f32;
    let total = n * w + (n - 1.0) * gap;
    let x0 = screen_width() - total - 14.0;
    let y = screen_height() - 28.0;

    draw_text("CHARGES", x0, y - 6.0, 18.0, LIGHTGRAY);
    for i in 0..MAX_CHARGES {
        let x = x0 + i as f32 * (w + gap);
        draw_rectangle(x, y, w, h, Color::new(0.0, 0.0, 0.0, 0.55));
        if i < charges {
            draw_rectangle(x + 1.0, y + 1.0, w - 2.0, h - 2.0, YELLOW);
        } else if i == charges {
            draw_rectangle(
                x + 1.0,
                y + 1.0,
                (w - 2.0) * progress,
                h - 2.0,
                Color::new(1.0, 0.6, 0.1, 0.85),
            );
        }
        draw_rectangle_lines(x, y, w, h, 1.0, WHITE);
    }
}

/// Viseur à la place du curseur de la souris.
pub fn draw_crosshair() {
    let (x, y) = mouse_position();
    draw_circle_lines(x, y, 9.0, 1.5, WHITE);
    draw_circle(x, y, 1.5, WHITE);
    for (dx, dy) in [(1.0, 0.0), (-1.0, 0.0), (0.0, 1.0), (0.0, -1.0)] {
        draw_line(
            x + dx * 12.0,
            y + dy * 12.0,
            x + dx * 17.0,
            y + dy * 17.0,
            1.5,
            WHITE,
        );
    }
}

// ---------- pause ----------

pub fn draw_pause(items: &[String], selected: usize) {
    veil(0.65);
    text_centered("PAUSE", screen_height() * 0.3, 70, WHITE);
    draw_menu_items(items, selected);
    text_centered("Echap : reprendre", screen_height() - 20.0, 20, LIGHTGRAY);
}

// ---------- écran de mort ----------

pub fn draw_dead(title: &str, name: &str, elapsed: f32) {
    veil(0.65);
    let cy = screen_height() / 2.0;

    text_centered(title, cy - 10.0, 56, RED);
    text_centered(
        &format!("Agent {name} - survie : {elapsed:.1} s"),
        cy + 40.0,
        30,
        WHITE,
    );
    text_centered("R : rejouer   |   Echap : menu", cy + 90.0, 26, LIGHTGRAY);
}

// ---------- écran de victoire ----------

pub fn draw_won(title: &str, name: &str, elapsed: f32, rank: Option<usize>) {
    veil(0.65);
    let cy = screen_height() / 2.0;

    text_centered(title, cy - 10.0, 56, GREEN);
    text_centered(
        &format!("Agent {name} - mission accomplie en {elapsed:.1} s"),
        cy + 40.0,
        28,
        WHITE,
    );
    match rank {
        Some(1) => text_centered("NOUVEAU RECORD !", cy + 80.0, 30, YELLOW),
        Some(n) => text_centered(&format!("Classement : {n}"), cy + 80.0, 26, YELLOW),
        None => {}
    }
    text_centered("R : rejouer   |   Echap : menu", cy + 125.0, 26, LIGHTGRAY);
}

// ---------- tableau des scores ----------

pub fn draw_scores(defuse: &[Entry], kill: &[Entry]) {
    text_centered("SCORES", 80.0, 60, WHITE);
    text_centered("Meilleurs temps de victoire", 112.0, 22, GRAY);

    let columns = [
        ("Desamorcer la bombe", defuse, screen_width() * 0.27),
        ("Eliminer les gardes", kill, screen_width() * 0.73),
    ];
    for (title, list, cx) in columns {
        let d = measure_text(title, None, 28, 1.0);
        draw_text(title, cx - d.width / 2.0, 170.0, 28.0, YELLOW);

        if list.is_empty() {
            let d = measure_text("Aucun score", None, 22, 1.0);
            draw_text("Aucun score", cx - d.width / 2.0, 215.0, 22.0, GRAY);
        }
        for (i, e) in list.iter().take(MAX_ENTRIES).enumerate() {
            let y = 210.0 + i as f32 * 32.0;
            let color = if i == 0 { YELLOW } else { WHITE };
            draw_text(&format!("{}. {}", i + 1, e.name), cx - 150.0, y, 24.0, color);
            let time = format!("{:.1} s", e.time);
            let d = measure_text(&time, None, 24, 1.0);
            draw_text(&time, cx + 150.0 - d.width, y, 24.0, color);
        }
    }

    text_centered("Echap ou Entree : retour", screen_height() - 20.0, 20, GRAY);
}
