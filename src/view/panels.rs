use egor::{app::egui, math::Vec2, render::Color};

use crate::{Object, Shape, State};

pub fn draw_control_panel(ctx: &egui::Context) {
    egui::Area::new("controls".into())
        .anchor(egui::Align2::LEFT_TOP, (10.0, 10.0))
        .show(ctx, |ui| {
            egui::Frame::popup(ui.style())
                .fill(ui.visuals().panel_fill)
                .show(ui, |ui| {
                    ui.label("Controls:");
                    ui.label("• Arrow Keys/Click & Drag: Move object/Pan camera");
                    ui.label("• Scroll: Scale selected/Zoom camera");
                    ui.label("• Right Click + Drag: Rotate");
                    ui.label("• Delete: Remove selected");
                    ui.label("• Ctrl+Z/Y: Undo/Redo");
                });
        });
}

pub fn draw_inspector_panel(ctx: &egui::Context, state: &mut State, screen_center: Vec2) {
    egui::Area::new("inspector".into())
        .anchor(egui::Align2::RIGHT_TOP, (-10.0, 10.0))
        .show(ctx, |ui| {
            if state.inspector {
                ui.set_width(220.0);
                egui::Frame::popup(ui.style())
                    .fill(ui.visuals().panel_fill)
                    .show(ui, |ui| {
                        draw_header(ui, state);
                        draw_camera_info(ui, state);
                        draw_selected_object(ui, state);
                        draw_shape_buttons(ui, screen_center, state);
                    });
            } else if ui.button("▶").clicked() {
                state.inspector = true;
            }
        });
}

fn draw_header(ui: &mut egui::Ui, state: &mut State) {
    ui.horizontal(|ui| {
        ui.heading("Inspector");
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            if ui.small_button("◀").clicked() {
                state.inspector = false;
            }
        });
    });
}

fn draw_camera_info(ui: &mut egui::Ui, state: &State) {
    ui.separator();
    ui.label(format!("Camera Zoom: {:.2}x", state.camera_zoom));
    ui.label(format!(
        "Camera Pos: ({:.0}, {:.0})",
        state.camera_pos.x, state.camera_pos.y
    ));
}

fn draw_selected_object(ui: &mut egui::Ui, state: &mut State) {
    if let Some(id) = state.selected {
        if let Some(obj) = state.find_mut(id) {
            ui.separator();
            ui.label("Transform");
            ui.label(format!("Position: ({:.0}, {:.0})", obj.pos.x, obj.pos.y));
            ui.add(
                egui::Slider::new(&mut obj.rotation, 0.0..=std::f32::consts::TAU).text("Rotation"),
            );
            ui.add(egui::Slider::new(&mut obj.scale, 0.1..=3.0).text("Scale"));
            ui.add(egui::Slider::new(&mut obj.z, -100..=100).text("Z-Index"));

            draw_color_picker(ui, obj);
        }
    } else {
        ui.label("No selection");
    }
}

fn draw_color_picker(ui: &mut egui::Ui, obj: &mut Object) {
    ui.label("Color");

    let [r, g, b, a] = match &obj.shape {
        Shape::Rect { color, .. } | Shape::Polygon { color, .. } => color.components(),
    };

    let mut rgb = [r, g, b];
    ui.color_edit_button_rgb(&mut rgb);

    match &mut obj.shape {
        Shape::Rect { color, .. } | Shape::Polygon { color, .. } => {
            *color = Color::new([rgb[0], rgb[1], rgb[2], a])
        }
    }
}

fn draw_shape_buttons(ui: &mut egui::Ui, screen_center: Vec2, state: &mut State) {
    ui.separator();
    ui.label("Add Shape");

    let shapes = [
        (
            "Triangle",
            Shape::Polygon {
                radius: 50.,
                color: Color::RED,
                sides: 3,
            },
        ),
        (
            "Square",
            Shape::Rect {
                size: Vec2::new(100., 100.),
                color: Color::GREEN,
            },
        ),
        (
            "Pentagon",
            Shape::Polygon {
                radius: 50.,
                color: Color::new([1.0, 0.5, 0.0, 1.0]),
                sides: 5,
            },
        ),
        (
            "Hexagon",
            Shape::Polygon {
                radius: 50.,
                color: Color::new([0.5, 0.0, 1.0, 1.0]),
                sides: 6,
            },
        ),
        (
            "Circle",
            Shape::Polygon {
                radius: 50.,
                color: Color::BLUE,
                sides: 32,
            },
        ),
    ];

    for (label, shape) in shapes {
        if ui.button(label).clicked() {
            state.add(shape, screen_center);
        }
    }
}
