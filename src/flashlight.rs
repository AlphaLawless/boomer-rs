pub const INITIAL_DELTA_RADIUS: f32 = 250.0;
const DELTA_RADIUS_DECELERATION: f32 = 10.0;

#[derive(Debug, Clone)]
pub struct Flashlight {
    pub is_enabled: bool,
    pub shadow: f32,
    pub radius: f32,
    pub delta_radius: f32,
}

impl Default for Flashlight {
    fn default() -> Self {
        Self::new(200.0)
    }
}

impl Flashlight {
    pub fn new(radius: f32) -> Self {
        Self {
            is_enabled: false,
            shadow: 0.0,
            radius,
            delta_radius: 0.0,
        }
    }

    pub fn update(&mut self, dt: f32) {
        // Update radius with deceleration
        if self.delta_radius.abs() > 1.0 {
            self.radius = (self.radius + self.delta_radius * dt).max(0.0);
            self.delta_radius -= self.delta_radius * DELTA_RADIUS_DECELERATION * dt;
        }

        // Animate shadow fade in/out
        if self.is_enabled {
            self.shadow = (self.shadow + 6.0 * dt).min(0.8);
        } else {
            self.shadow = (self.shadow - 6.0 * dt).max(0.0);
        }
    }

    pub fn toggle(&mut self) {
        self.is_enabled = !self.is_enabled;
    }

    pub fn adjust_radius(&mut self, increase: bool) {
        if increase {
            self.delta_radius += INITIAL_DELTA_RADIUS;
        } else {
            self.delta_radius -= INITIAL_DELTA_RADIUS;
        }
    }
}
