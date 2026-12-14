// La bombe du mode "Desamorcer la bombe" : un bloc de 2x2 cases (texture 64x64)
// qu'on désamorce en MAINTENANT la touche E à proximité.
use crate::map::TILE;
use macroquad::prelude::*;

/// Temps de maintien nécessaire pour désamorcer (en secondes).
const DEFUSE_TIME: f32 = 3.0;
/// Distance max (centre à centre) pour pouvoir désamorcer.
const INTERACT_RADIUS: f32 = 56.0;
/// Côté de la bombe en pixels : 2 cases.
const SIZE: f32 = 2.0 * TILE;
/// Position de la diode dans la texture (depuis le coin haut-gauche).
const LED_X: f32 = 12.0;
const LED_Y: f32 = 8.0;

pub struct Bomb {
    pos: Vec2,     // centre de la bombe, en pixels monde
    progress: f32, // 0.0 = armée, 1.0 = désamorcée
    texture: Texture2D,
}

impl Bomb {
    pub fn new(pos: Vec2) -> Self {
        let texture = Texture2D::from_file_with_format(include_bytes!("../assets/bomb.png"), None);
        texture.set_filter(FilterMode::Nearest); // pixels nets
        Self {
            pos,
            progress: 0.0,
            texture,
        }
    }

    /// Nouvelle partie : la bombe change de place et se réarme.
    pub fn reset(&mut self, pos: Vec2) {
        self.pos = pos;
        self.progress = 0.0;
    }

    fn is_player_near(&self, player: Vec2) -> bool {
        (player - self.pos).length() < INTERACT_RADIUS
    }

    /// Vrai si le joueur est en train de désamorcer (près de la bombe, E maintenu).
    /// Le jeu s'en sert pour l'immobiliser.
    pub fn is_defusing(&self, player: Vec2) -> bool {
        self.is_player_near(player) && is_key_down(KeyCode::E)
    }

    /// Fait avancer le désamorçage. Renvoie `true` quand la bombe est désamorcée.
    /// Si on lâche E ou qu'on s'éloigne, la progression redescend.
    pub fn update(&mut self, player: Vec2, dt: f32) -> bool {
        if self.is_defusing(player) {
            self.progress += dt / DEFUSE_TIME;
        } else {
            self.progress = (self.progress - dt / DEFUSE_TIME).max(0.0);
        }
        self.progress >= 1.0
    }

    /// Dessin dans le monde (coordonnées monde, avec la caméra).
    pub fn draw(&self, player: Vec2) {
        let top_left = self.pos - vec2(SIZE / 2.0, SIZE / 2.0);
        draw_texture(&self.texture, top_left.x, top_left.y, WHITE);

        // diode qui clignote 2 fois par seconde
        if (get_time() * 2.0) as i64 % 2 == 0 {
            let led = top_left + vec2(LED_X, LED_Y);
            draw_circle(led.x, led.y, 5.0, Color::new(1.0, 0.1, 0.1, 0.25));
            draw_circle(led.x, led.y, 2.5, Color::new(1.0, 0.25, 0.2, 1.0));
        }

        // invite "E : desamorcer" quand on est à portée
        if self.is_player_near(player) && self.progress < 1.0 {
            let text = "E : desamorcer";
            let d = measure_text(text, None, 20, 1.0);
            draw_text(
                text,
                self.pos.x - d.width / 2.0,
                top_left.y - 18.0,
                20.0,
                WHITE,
            );
        }

        // barre de progression
        if self.progress > 0.0 {
            let p = self.progress.min(1.0);
            let (bx, by, bw, bh) = (self.pos.x - SIZE / 2.0, top_left.y - 14.0, SIZE, 8.0);
            draw_rectangle(bx, by, bw, bh, Color::new(0.0, 0.0, 0.0, 0.75));
            draw_rectangle(
                bx + 1.0,
                by + 1.0,
                (bw - 2.0) * p,
                bh - 2.0,
                Color::new(1.0 - p, p, 0.2, 1.0),
            );
            draw_rectangle_lines(bx, by, bw, bh, 1.0, WHITE);
        }
    }
}
