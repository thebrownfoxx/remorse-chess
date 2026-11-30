use crate::TILE_SIZE;
use bevy::math::Vec3;
use bevy::prelude::Component;

#[derive(Eq, PartialEq, Ord, PartialOrd, Copy, Clone, Hash, Debug, Component)]
pub struct Position {
    pub rank: u8,
    pub file: u8,
}

pub fn board_to_world(Position { rank, file }: Position, z: f32) -> Vec3 {
    let offset = 3.5 * TILE_SIZE;
    Vec3::new(
        file as f32 * TILE_SIZE - offset,
        rank as f32 * TILE_SIZE - offset,
        z,
    )
}
