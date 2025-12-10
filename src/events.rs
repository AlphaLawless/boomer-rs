use glam::Vec2;
use winit::event::{ElementState, MouseButton, MouseScrollDelta};
use winit::keyboard::{KeyCode, ModifiersState};

use crate::config::Config;
use crate::flashlight::Flashlight;
use crate::navigation::{Camera, Mouse};

pub struct InputState {
    pub modifiers: ModifiersState,
    pub quitting: bool,
    pub config_reload_requested: bool,
}

impl Default for InputState {
    fn default() -> Self {
        Self {
            modifiers: ModifiersState::empty(),
            quitting: false,
            config_reload_requested: false,
        }
    }
}

impl InputState {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn handle_key(
        &mut self,
        key: KeyCode,
        state: ElementState,
        camera: &mut Camera,
        flashlight: &mut Flashlight,
        config: &Config,
        mouse: &Mouse,
    ) {
        if state != ElementState::Pressed {
            return;
        }

        match key {
            KeyCode::Equal => {
                self.handle_scroll(true, camera, flashlight, config, mouse);
            }
            KeyCode::Minus => {
                self.handle_scroll(false, camera, flashlight, config, mouse);
            }
            KeyCode::Digit0 => {
                camera.reset();
            }
            KeyCode::KeyQ | KeyCode::Escape => {
                self.quitting = true;
            }
            KeyCode::KeyR => {
                if self.modifiers.control_key() {
                    log::info!("Shader reload requested (not implemented in release)");
                } else {
                    self.config_reload_requested = true;
                }
            }
            KeyCode::KeyF => {
                flashlight.toggle();
            }
            _ => {}
        }
    }

    #[allow(clippy::unused_self)]
    pub fn handle_mouse_button(
        &mut self,
        button: MouseButton,
        state: ElementState,
        camera: &mut Camera,
        mouse: &mut Mouse,
    ) {
        if button == MouseButton::Left {
            if state == ElementState::Pressed {
                mouse.drag = true;
                camera.velocity = Vec2::ZERO;
            } else {
                mouse.drag = false;
            }
        }
    }

    pub fn handle_mouse_move(
        &self,
        position: Vec2,
        camera: &mut Camera,
        mouse: &mut Mouse,
    ) {
        mouse.update_position(position);

        if mouse.drag {
            camera.apply_drag(mouse);
        }
    }

    pub fn handle_scroll(
        &self,
        is_up: bool,
        camera: &mut Camera,
        flashlight: &mut Flashlight,
        config: &Config,
        mouse: &Mouse,
    ) {
        if self.modifiers.control_key() && flashlight.is_enabled {
            flashlight.adjust_radius(is_up);
        } else {
            camera.zoom(config.scroll_speed, is_up, mouse.curr);
        }
    }

    pub fn handle_scroll_delta(
        &self,
        delta: MouseScrollDelta,
        camera: &mut Camera,
        flashlight: &mut Flashlight,
        config: &Config,
        mouse: &Mouse,
    ) {
        let is_up = match delta {
            MouseScrollDelta::LineDelta(_, y) => y > 0.0,
            MouseScrollDelta::PixelDelta(pos) => pos.y > 0.0,
        };
        self.handle_scroll(is_up, camera, flashlight, config, mouse);
    }

    pub fn handle_modifiers(&mut self, modifiers: ModifiersState) {
        self.modifiers = modifiers;
    }
}
