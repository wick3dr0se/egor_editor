use egor::{
    math::vec2,
    render::{Color, Graphics},
};

use crate::{Shape, State};

pub fn draw_objects(gfx: &mut Graphics, state: &State) {
    let mut sorted = state.objects.clone();
    sorted.sort_by_key(|o| o.z);

    for o in &sorted {
        match &o.shape {
            Shape::Rect { size, color } => {
                gfx.rect()
                    .at(o.pos)
                    .size(*size * o.scale)
                    .anchor(egor::render::Anchor::Center)
                    .rotate(o.rotation)
                    .color(*color);
            }
            Shape::Polygon {
                radius,
                color,
                sides,
            } => {
                gfx.polygon()
                    .at(o.pos)
                    .radius(*radius * o.scale)
                    .segments(*sides)
                    .rotate(o.rotation)
                    .color(*color);
            }
        }
    }
}

pub fn draw_selection_highlight(gfx: &mut Graphics, state: &State) {
    if let Some(id) = state.selected {
        let sorted: Vec<_> = {
            let mut s = state.objects.clone();
            s.sort_by_key(|o| o.z);
            s
        };

        if let Some(o) = sorted.iter().find(|obj| obj.id == id) {
            let padding = 4.0;
            match &o.shape {
                Shape::Rect { size, .. } => {
                    let s = *size * o.scale + vec2(padding * 2., padding * 2.);
                    gfx.rect()
                        .at(o.pos)
                        .size(s)
                        .anchor(egor::render::Anchor::Center)
                        .rotate(o.rotation)
                        .color(Color::new([1., 1., 0., 0.5]));
                }
                Shape::Polygon { radius, sides, .. } => {
                    gfx.polygon()
                        .at(o.pos)
                        .radius(*radius * o.scale + padding)
                        .segments(*sides)
                        .rotate(o.rotation)
                        .color(Color::new([1., 1., 0., 0.5]));
                }
            }
        }
    }
}
