//! A simple dungeon generator using Binary Space Partitioning (BSP).
//!
//! This project generates a dungeon layout by recursively splitting a
//! rectangular area into smaller rooms.

use color_eyre::owo_colors::OwoColorize;
use nannou::prelude::*;

use crate::app::{ProjectModel, Renderable};

pub struct Model {
    pub seed: u64,
    pub height: f32,
    pub width: f32,
    pub grid_size: usize,
    pub min_room_size: usize,
    pub num_rooms: usize,
    root: Room,
}

impl Model {
    pub fn new(
        seed: u64,
        room_top_left: Vec2,
        room_bottom_right: Vec2,
        grid_size: usize,
        min_room_size: usize,
        num_rooms: usize,
    ) -> Self {
        assert!(grid_size > 0, "Grid size must be greater than 0.");
        assert!(
            min_room_size >= 2 * grid_size,
            "Minimum room size must be greater or equal to twice the grid size."
        );
        assert!(num_rooms > 0, "Number of rooms must be greater than 0.");

        let root = Room {
            top_left: room_top_left * 0.95,
            bottom_right: room_bottom_right * 0.95,
            right_neighbour: None,
            bottom_neighbour: None,
            color: SALMON.into_components(),
            stroke: STEELBLUE.into_components(),
            stroke_weight: 5.0,
        };

        let height = (room_bottom_right.y - room_top_left.y).abs();
        let width = (room_bottom_right.x - room_top_left.x).abs();

        Self {
            seed,
            height,
            width,
            grid_size,
            min_room_size,
            num_rooms,
            root,
        }
    }
}

impl ProjectModel for Model {
    fn model(app: &App) -> Self {
        let top_left = app.main_window().rect().top_left();
        let bottom_right = app.main_window().rect().bottom_right();

        Self::new(0, top_left, bottom_right, 10, 20, 10)
    }

    fn update(&mut self, _app: &App, _update: Update) {}

    fn view(&self, app: &App, frame: Frame) {
        let draw = app.draw();

        draw.background().color(DARKGRAY);
        self.root.render(&draw);

        draw.to_frame(app, &frame).expect("Failed to draw frame");
    }
}

struct Room {
    top_left: Vec2,
    bottom_right: Vec2,
    right_neighbour: Option<Box<Room>>,
    bottom_neighbour: Option<Box<Room>>,
    color: (u8, u8, u8),
    stroke: (u8, u8, u8),
    stroke_weight: f32,
}

impl Renderable for Room {
    fn render(&self, draw: &Draw) {
        // Convert top-left and bottom-right to x, y, width, height
        let x = self.top_left.x;
        let y = self.top_left.y;
        let width = self.bottom_right.x - self.top_left.x;
        let height = self.bottom_right.y - self.top_left.y;

        draw.rect()
            .x_y(x + width / 2.0, y + height / 2.0)
            .w_h(width, height)
            .color(rgb(self.color.0, self.color.1, self.color.2))
            .stroke(rgb(self.stroke.0, self.stroke.1, self.stroke.2))
            .stroke_weight(self.stroke_weight);
    }
}
