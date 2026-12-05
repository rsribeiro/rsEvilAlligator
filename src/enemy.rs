use bevy::prelude::*;
use rand::RngExt;
use serde::{Deserialize, Serialize};

use crate::{
    collision::Hitbox,
    game::{GameSystems, Sprites},
    movement::{DespawnOutOfBounds, Velocity},
    screen::{Position, layer},
};

const ENEMY_HEAD_HEIGHT: f32 = 10.0;
const BOSS_SCORE: i32 = 300;
const ANGRY_BOSS_MAX_PROJECTILES: usize = 4;

pub struct EnemyPlugin;

impl Plugin for EnemyPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(
            FixedUpdate,
            shoot
                .in_set(GameSystems::Combat)
                .before(crate::collision::resolve_collisions),
        );
    }
}

#[derive(Component, Debug, Clone, Copy)]
pub struct Enemy {
    pub score: i32,
}

#[derive(Component, Debug, Clone)]
#[require(Enemy { score: BOSS_SCORE })]
pub struct Boss {
    pub lives: i32,
    pub normal_lives: i32,
    pub angry_sprite: String,
}

#[derive(Component, Debug, Clone)]
pub struct Shooter {
    pub projectile_sprite: String,
    pub maximum_projectiles: usize,
    pub coefficient: (f32, f32),
}

#[derive(Component, Debug, Default, Clone, Copy)]
#[require(DespawnOutOfBounds)]
pub struct Fireball;

#[derive(Component, Debug)]
#[relationship(relationship_target = Fireballs)]
pub struct FiredBy(pub Entity);

#[derive(Component, Debug, Default)]
#[relationship_target(relationship = FiredBy)]
pub struct Fireballs(Vec<Entity>);

#[derive(Serialize, Deserialize, Debug, Copy, Clone, PartialEq, Eq)]
pub enum EnemyType {
    Walker,
    Shooter,
    Flyer,
    FireballShower,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct ShooterConfig {
    pub projectile_sprite: String,
    pub maximum_projectiles: usize,
    pub projectile_coefficient: (f32, f32),
}

impl From<&ShooterConfig> for Shooter {
    fn from(config: &ShooterConfig) -> Self {
        Shooter {
            projectile_sprite: config.projectile_sprite.clone(),
            maximum_projectiles: config.maximum_projectiles,
            coefficient: config.projectile_coefficient,
        }
    }
}

#[derive(Serialize, Deserialize, Debug, Clone)]
#[serde(default)]
pub struct BossConfig {
    pub sprite: String,
    pub angry_sprite: String,
    pub position: Vec2,
    pub lives: i32,
    pub normal_lives: i32,
    pub shooter_config: ShooterConfig,
}

impl Default for BossConfig {
    fn default() -> BossConfig {
        BossConfig {
            sprite: "chefe".to_string(),
            angry_sprite: "chefeapelao".to_string(),
            position: Vec2::new(748.5, 428.0),
            lives: 10,
            normal_lives: 5,
            shooter_config: ShooterConfig {
                projectile_sprite: "tiro".to_string(),
                maximum_projectiles: 2,
                projectile_coefficient: (0.075, -0.05),
            },
        }
    }
}

pub fn enemy_head_body_area(size: Vec2, center: Vec2) -> (Rect, Rect) {
    let area = Rect::from_center_size(center, size);
    let head_bottom = area.min.y + ENEMY_HEAD_HEIGHT;
    (
        Rect::from_corners(area.min, Vec2::new(area.max.x, head_bottom)),
        Rect::from_corners(Vec2::new(area.min.x, head_bottom), area.max),
    )
}

struct EnemySpec {
    sprite: &'static str,
    position: Vec2,
    velocity: Vec2,
    score: i32,
    shooter: Option<Shooter>,
}

fn spawn_enemy(commands: &mut Commands, sprites: &Sprites, spec: EnemySpec) {
    let Some(bundle) = sprites.bundle(spec.sprite, spec.position, layer::ENEMIES) else {
        return;
    };
    let mut entity = commands.spawn((
        bundle,
        Enemy { score: spec.score },
        Velocity(spec.velocity),
        DespawnOutOfBounds,
    ));
    if let Some(shooter) = spec.shooter {
        entity.insert(shooter);
    }
}

fn tiro_shooter(maximum_projectiles: usize, c0: f32) -> Shooter {
    Shooter {
        projectile_sprite: "tiro".to_string(),
        maximum_projectiles,
        coefficient: (c0, 0.0),
    }
}

pub fn spawn_walker(commands: &mut Commands, sprites: &Sprites) {
    let spec = if rand::random() {
        EnemySpec {
            sprite: "andador",
            position: Vec2::new(850.0, 432.0),
            velocity: Vec2::new(-125.0, 0.0),
            score: 100,
            shooter: None,
        }
    } else {
        EnemySpec {
            sprite: "andador_flipped",
            position: Vec2::new(-50.0, 432.0),
            velocity: Vec2::new(125.0, 0.0),
            score: 100,
            shooter: None,
        }
    };
    spawn_enemy(commands, sprites, spec);
}

pub fn spawn_shooter(commands: &mut Commands, sprites: &Sprites) {
    spawn_enemy(
        commands,
        sprites,
        EnemySpec {
            sprite: "atirador",
            position: Vec2::new(850.0, 433.5),
            velocity: Vec2::new(-125.0, 0.0),
            score: 200,
            shooter: Some(tiro_shooter(2, 0.175)),
        },
    );
}

pub fn spawn_flyer(commands: &mut Commands, sprites: &Sprites) {
    spawn_enemy(
        commands,
        sprites,
        EnemySpec {
            sprite: "alma",
            position: Vec2::new(850.0, 400.0),
            velocity: Vec2::new(-150.0, 0.0),
            score: 200,
            shooter: Some(tiro_shooter(1, 0.250)),
        },
    );
}

pub fn spawn_boss(commands: &mut Commands, sprites: &Sprites, config: &BossConfig) {
    let Some(bundle) = sprites.bundle(&config.sprite, config.position, layer::ENEMIES) else {
        return;
    };
    commands.spawn((
        bundle,
        Boss {
            lives: config.lives,
            normal_lives: config.normal_lives,
            angry_sprite: config.angry_sprite.clone(),
        },
        Shooter::from(&config.shooter_config),
    ));
}

pub fn enrage_boss(
    sprites: &Sprites,
    boss: &Boss,
    sprite: &mut Sprite,
    hitbox: &mut Hitbox,
    shooter: Option<&mut Shooter>,
) {
    let atlas = sprites.atlas();
    match (atlas.sprite(&boss.angry_sprite), atlas.region(&boss.angry_sprite)) {
        (Some(new_sprite), Some(region)) => {
            *sprite = new_sprite;
            hitbox.0 = region.size;
        }
        _ => warn!("Sprite '{}' não existe no atlas", boss.angry_sprite),
    }
    if let Some(shooter) = shooter {
        shooter.maximum_projectiles = ANGRY_BOSS_MAX_PROJECTILES;
    }
}

#[derive(Serialize, Deserialize, Debug, Clone)]
#[serde(default)]
pub struct FireballShowerConfig {
    pub sprite: String,
    pub start_y: f32,
}

impl Default for FireballShowerConfig {
    fn default() -> FireballShowerConfig {
        FireballShowerConfig {
            sprite: "fogo".to_string(),
            start_y: -100.0,
        }
    }
}

pub fn spawn_fireball_shower(
    commands: &mut Commands,
    sprites: &Sprites,
    config: &FireballShowerConfig,
) {
    let mut rng = rand::rng();
    let x_start: i32 = rng.random_range(0..100);
    let x_end: i32 = rng.random_range(810..900);
    let step: usize = rng.random_range(90..120);
    for x in (x_start..x_end).step_by(step) {
        spawn_fireball(
            commands,
            sprites,
            &config.sprite,
            Vec2::new(x as f32, config.start_y),
            Vec2::new(0.0, 250.0 + rng.random_range(-10.0..10.0)),
            None,
        );
    }
}

pub fn spawn_fireball(
    commands: &mut Commands,
    sprites: &Sprites,
    sprite: &str,
    position: Vec2,
    velocity: Vec2,
    owner: Option<Entity>,
) {
    let Some(bundle) = sprites.bundle(sprite, position, layer::PROJECTILES) else {
        return;
    };
    let mut entity = commands.spawn((bundle, Fireball, Velocity(velocity)));
    if let Some(owner) = owner {
        entity.insert(FiredBy(owner));
    }
}

fn projectile_speed(coefficient: (f32, f32), n: usize, randomness: f32) -> f32 {
    -1000.0 * (coefficient.0 * n as f32 + coefficient.1 + randomness)
}

fn shoot(
    mut commands: Commands,
    sprites: Sprites,
    shooters: Query<(Entity, &Position, &Shooter, Option<&Fireballs>)>,
) {
    for (entity, position, shooter, fireballs) in &shooters {
        let in_flight = fireballs.map_or(0, |fireballs| fireballs.len());
        for n in in_flight + 1..=shooter.maximum_projectiles {
            let randomness = rand::random::<f32>() / 12.0;
            spawn_fireball(
                &mut commands,
                &sprites,
                &shooter.projectile_sprite,
                position.0,
                Vec2::new(projectile_speed(shooter.coefficient, n, randomness), 0.0),
                Some(entity),
            );
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn head_is_top_strip() {
        let (head, body) = enemy_head_body_area(Vec2::new(20.0, 40.0), Vec2::new(100.0, 100.0));
        assert_eq!(head, Rect::new(90.0, 80.0, 110.0, 90.0));
        assert_eq!(body, Rect::new(90.0, 90.0, 110.0, 120.0));
    }

    #[test]
    fn later_projectiles_are_faster() {
        assert_eq!(projectile_speed((0.175, 0.0), 1, 0.0), -175.0);
        assert_eq!(projectile_speed((0.175, 0.0), 2, 0.0), -350.0);
        assert!((projectile_speed((0.075, -0.05), 1, 0.0) + 25.0).abs() < 1e-3);
    }
}
