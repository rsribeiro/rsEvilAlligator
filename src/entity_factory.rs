use bevy::prelude::*;
use rand::RngExt;
use serde::{Deserialize, Serialize};

use crate::{
    config::SceneConfig,
    enemy::{self, EnemyType, FireballShowerConfig},
    game::{GameState, GameSystems, Sprites},
    healing::{self, HealingConfig},
    music::ChangeMusic,
};

pub struct EntityFactoryPlugin;

impl Plugin for EntityFactoryPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(OnExit(GameState::WaitingInput), reset_spawner)
            .add_systems(FixedUpdate, run_spawner.in_set(GameSystems::Spawn));
    }
}

#[derive(Serialize, Deserialize, Debug, Copy, Clone, PartialEq, Eq)]
pub enum FactoryType {
    Fixed,
    Random,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
#[serde(default)]
pub struct EntityFactoryConfig {
    pub factory_type: FactoryType,
    pub enemy_types: Vec<EnemyType>,
    pub healing_interval: Option<u32>,
}

impl Default for EntityFactoryConfig {
    fn default() -> EntityFactoryConfig {
        EntityFactoryConfig {
            factory_type: FactoryType::Fixed,
            enemy_types: vec![EnemyType::Walker, EnemyType::Shooter],
            healing_interval: Some(3),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SpawnAction {
    Enemy {
        enemy: EnemyType,
        with_healing: bool,
    },
    Boss,
}

#[derive(Resource, Debug, Default, Clone)]
pub struct Spawner {
    ticks: u64,
    cycles: u32,
    enemies: u32,
}

impl Spawner {
    pub fn boss_spawned(&self, config: &SceneConfig) -> bool {
        self.cycles >= config.boss_cycle
    }

    pub fn tick(
        &mut self,
        config: &SceneConfig,
        pick_random: impl FnOnce(usize) -> usize,
    ) -> Option<SpawnAction> {
        if self.boss_spawned(config) || config.new_body_cycle == 0 {
            return None;
        }
        self.ticks += 1;
        if !self.ticks.is_multiple_of(config.new_body_cycle) {
            return None;
        }
        self.cycles += 1;
        if self.cycles == config.boss_cycle {
            return Some(SpawnAction::Boss);
        }

        let factory = &config.entity_factory_config;
        if factory.enemy_types.is_empty() {
            return None;
        }
        let index = match factory.factory_type {
            FactoryType::Fixed => self.enemies as usize % factory.enemy_types.len(),
            FactoryType::Random => pick_random(factory.enemy_types.len()),
        };
        let with_healing = factory
            .healing_interval
            .is_some_and(|interval| interval > 0 && self.enemies.is_multiple_of(interval));
        self.enemies += 1;
        Some(SpawnAction::Enemy {
            enemy: factory.enemy_types[index],
            with_healing,
        })
    }
}

fn reset_spawner(mut commands: Commands) {
    commands.insert_resource(Spawner::default());
}

fn run_spawner(
    mut commands: Commands,
    mut spawner: ResMut<Spawner>,
    config: Res<SceneConfig>,
    sprites: Sprites,
    mut music: MessageWriter<ChangeMusic>,
) {
    let action = spawner.tick(&config, |n| rand::rng().random_range(0..n));
    match action {
        None => {}
        Some(SpawnAction::Boss) => {
            info!("O chefe chegou");
            enemy::spawn_boss(&mut commands, &sprites, &config.boss_config);
            music.write(ChangeMusic::Boss);
        }
        Some(SpawnAction::Enemy {
            enemy,
            with_healing,
        }) => {
            match enemy {
                EnemyType::Walker => enemy::spawn_walker(&mut commands, &sprites),
                EnemyType::Shooter => enemy::spawn_shooter(&mut commands, &sprites),
                EnemyType::Flyer => enemy::spawn_flyer(&mut commands, &sprites),
                EnemyType::FireballShower => enemy::spawn_fireball_shower(
                    &mut commands,
                    &sprites,
                    &FireballShowerConfig::default(),
                ),
            }
            if with_healing {
                healing::spawn_healing_potion(&mut commands, &sprites, &HealingConfig::default());
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn config(boss_cycle: u32, new_body_cycle: u64) -> SceneConfig {
        SceneConfig {
            boss_cycle,
            new_body_cycle,
            entity_factory_config: EntityFactoryConfig {
                factory_type: FactoryType::Fixed,
                enemy_types: vec![EnemyType::Walker, EnemyType::Shooter],
                healing_interval: Some(2),
            },
            ..default()
        }
    }

    fn run(spawner: &mut Spawner, config: &SceneConfig, ticks: u64) -> Vec<(u64, SpawnAction)> {
        (1..=ticks)
            .filter_map(|t| spawner.tick(config, |_| 0).map(|action| (t, action)))
            .collect()
    }

    #[test]
    fn spawns_every_cycle_then_boss_then_stops() {
        let config = config(4, 10);
        let mut spawner = Spawner::default();
        let actions = run(&mut spawner, &config, 100);
        assert_eq!(
            actions,
            vec![
                (
                    10,
                    SpawnAction::Enemy {
                        enemy: EnemyType::Walker,
                        with_healing: true
                    }
                ),
                (
                    20,
                    SpawnAction::Enemy {
                        enemy: EnemyType::Shooter,
                        with_healing: false
                    }
                ),
                (
                    30,
                    SpawnAction::Enemy {
                        enemy: EnemyType::Walker,
                        with_healing: true
                    }
                ),
                (40, SpawnAction::Boss),
            ]
        );
        assert!(spawner.boss_spawned(&config));
    }

    #[test]
    fn random_factory_uses_picker() {
        let mut config = config(10, 1);
        config.entity_factory_config.factory_type = FactoryType::Random;
        let mut spawner = Spawner::default();
        let action = spawner.tick(&config, |n| n - 1);
        assert!(matches!(
            action,
            Some(SpawnAction::Enemy {
                enemy: EnemyType::Shooter,
                ..
            })
        ));
    }

    #[test]
    fn zero_interval_disables_healing() {
        let mut config = config(10, 1);
        config.entity_factory_config.healing_interval = Some(0);
        let mut spawner = Spawner::default();
        assert!(run(&mut spawner, &config, 5).iter().all(|(_, action)| matches!(
            action,
            SpawnAction::Enemy {
                with_healing: false,
                ..
            }
        )));
    }
}
