pub mod pieces;
mod position;
mod teams;
mod tiles;

use bevy::prelude::*;
use crate::pieces::{draw_black_pawns, draw_white_pawns, spawn_pawns};
use crate::teams::White;

const TILE_SIZE: f32 = 64.0;
const PIECE_SIZE: f32 = 44.0;

fn main() {
    App::new()
        .add_plugins(DefaultPlugins)
        .add_systems(Startup, setup_camera)
        .add_systems(Startup, (spawn_pawns, (draw_white_pawns, draw_black_pawns)).chain())
        .run();
}

fn setup_camera(mut commands: Commands) {
    commands.spawn(Camera2d);
}

// fn spawn_board(mut commands: Commands) {
//     for rank in 0..8 {
//         for file in 0..8 {
//             let is_light = (rank + file) % 2 == 1;
//             let color = if is_light {
//                 Color::srgb(0.93, 0.93, 0.82)
//             } else {
//                 Color::srgb(0.46, 0.58, 0.34)
//             };
//
//             commands.spawn((
//                 BoardTile { rank, file },
//                 Sprite::from_color(color, Vec2::splat(TILE_SIZE)),
//                 Transform::from_translation(board_to_world(file, rank, 0.0)),
//             ));
//         }
//     }
// }
