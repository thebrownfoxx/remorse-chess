use crate::PIECE_SIZE;
use crate::position::{Position, board_to_world};
use crate::teams::{Black, White};
use bevy::prelude::*;

#[derive(Eq, PartialEq, Ord, PartialOrd, Copy, Clone, Hash, Debug, Component)]
pub struct Piece;

#[derive(Eq, PartialEq, Ord, PartialOrd, Copy, Clone, Hash, Debug, Component)]
pub struct Pawn;

pub fn spawn_pawns(mut commands: Commands) {
    for file in 0..8 {
        commands.spawn((Piece, White, Pawn, Position { rank: 1, file }));
        commands.spawn((Piece, Black, Pawn, Position { rank: 6, file }));
    }
}

pub fn draw_white_pawns(
    commands: Commands,
    pawns: Query<(Entity, &Position), (With<White>, With<Pawn>, Without<Sprite>)>,
) {
    draw_pawns(commands, pawns, Color::srgb(0.98, 0.98, 0.98));
}

pub fn draw_black_pawns(
    commands: Commands,
    pawns: Query<(Entity, &Position), (With<Black>, With<Pawn>, Without<Sprite>)>,
) {
    draw_pawns(commands, pawns, Color::srgb(0.0, 0.0, 0.0));
}

fn draw_pawns<T: Component>(
    mut commands: Commands,
    pawns: Query<(Entity, &Position), (With<T>, With<Pawn>, Without<Sprite>)>,
    color: Color,
) {
    for (entity, position) in &pawns {
        commands.entity(entity).insert((
            Sprite::from_color(color, Vec2::splat(PIECE_SIZE)),
            Transform::from_translation(board_to_world(*position, 1.0)),
        ));
    }
}
