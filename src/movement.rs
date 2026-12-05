use bevy::prelude::*;

use crate::{game::GameSystems, screen::Position};

pub struct MovementPlugin;

impl Plugin for MovementPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(FixedUpdate, apply_velocity.in_set(GameSystems::Movement))
            .add_systems(
                FixedUpdate,
                despawn_out_of_bounds.in_set(GameSystems::Bounds),
            );
    }
}

#[derive(Component, Debug, Default, Clone, Copy, PartialEq)]
#[require(Position)]
pub struct Velocity(pub Vec2);

#[derive(Component, Debug, Default, Clone, Copy)]
#[require(Position)]
pub struct DespawnOutOfBounds;

fn apply_velocity(time: Res<Time>, mut query: Query<(&Velocity, &mut Position)>) {
    let dt = time.delta_secs();
    for (velocity, mut position) in &mut query {
        if velocity.0 != Vec2::ZERO {
            position.0 += velocity.0 * dt;
        }
    }
}

fn is_out_of_bounds(position: Vec2) -> bool {
    position.y > 700.0 || position.x < -100.0 || position.x > 900.0
}

fn despawn_out_of_bounds(
    mut commands: Commands,
    query: Query<(Entity, &Position), With<DespawnOutOfBounds>>,
) {
    for (entity, position) in &query {
        if is_out_of_bounds(position.0) {
            commands.entity(entity).despawn();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn spawn_points_are_inside_bounds() {
        assert!(!is_out_of_bounds(Vec2::new(850.0, 432.0)));
        assert!(!is_out_of_bounds(Vec2::new(-50.0, 432.0)));
        assert!(!is_out_of_bounds(Vec2::new(400.0, -100.0)));
    }

    #[test]
    fn detects_exits() {
        assert!(is_out_of_bounds(Vec2::new(400.0, 701.0)));
        assert!(is_out_of_bounds(Vec2::new(-101.0, 300.0)));
        assert!(is_out_of_bounds(Vec2::new(901.0, 300.0)));
    }
}
