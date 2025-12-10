use glam::Vec2;

use crate::config::Config;

const VELOCITY_THRESHOLD: f32 = 15.0;

#[derive(Debug, Clone)]
pub struct Mouse {
    pub curr: Vec2,
    pub prev: Vec2,
    pub drag: bool,
}

impl Mouse {
    pub fn new(initial_pos: Vec2) -> Self {
        Self {
            curr: initial_pos,
            prev: initial_pos,
            drag: false,
        }
    }

    pub fn update_position(&mut self, pos: Vec2) {
        self.prev = self.curr;
        self.curr = pos;
    }
}

#[derive(Debug, Clone)]
pub struct Camera {
    pub position: Vec2,
    pub velocity: Vec2,
    pub scale: f32,
    pub delta_scale: f32,
    pub scale_pivot: Vec2,
}

impl Default for Camera {
    fn default() -> Self {
        Self {
            position: Vec2::ZERO,
            velocity: Vec2::ZERO,
            scale: 1.0,
            delta_scale: 0.0,
            scale_pivot: Vec2::ZERO,
        }
    }
}

impl Camera {
    pub fn new() -> Self {
        Self::default()
    }

    /// Convert screen coordinates to world coordinates
    pub fn world(&self, v: Vec2) -> Vec2 {
        v / self.scale
    }

    pub fn update(&mut self, config: &Config, dt: f32, mouse: &Mouse, window_size: Vec2) {
        // Handle scaling with pivot
        if self.delta_scale.abs() > 0.5 {
            let p0 = (self.scale_pivot - (window_size * 0.5)) / self.scale;
            self.scale = (self.scale + self.delta_scale * dt).max(config.min_scale);
            let p1 = (self.scale_pivot - (window_size * 0.5)) / self.scale;
            self.position += p0 - p1;

            self.delta_scale -= self.delta_scale * dt * config.scale_friction;
        }

        // Handle inertial movement when not dragging
        if !mouse.drag && self.velocity.length() > VELOCITY_THRESHOLD {
            self.position += self.velocity * dt;
            self.velocity -= self.velocity * dt * config.drag_friction;
        }
    }

    pub fn reset(&mut self) {
        self.scale = 1.0;
        self.delta_scale = 0.0;
        self.position = Vec2::ZERO;
        self.velocity = Vec2::ZERO;
    }

    pub fn apply_drag(&mut self, mouse: &Mouse) {
        let delta = self.world(mouse.prev) - self.world(mouse.curr);
        self.position += delta;
        self.velocity = delta * 60.0; // Assuming 60 FPS
    }

    pub fn zoom(&mut self, scroll_speed: f32, is_zoom_in: bool, pivot: Vec2) {
        if is_zoom_in {
            self.delta_scale += scroll_speed;
        } else {
            self.delta_scale -= scroll_speed;
        }
        self.scale_pivot = pivot;
    }
}
