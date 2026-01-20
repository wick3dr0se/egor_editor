mod input;
mod view;

use crate::input::DragMode;

use egor::{
    app::{App, FrameContext, egui},
    math::Vec2,
    render::Color,
};
use egor_scene::{ObjectKind, Scene, Transform};

#[derive(Clone, Debug)]
pub enum Shape {
    Rect {
        size: Vec2,
        color: Color,
    },
    Polygon {
        radius: f32,
        color: Color,
        sides: usize,
    },
}

#[derive(Clone)]
pub struct Object {
    pub id: u64,
    pub shape: Shape,
    pub pos: Vec2,
    pub rotation: f32,
    pub scale: f32,
    pub z: i32,
}

impl Object {
    pub fn contains_point(&self, point: Vec2) -> bool {
        match &self.shape {
            Shape::Rect { size, .. } => {
                let half = *size * self.scale / 2.0;
                (point.x - self.pos.x).abs() < half.x && (point.y - self.pos.y).abs() < half.y
            }
            Shape::Polygon { radius, .. } => (self.pos - point).length() < *radius * self.scale,
        }
    }
}

#[derive(Clone)]
pub enum Command {
    Move { id: u64, from: Vec2, to: Vec2 },
    Rotate { id: u64, from: f32, to: f32 },
    Scale { id: u64, from: f32, to: f32 },
    Add(Object),
    Delete(Object),
}

pub struct State {
    pub objects: Vec<Object>,
    pub selected: Option<u64>,
    pub drag_mode: DragMode,
    pub undo: Vec<Command>,
    pub redo: Vec<Command>,
    pub next_id: u64,
    pub inspector: bool,
    pub camera_zoom: f32,
    pub camera_pos: Vec2,
}

impl State {
    pub fn new() -> Self {
        Self {
            objects: vec![],
            selected: None,
            drag_mode: DragMode::None,
            undo: vec![],
            redo: vec![],
            next_id: 1,
            inspector: true,
            camera_zoom: 1.0,
            camera_pos: Vec2::ZERO,
        }
    }

    pub fn add(&mut self, shape: Shape, pos: Vec2) {
        let obj = Object {
            id: self.next_id,
            shape,
            pos,
            rotation: 0.0,
            scale: 1.0,
            z: 0,
        };
        self.next_id += 1;
        self.objects.push(obj.clone());
        self.undo.push(Command::Add(obj));
        self.redo.clear();
    }

    pub fn delete_selected(&mut self) {
        if let Some(id) = self.selected {
            if let Some(idx) = self.objects.iter().position(|o| o.id == id) {
                let obj = self.objects.remove(idx);
                self.undo.push(Command::Delete(obj));
                self.redo.clear();
                self.selected = None;
            }
        }
    }

    pub fn find_mut(&mut self, id: u64) -> Option<&mut Object> {
        self.objects.iter_mut().find(|o| o.id == id)
    }

    pub fn exec(&mut self, cmd: Command, fwd: bool) {
        match cmd {
            Command::Move { id, from, to } => {
                if let Some(o) = self.find_mut(id) {
                    o.pos = if fwd { to } else { from };
                }
            }
            Command::Rotate { id, from, to } => {
                if let Some(o) = self.find_mut(id) {
                    o.rotation = if fwd { to } else { from };
                }
            }
            Command::Scale { id, from, to } => {
                if let Some(o) = self.find_mut(id) {
                    o.scale = if fwd { to } else { from };
                }
            }
            Command::Add(obj) => {
                if fwd {
                    self.objects.push(obj)
                } else {
                    self.objects.retain(|o| o.id != obj.id)
                }
            }
            Command::Delete(obj) => {
                if fwd {
                    self.objects.retain(|o| o.id != obj.id)
                } else {
                    self.objects.push(obj)
                }
            }
        }
    }

    pub fn to_scene(&self) -> Scene {
        Scene {
            objects: self
                .objects
                .iter()
                .map(|o| egor_scene::Object {
                    id: o.id,
                    transform: Transform {
                        position: egor_scene::Vec2 {
                            x: o.pos.x,
                            y: o.pos.y,
                        },
                        rotation: o.rotation,
                        scale: egor_scene::Vec2 {
                            x: o.scale,
                            y: o.scale,
                        },
                        z: o.z,
                    },
                    kind: match &o.shape {
                        Shape::Rect { size, color } => {
                            let [r, g, b, a] = color.components();

                            ObjectKind::Rect {
                                size: egor_scene::Vec2 {
                                    x: size.x,
                                    y: size.y,
                                },
                                color: egor_scene::Color { r, g, b, a },
                            }
                        }

                        Shape::Polygon {
                            radius,
                            color,
                            sides,
                        } => {
                            let [r, g, b, a] = color.components();

                            ObjectKind::Circle {
                                radius: *radius,
                                color: egor_scene::Color { r, g, b, a },
                                sides: *sides,
                            }
                        }
                    },
                })
                .collect(),
        }
    }
}

fn main() {
    let mut state = State::new();

    App::new().title("Egor Editor").run(
        move |FrameContext {
                  gfx,
                  input,
                  egui_ctx,
                  ..
              }| {
            gfx.clear(Color::new([0.2, 0.2, 0.25, 1.0]));
            gfx.camera().set_zoom(state.camera_zoom);
            gfx.camera().target(state.camera_pos);

            let mouse_world = gfx.camera().screen_to_world(input.mouse_position().into());
            let screen_center = gfx.screen_size() / 2.0;

            view::panels::draw_control_panel(egui_ctx);
            view::panels::draw_inspector_panel(egui_ctx, &mut state, screen_center);

            if !egui_ctx.wants_pointer_input() {
                input::handle_mouse_press(&mut state, input, mouse_world);
                input::handle_mouse_drag(&mut state, input, mouse_world);
                input::handle_mouse_release(&mut state, input, mouse_world);
                input::handle_scroll(&mut state, input);
            }
            if !egui_ctx.wants_keyboard_input() {
                input::handle_keyboard(&mut state, input);
            }

            let cursor = input::update_cursor(&state, egui_ctx, mouse_world);
            egui_ctx.set_cursor_icon(cursor);

            view::world::draw_objects(gfx, &state);
            view::world::draw_selection_highlight(gfx, &state);

            egui::Window::new("Controls").show(egui_ctx, |ui| {
                if ui.button("Save Scene").clicked() {
                    let scene = state.to_scene();
                    scene.save("scene.ron");
                    println!("Scene saved!");
                }
            });
        },
    );
}
