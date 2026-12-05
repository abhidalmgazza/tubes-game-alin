mod linalg;

use linalg::{trainer_can_see, Vec2};
use serde::{Deserialize, Serialize};
use wasm_bindgen::prelude::*;

const WIDTH: usize = 240;
const HEIGHT: usize = 160;
const BTN_UP: u8 = 1 << 0;
const BTN_DOWN: u8 = 1 << 1;
const BTN_LEFT: u8 = 1 << 2;
const BTN_RIGHT: u8 = 1 << 3;

// 0 = Rumput, 1 = Dinding, 2 = Lantai Es, 3 = Zona Angin / Arus
const MAP: [[u8; 15]; 10] = [
    [1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1],
    [1, 0, 0, 2, 2, 2, 1, 0, 0, 0, 3, 3, 0, 0, 1],
    [1, 0, 2, 2, 1, 2, 2, 0, 1, 0, 3, 3, 0, 0, 1],
    [1, 0, 2, 2, 2, 2, 2, 0, 0, 0, 1, 0, 0, 0, 1],
    [1, 0, 0, 1, 2, 2, 0, 1, 0, 0, 0, 0, 0, 0, 1],
    [1, 1, 0, 0, 0, 0, 0, 0, 0, 3, 3, 3, 0, 0, 1],
    [1, 0, 0, 1, 0, 3, 3, 3, 1, 3, 3, 3, 0, 0, 1],
    [1, 0, 0, 1, 0, 3, 3, 3, 0, 0, 1, 0, 0, 0, 1],
    [1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1],
    [1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1],
];

struct Trainer {
    pos: Vec2,
    dir: Vec2,
    p1: Vec2,
    p2: Vec2,
    to_p2: bool,
    speed: f32,
    range: f32,
    fov_degrees: f32,
    spotted: bool,
}

#[allow(dead_code)]
#[derive(Serialize, Deserialize)]
pub struct SaveState {
    pub pos_x: f32,
    pub pos_y: f32,
    pub map_id: String,
}

#[wasm_bindgen]
pub struct GameEngine {
    buffer: Vec<u8>,
    player_pos: Vec2,
    player_vel: Vec2,
    trainers: Vec<Trainer>,
    was_spotted: bool,
    spotted_count: u32,
    distance_walked: f32,
    input_mask: u8,
}

#[wasm_bindgen]
impl GameEngine {
    #[wasm_bindgen(constructor)]
    pub fn new(pos_x: f32, pos_y: f32) -> Self {
        let trainers = vec![
            Trainer {
                pos: Vec2::new(208.0, 32.0),
                dir: Vec2::new(0.0, 1.0),
                p1: Vec2::new(208.0, 32.0),
                p2: Vec2::new(208.0, 96.0),
                to_p2: true,
                speed: 0.6,
                range: 72.0,
                fov_degrees: 55.0,
                spotted: false,
            },
            Trainer {
                pos: Vec2::new(144.0, 128.0),
                dir: Vec2::new(1.0, 0.0),
                p1: Vec2::new(144.0, 128.0),
                p2: Vec2::new(208.0, 128.0),
                to_p2: true,
                speed: 0.5,
                range: 68.0,
                fov_degrees: 85.0,
                spotted: false,
            },
            Trainer {
                pos: Vec2::new(16.0, 16.0),
                dir: Vec2::new(0.0, 1.0),
                p1: Vec2::new(16.0, 16.0),
                p2: Vec2::new(16.0, 64.0),
                to_p2: true,
                speed: 0.45,
                range: 64.0,
                fov_degrees: 45.0,
                spotted: false,
            },
        ];
        let mut engine = Self {
            buffer: vec![0; WIDTH * HEIGHT * 4],
            player_pos: Vec2::new(pos_x, pos_y),
            player_vel: Vec2::new(0.0, 0.0),
            trainers,
            was_spotted: false,
            spotted_count: 0,
            distance_walked: 0.0,
            input_mask: 0,
        };
        engine.render();
        engine
    }

    pub fn set_input(&mut self, mask: u8) {
        self.input_mask = mask;
    }

    pub fn get_buffer_ptr(&self) -> *const u8 {
        self.buffer.as_ptr()
    }

    pub fn is_spotted(&self) -> bool {
        self.trainers.iter().any(|t| t.spotted)
    }

    pub fn get_pos_x(&self) -> f32 {
        self.player_pos.x
    }

    pub fn get_pos_y(&self) -> f32 {
        self.player_pos.y
    }

    pub fn get_spotted_count(&self) -> u32 {
        self.spotted_count
    }

    pub fn get_distance_walked(&self) -> f32 {
        self.distance_walked
    }

    pub fn set_stats(&mut self, spotted_count: u32, distance_walked: f32) {
        self.spotted_count = spotted_count;
        self.distance_walked = distance_walked;
    }

    pub fn update(&mut self) {
        let mut input = Vec2::new(0.0, 0.0);
        if self.input_mask & BTN_UP != 0 {
            input.y -= 1.0;
        }
        if self.input_mask & BTN_DOWN != 0 {
            input.y += 1.0;
        }
        if self.input_mask & BTN_LEFT != 0 {
            input.x -= 1.0;
        }
        if self.input_mask & BTN_RIGHT != 0 {
            input.x += 1.0;
        }

        let tile = self.tile_at(self.player_pos.x + 8.0, self.player_pos.y + 8.0);
        if tile == 2 {
            if input.norm() > 0.0 {
                let target = input.normalize().scale(1.6);
                self.player_vel = self.player_vel.add(target.sub(self.player_vel).scale(0.1));
            }
        } else if tile == 3 {
            let wind = Vec2::new(0.55, 0.0);
            self.player_vel = input.normalize().scale(1.4).add(wind);
        } else {
            self.player_vel = input.normalize().scale(1.5);
        }

        let mut next = self.player_pos.add(self.player_vel);
        if self.hits_wall(next.x, self.player_pos.y) {
            self.player_vel = self.player_vel.slide_along_wall(Vec2::new(1.0, 0.0));
            next.x = self.player_pos.x;
        }
        if self.hits_wall(next.x, next.y) {
            self.player_vel = self.player_vel.slide_along_wall(Vec2::new(0.0, 1.0));
            next.y = self.player_pos.y;
        }
        self.distance_walked += next.sub(self.player_pos).norm();
        self.player_pos = next;

        for trainer in &mut self.trainers {
            if trainer.speed > 0.0 {
                let target = if trainer.to_p2 { trainer.p2 } else { trainer.p1 };
                let diff = target.sub(trainer.pos);
                let dist = diff.norm();
                if dist <= trainer.speed {
                    trainer.pos = target;
                    trainer.to_p2 = !trainer.to_p2;
                    let next_target = if trainer.to_p2 { trainer.p2 } else { trainer.p1 };
                    let next_dir = next_target.sub(trainer.pos).normalize();
                    if next_dir.norm() > 0.0 {
                        trainer.dir = next_dir;
                    }
                } else {
                    let dir = diff.normalize();
                    trainer.dir = dir;
                    trainer.pos = trainer.pos.add(dir.scale(trainer.speed));
                }
            }
            trainer.spotted = trainer_can_see(
                trainer.pos,
                trainer.dir,
                self.player_pos,
                trainer.range,
                trainer.fov_degrees,
            );
        }

        let spotted_now = self.is_spotted();
        if !self.was_spotted && spotted_now {
            self.spotted_count += 1;
        }
        self.was_spotted = spotted_now;

        self.render();
    }

    fn tile_at(&self, px: f32, py: f32) -> u8 {
        let tx = (px.floor() as i32).div_euclid(16).clamp(0, 14) as usize;
        let ty = (py.floor() as i32).div_euclid(16).clamp(0, 9) as usize;
        MAP[ty][tx]
    }

    fn is_solid(&self, px: f32, py: f32) -> bool {
        self.tile_at(px, py) == 1
    }

    fn hits_wall(&self, x: f32, y: f32) -> bool {
        let min_x = x + 2.0;
        let max_x = x + 13.9;
        let min_y = y + 2.0;
        let max_y = y + 13.9;
        self.is_solid(min_x, min_y)
            || self.is_solid(max_x, min_y)
            || self.is_solid(min_x, max_y)
            || self.is_solid(max_x, max_y)
    }

    fn draw_rect(&mut self, x: i32, y: i32, w: i32, h: i32, rgba: [u8; 4]) {
        for dy in 0..h {
            for dx in 0..w {
                let (px, py) = (x + dx, y + dy);
                if px >= 0 && px < WIDTH as i32 && py >= 0 && py < HEIGHT as i32 {
                    let idx = ((py as usize) * WIDTH + (px as usize)) * 4;
                    self.buffer[idx..idx + 4].copy_from_slice(&rgba);
                }
            }
        }
    }

    fn blend_pixel(&mut self, px: i32, py: i32, rgb: [u8; 3], alpha_num: u16, alpha_den: u16) {
        if px < 0 || px >= WIDTH as i32 || py < 0 || py >= HEIGHT as i32 {
            return;
        }
        let idx = ((py as usize) * WIDTH + (px as usize)) * 4;
        let inv = alpha_den - alpha_num;
        for c in 0..3 {
            let blended = (self.buffer[idx + c] as u16 * inv + rgb[c] as u16 * alpha_num) / alpha_den;
            self.buffer[idx + c] = blended as u8;
        }
    }

    fn draw_fov_cone(&mut self, pos: Vec2, dir: Vec2, range: f32, fov_degrees: f32, spotted: bool) {
        let center = Vec2::new(pos.x + 8.0, pos.y + 8.0);
        let r = range.ceil() as i32;
        let min_x = (center.x as i32 - r).max(0);
        let max_x = (center.x as i32 + r).min(WIDTH as i32 - 1);
        let min_y = (center.y as i32 - r).max(0);
        let max_y = (center.y as i32 + r).min(HEIGHT as i32 - 1);
        let (tint, num, den) = if spotted {
            ([255, 65, 65], 1, 3)
        } else {
            ([255, 225, 90], 1, 4)
        };

        for py in min_y..=max_y {
            for px in min_x..=max_x {
                if trainer_can_see(center, dir, Vec2::new(px as f32 + 0.5, py as f32 + 0.5), range, fov_degrees) {
                    self.blend_pixel(px, py, tint, num, den);
                }
            }
        }
    }

    fn render(&mut self) {
        for ty in 0..10 {
            for tx in 0..15 {
                let (x, y) = (tx as i32 * 16, ty as i32 * 16);
                match MAP[ty][tx] {
                    1 => {
                        self.draw_rect(x, y, 16, 16, [38, 78, 48, 255]);
                        self.draw_rect(x, y, 16, 2, [58, 110, 70, 255]);
                        self.draw_rect(x, y, 2, 16, [58, 110, 70, 255]);
                        self.draw_rect(x, y + 14, 16, 2, [24, 52, 32, 255]);
                        self.draw_rect(x + 14, y, 2, 16, [24, 52, 32, 255]);
                        self.draw_rect(x + 4, y + 4, 8, 8, [46, 92, 58, 255]);
                    }
                    2 => {
                        self.draw_rect(x, y, 16, 16, [165, 225, 250, 255]);
                        self.draw_rect(x, y, 16, 1, [140, 205, 235, 255]);
                        self.draw_rect(x, y, 1, 16, [140, 205, 235, 255]);
                        self.draw_rect(x + 3, y + 3, 4, 1, [215, 246, 255, 255]);
                        self.draw_rect(x + 9, y + 10, 4, 1, [215, 246, 255, 255]);
                    }
                    3 => {
                        self.draw_rect(x, y, 16, 16, [72, 175, 198, 255]);
                        self.draw_rect(x, y, 16, 1, [54, 148, 170, 255]);
                        // Garis arus / panah angin ke kanan
                        self.draw_rect(x + 2, y + 4, 7, 1, [145, 230, 245, 255]);
                        self.draw_rect(x + 8, y + 3, 2, 1, [145, 230, 245, 255]);
                        self.draw_rect(x + 8, y + 5, 2, 1, [145, 230, 245, 255]);
                        self.draw_rect(x + 5, y + 11, 7, 1, [145, 230, 245, 255]);
                        self.draw_rect(x + 11, y + 10, 2, 1, [145, 230, 245, 255]);
                        self.draw_rect(x + 11, y + 12, 2, 1, [145, 230, 245, 255]);
                    }
                    _ => {
                        self.draw_rect(x, y, 16, 16, [126, 196, 96, 255]);
                        if (tx + ty) % 2 == 0 {
                            self.draw_rect(x + 4, y + 5, 2, 2, [108, 178, 80, 255]);
                            self.draw_rect(x + 11, y + 11, 2, 2, [108, 178, 80, 255]);
                        }
                    }
                }
            }
        }

        // Visualisasi kerucut pandang (FOV) setiap Trainer di lantai
        for i in 0..self.trainers.len() {
            let (pos, dir, range, fov, spotted) = {
                let t = &self.trainers[i];
                (t.pos, t.dir, t.range, t.fov_degrees, t.spotted)
            };
            self.draw_fov_cone(pos, dir, range, fov, spotted);
        }

        for i in 0..self.trainers.len() {
            let (tx, ty, dir_x, dir_y, spotted) = {
                let t = &self.trainers[i];
                (t.pos.x as i32, t.pos.y as i32, t.dir.x, t.dir.y, t.spotted)
            };
            self.draw_rect(tx + 1, ty + 1, 14, 14, [24, 32, 68, 255]);
            self.draw_rect(tx + 2, ty + 2, 12, 12, [40, 80, 220, 255]);
            // Indikator arah hadap Trainer
            let face_x = tx + 7 + (dir_x * 4.0) as i32;
            let face_y = ty + 7 + (dir_y * 4.0) as i32;
            self.draw_rect(face_x, face_y, 2, 2, [255, 235, 120, 255]);

            if spotted {
                self.draw_rect(tx + 6, ty - 12, 4, 8, [255, 50, 50, 255]);
                self.draw_rect(tx + 6, ty - 2, 4, 2, [255, 50, 50, 255]);
            }
        }
        let (px, py) = (self.player_pos.x as i32, self.player_pos.y as i32);
        self.draw_rect(px + 1, py + 1, 14, 14, [60, 20, 25, 255]);
        self.draw_rect(px + 2, py + 2, 12, 12, [225, 55, 55, 255]);
    }
}
