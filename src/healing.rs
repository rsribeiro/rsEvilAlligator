use bevy::prelude::*;
use rand::RngExt;
use serde::{Deserialize, Serialize};

use crate::{
    game::Sprites,
    movement::{DespawnOutOfBounds, Velocity},
    screen::layer,
};

#[derive(Component, Debug, Default, Clone, Copy)]
pub struct Healing {
    pub score: i32,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
#[serde(default)]
pub struct HealingConfig {
    pub sprite: String,
    pub x_range: (f32, f32),
    pub start_y: f32,
    pub velocity: Vec2,
    pub score: i32,
}

impl Default for HealingConfig {
    fn default() -> HealingConfig {
        HealingConfig {
            sprite: "potion".to_string(),
            x_range: (50.0, 700.0),
            start_y: -100.0,
            velocity: Vec2::new(0.0, 250.0),
            score: 50,
        }
    }
}

pub fn spawn_healing_potion(commands: &mut Commands, sprites: &Sprites, config: &HealingConfig) {
    let x = rand::rng().random_range(config.x_range.0..config.x_range.1);
    let Some(bundle) = sprites.bundle(&config.sprite, Vec2::new(x, config.start_y), layer::ITEMS)
    else {
        return;
    };
    commands.spawn((
        bundle,
        Healing {
            score: config.score,
        },
        Velocity(config.velocity),
        DespawnOutOfBounds,
    ));
}
