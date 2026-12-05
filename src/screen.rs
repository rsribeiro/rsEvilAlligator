use bevy::{prelude::*, transform::TransformSystems};

pub const SCREEN_WIDTH: f32 = 800.0;
pub const SCREEN_HEIGHT: f32 = 600.0;

pub mod layer {
    pub const BACKGROUND: f32 = 0.0;
    pub const ITEMS: f32 = 1.0;
    pub const ENEMIES: f32 = 2.0;
    pub const HERO: f32 = 3.0;
    pub const PROJECTILES: f32 = 4.0;
    pub const HUD: f32 = 10.0;
}

pub struct ScreenPlugin;

impl Plugin for ScreenPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(
            PostUpdate,
            sync_position_to_transform.before(TransformSystems::Propagate),
        );
    }
}

#[derive(Component, Debug, Default, Clone, Copy, PartialEq)]
#[require(Transform)]
pub struct Position(pub Vec2);

pub fn screen_to_world(p: Vec2) -> Vec2 {
    Vec2::new(p.x - SCREEN_WIDTH / 2.0, SCREEN_HEIGHT / 2.0 - p.y)
}

fn sync_position_to_transform(
    mut query: Query<(&Position, &mut Transform), Changed<Position>>,
) {
    for (position, mut transform) in &mut query {
        let world = screen_to_world(position.0);
        transform.translation.x = world.x;
        transform.translation.y = world.y;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn converts_corners_and_center() {
        assert_eq!(screen_to_world(Vec2::new(400.0, 300.0)), Vec2::ZERO);
        assert_eq!(screen_to_world(Vec2::ZERO), Vec2::new(-400.0, 300.0));
        assert_eq!(
            screen_to_world(Vec2::new(SCREEN_WIDTH, SCREEN_HEIGHT)),
            Vec2::new(400.0, -300.0)
        );
    }
}
