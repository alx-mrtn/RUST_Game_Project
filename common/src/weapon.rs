// L'arme du joueur : 6 charges qui reviennent toutes seules, un laser de visée
// et un tir instantané (hitscan).
//
// Pour l'instant un tir ne fait que laisser une trace : les dégâts sur les gardes
// seront branchés plus tard à partir du `Shot` renvoyé par `try_fire`.
use crate::map::Map;
use macroquad::prelude::*;

/// Nombre maximal de charges.
pub const MAX_CHARGES: u32 = 6;
/// Secondes nécessaires pour récupérer UNE charge.
const RECHARGE_TIME: f32 = 1.5;
/// Délai minimal entre deux tirs.
const FIRE_COOLDOWN: f32 = 0.25;
/// Portée du laser et des tirs, en pixels.
const LASER_RANGE: f32 = 800.0;
/// Longueur du canon au-delà du corps du joueur.
const BARREL_LENGTH: f32 = 16.0;
const FLASH_TIME: f32 = 0.06;
const TRACER_TIME: f32 = 0.12;

/// Un tir effectué : d'où il part, dans quelle direction, et où il s'arrête (premier mur).
/// C'est ce qu'il faudra comparer aux positions des gardes pour savoir qui est touché.
// Les champs seront lus quand les degats sur les gardes seront branches : retirer l'allow alors.
#[allow(dead_code)]
#[derive(Clone, Copy)]
pub struct Shot {
    pub origin: Vec2,
    pub dir: Vec2, // vecteur unitaire
    pub end: Vec2,
}

#[allow(dead_code)]
impl Shot {
    /// Distance parcourue avant le mur : un garde plus proche que ça peut être touché.
    pub fn length(&self) -> f32 {
        (self.end - self.origin).length()
    }
}

pub struct Weapon {
    charges: u32,
    recharge: f32,                // progression vers la prochaine charge, en secondes
    cooldown: f32,                // temps restant avant de pouvoir retirer
    flash: f32,                   // temps restant de l'éclair au bout du canon
    tracer: Option<(Vec2, Vec2)>, // dernier trait de tir (départ, arrivée)
    tracer_time: f32,
}

impl Weapon {
    pub fn new() -> Self {
        Self {
            charges: MAX_CHARGES,
            recharge: 0.0,
            cooldown: 0.0,
            flash: 0.0,
            tracer: None,
            tracer_time: 0.0,
        }
    }

    pub fn charges(&self) -> u32 {
        self.charges
    }

    /// Avancement (0.0 à 1.0) de la charge en cours de récupération, pour le HUD.
    pub fn recharge_progress(&self) -> f32 {
        (self.recharge / RECHARGE_TIME).min(1.0)
    }

    /// À appeler à chaque frame : recharge, cadence et effets visuels.
    pub fn update(&mut self, dt: f32) {
        self.cooldown = (self.cooldown - dt).max(0.0);
        self.flash = (self.flash - dt).max(0.0);
        self.tracer_time = (self.tracer_time - dt).max(0.0);

        if self.charges < MAX_CHARGES {
            self.recharge += dt;
            if self.recharge >= RECHARGE_TIME {
                self.charges += 1;
                self.recharge = 0.0;
            }
        } else {
            self.recharge = 0.0;
        }
    }

    /// Tire si une charge est disponible et si la cadence le permet.
    /// `pos` = centre du joueur, `dir` = direction visée (unitaire), `radius` = rayon du joueur.
    pub fn try_fire(&mut self, pos: Vec2, dir: Vec2, radius: f32, map: &Map) -> Option<Shot> {
        if self.charges == 0 || self.cooldown > 0.0 || dir == Vec2::ZERO {
            return None;
        }
        self.charges -= 1;
        self.cooldown = FIRE_COOLDOWN;
        self.flash = FLASH_TIME;

        // Le rayon part du CENTRE du joueur : même collé à un mur, on ne tire pas à travers.
        let end = map.raycast(pos, dir, LASER_RANGE);
        self.tracer = Some((laser_start(pos, dir, radius, end), end));
        self.tracer_time = TRACER_TIME;

        Some(Shot {
            origin: pos,
            dir,
            end,
        })
    }

    /// Dessine le canon, le laser de visée et les effets de tir.
    pub fn draw(&self, pos: Vec2, dir: Vec2, radius: f32, map: &Map) {
        let muzzle = muzzle(pos, dir, radius);

        // canon
        let barrel_start = pos + dir * (radius - 2.0);
        draw_line(
            barrel_start.x,
            barrel_start.y,
            muzzle.x,
            muzzle.y,
            5.0,
            Color::from_rgba(40, 42, 48, 255),
        );

        // laser de visée : rouge, grisé quand il n'y a plus de charge
        let end = map.raycast(pos, dir, LASER_RANGE);
        let start = laser_start(pos, dir, radius, end);
        let color = if self.charges > 0 {
            Color::new(1.0, 0.1, 0.1, 0.75)
        } else {
            Color::new(0.6, 0.6, 0.6, 0.4)
        };
        draw_line(start.x, start.y, end.x, end.y, 1.5, color);
        draw_circle(end.x, end.y, 3.0, color);

        // trait du dernier tir, qui s'estompe
        if let Some((from, to)) = self.tracer
            && self.tracer_time > 0.0
        {
            let alpha = self.tracer_time / TRACER_TIME;
            draw_line(
                from.x,
                from.y,
                to.x,
                to.y,
                3.0,
                Color::new(1.0, 0.95, 0.6, alpha),
            );
            draw_circle(
                to.x,
                to.y,
                2.0 + 4.0 * alpha,
                Color::new(1.0, 0.8, 0.3, alpha),
            );
        }

        // éclair au bout du canon
        if self.flash > 0.0 {
            draw_circle(muzzle.x, muzzle.y, 7.0, Color::new(1.0, 0.9, 0.4, 0.9));
        }
    }
}

/// Bout du canon.
fn muzzle(pos: Vec2, dir: Vec2, radius: f32) -> Vec2 {
    pos + dir * (radius + BARREL_LENGTH)
}

/// Le laser part du bout du canon, sauf si un mur est plus proche (joueur collé au mur).
fn laser_start(pos: Vec2, dir: Vec2, radius: f32, end: Vec2) -> Vec2 {
    let muzzle = muzzle(pos, dir, radius);
    if (end - pos).length() < (muzzle - pos).length() {
        end
    } else {
        muzzle
    }
}
