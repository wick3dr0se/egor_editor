use std::{fs, path::Path};

use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Scene {
    pub objects: Vec<Object>,
}

impl Scene {
    pub fn new() -> Self {
        Self {
            objects: Vec::new(),
        }
    }

    pub fn save(&self, path: impl AsRef<Path>) {
        let text = ron::to_string(self).expect("serialize scene");
        fs::write(path, text).expect("write scene");
    }

    pub fn load(path: impl AsRef<Path>) -> Self {
        let text = fs::read_to_string(path).expect("read scene");
        ron::from_str(&text).expect("deserialize scene")
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Object {
    pub id: u64,
    pub transform: Transform,
    pub kind: ObjectKind,
}

#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
pub struct Transform {
    pub position: Vec2,
    pub rotation: f32,
    pub scale: Vec2,
    pub z: i32,
}

impl Default for Transform {
    fn default() -> Self {
        Self {
            position: Vec2 { x: 0.0, y: 0.0 },
            rotation: 0.0,
            scale: Vec2 { x: 1.0, y: 1.0 },
            z: 0,
        }
    }
}

#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
pub struct Vec2 {
    pub x: f32,
    pub y: f32,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub enum ObjectKind {
    Rect {
        size: Vec2,
        color: Color,
    },
    Circle {
        radius: f32,
        color: Color,
        sides: usize,
    },
}

#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
pub struct Color {
    pub r: f32,
    pub g: f32,
    pub b: f32,
    pub a: f32,
}
