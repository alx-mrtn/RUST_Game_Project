use macroquad::prelude::*;

pub const TILE: f32 = 32.0; // taille d'une case = taille de la texture

pub struct Map {
    obstacles: Vec<Rect>,
    texture: Texture2D,
}

impl Map {
    pub fn new(count: usize, avoid: Rect) -> Self {
        Self {
            obstacles: generate_obstacles(count, avoid),
            texture: make_brick_texture(),
        }
    }

    pub fn regenerate(&mut self, count: usize, avoid: Rect) {
        self.obstacles = generate_obstacles(count, avoid);
    }

    /// Vrai si un cercle (centre + rayon) touche un obstacle.
    pub fn hits_circle(&self, center: Vec2, radius: f32) -> bool {
        self.obstacles
            .iter()
            .any(|r| circle_hits_rect(center, radius, r))
    }

    pub fn draw(&self) {
        for o in &self.obstacles {
            // on répète la texture case par case
            let mut y = o.y;
            while y < o.y + o.h {
                let mut x = o.x;
                while x < o.x + o.w {
                    draw_texture(&self.texture, x, y, WHITE);
                    x += TILE;
                }
                y += TILE;
            }
        }
    }
}

/// Point du rectangle le plus proche du centre du cercle :
/// s'il est à moins d'un rayon, il y a collision.
fn circle_hits_rect(c: Vec2, radius: f32, r: &Rect) -> bool {
    let closest = vec2(
        c.x.clamp(r.x, r.x + r.w),
        c.y.clamp(r.y, r.y + r.h),
    );
    (c - closest).length_squared() < radius * radius
}

fn generate_obstacles(count: usize, avoid: Rect) -> Vec<Rect> {
    let cols = (screen_width() / TILE) as i32;
    let rows = (screen_height() / TILE) as i32;
    let mut obstacles: Vec<Rect> = Vec::new();

    while obstacles.len() < count {
        // taille et position alignées sur la grille
        let w = rand::gen_range(1, 4) as f32 * TILE;
        let h = rand::gen_range(1, 4) as f32 * TILE;
        let x = rand::gen_range(0, cols - 3) as f32 * TILE;
        let y = rand::gen_range(0, rows - 3) as f32 * TILE;
        let rect = Rect::new(x, y, w, h);

        // pas d'obstacle sur la zone de départ ni sur un autre obstacle
        if rect.overlaps(&avoid) || obstacles.iter().any(|o| o.overlaps(&rect)) {
            continue;
        }
        obstacles.push(rect);
    }
    obstacles
}

/// Texture de brique dessinée par code (remplaçable par load_texture).
fn make_brick_texture() -> Texture2D {
    let size = TILE as u16;
    let mut img = Image::gen_image_color(size, size, BLACK);

    for y in 0..size as u32 {
        for x in 0..size as u32 {
            let offset = if (y / 8) % 2 == 0 { 0 } else { 8 };
            let is_joint = y % 8 == 0 || (x + offset) % 16 == 0;

            let color = if is_joint {
                Color::from_rgba(60, 60, 60, 255)
            } else {
                let n = rand::gen_range(0u8, 25);
                Color::from_rgba(140 + n, 70 + n / 2, 50, 255)
            };
            img.set_pixel(x, y, color);
        }
    }

    let tex = Texture2D::from_image(&img);
    tex.set_filter(FilterMode::Nearest);
    tex
}
