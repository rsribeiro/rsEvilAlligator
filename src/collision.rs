use bevy::prelude::*;

use crate::{
    enemy::{Boss, Enemy, Fireball, Shooter, enemy_head_body_area, enrage_boss},
    game::{GameSystems, Sprites},
    healing::Healing,
    hero::{Blinking, Hero, hero_body_feet_area},
    screen::Position,
};

const HERO_RESET_POSITION: Vec2 = Vec2::new(15.0, 300.0);

pub struct CollisionPlugin;

impl Plugin for CollisionPlugin {
    fn build(&self, app: &mut App) {
        app.add_message::<GameEnded>().add_systems(
            FixedUpdate,
            resolve_collisions.in_set(GameSystems::Combat),
        );
    }
}

#[derive(Component, Debug, Default, Clone, Copy, PartialEq)]
pub struct Hitbox(pub Vec2);

impl Hitbox {
    pub fn rect(&self, center: Vec2) -> Rect {
        Rect::from_center_size(center, self.0)
    }
}

#[derive(Message, Debug, Clone, Copy, PartialEq, Eq)]
pub enum GameEnded {
    Victory,
    Defeat,
}

pub fn overlaps(a: Rect, b: Rect) -> bool {
    !a.intersect(b).is_empty()
}

type EnemyItem<'a> = (
    Entity,
    &'a Enemy,
    &'a Position,
    &'a mut Hitbox,
    Option<&'a mut Boss>,
    Option<&'a mut Shooter>,
    &'a mut Sprite,
);

type Passive = (Without<Hero>, Without<Enemy>);
type HealingItem<'a> = (Entity, &'a Healing, &'a Position, &'a Hitbox);
type FireballItem<'a> = (Entity, &'a Position, &'a Hitbox);

pub(crate) fn resolve_collisions(
    mut commands: Commands,
    sprites: Sprites,
    mut game_ended: MessageWriter<GameEnded>,
    mut heroes: Query<(Entity, &mut Hero, &mut Position, &Hitbox, Has<Blinking>)>,
    mut enemies: Query<EnemyItem, Without<Hero>>,
    healings: Query<HealingItem, Passive>,
    fireballs: Query<FireballItem, (With<Fireball>, Passive)>,
) {
    for (hero_entity, mut hero, mut hero_position, hero_hitbox, already_blinking) in &mut heroes {
        let mut blinking = already_blinking;
        let mut start_blinking = false;
        let hero_area = hero_hitbox.rect(hero_position.0);
        let (hero_body, hero_feet) = hero_body_feet_area(hero_hitbox.0, hero_position.0);

        for (entity, enemy, position, mut hitbox, boss, shooter, mut sprite) in &mut enemies {
            let (enemy_head, enemy_body) = enemy_head_body_area(hitbox.0, position.0);
            if overlaps(enemy_head, hero_feet) {
                hero.score += enemy.score;
                match boss {
                    None => {
                        commands.entity(entity).try_despawn();
                    }
                    Some(mut boss) => {
                        hero_position.0 = HERO_RESET_POSITION;
                        start_blinking = true;
                        blinking = true;
                        boss.lives -= 1;
                        boss.normal_lives -= 1;
                        if boss.lives <= 0 {
                            game_ended.write(GameEnded::Victory);
                            commands.entity(entity).try_despawn();
                        } else if boss.normal_lives == 0 {
                            info!("O chefe ficou irritado");
                            enrage_boss(
                                &sprites,
                                &boss,
                                &mut sprite,
                                &mut hitbox,
                                shooter.map(|shooter| shooter.into_inner()),
                            );
                        }
                    }
                }
            } else if overlaps(enemy_body, hero_body) && !blinking {
                hero.lives -= 1;
                start_blinking = true;
                blinking = true;
            }
        }

        for (entity, healing, position, hitbox) in &healings {
            if overlaps(hero_area, hitbox.rect(position.0)) {
                hero.lives += 1;
                hero.score += healing.score;
                commands.entity(entity).try_despawn();
            }
        }

        for (entity, position, hitbox) in &fireballs {
            if overlaps(hero_area, hitbox.rect(position.0)) && !blinking {
                hero.lives -= 1;
                start_blinking = true;
                blinking = true;
                commands.entity(entity).try_despawn();
            }
        }

        if hero.lives <= 0 {
            game_ended.write(GameEnded::Defeat);
            commands.entity(hero_entity).try_despawn();
        } else if start_blinking {
            commands.entity(hero_entity).insert_if_new(Blinking::default());
        }
    }
}

#[cfg(test)]
mod tests {
    use std::collections::HashMap;

    use super::*;
    use crate::{
        atlas::{AtlasPage, AtlasRegion, SpriteAtlas},
        game::GameAssets,
    };

    const HERO_AT: Vec2 = Vec2::new(400.0, 425.0);
    const SIZE: Vec2 = Vec2::new(20.0, 40.0);
    const UNDER_FEET: Vec2 = Vec2::new(400.0, 460.0);
    const ANGRY_SIZE: Vec2 = Vec2::new(60.0, 80.0);

    fn test_app() -> (App, Entity) {
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, AssetPlugin::default()))
            .init_asset::<SpriteAtlas>()
            .add_message::<GameEnded>()
            .add_systems(Update, resolve_collisions);
        let atlas = SpriteAtlas {
            pages: vec![AtlasPage {
                texture: Handle::default(),
                layout: Handle::default(),
            }],
            regions: HashMap::from([(
                "chefeapelao".to_string(),
                AtlasRegion {
                    page: 0,
                    index: 0,
                    size: ANGRY_SIZE,
                },
            )]),
        };
        let atlas = app.world_mut().resource_mut::<Assets<SpriteAtlas>>().add(atlas);
        app.insert_resource(GameAssets {
            atlas,
            font: Handle::default(),
        });
        let hero = app
            .world_mut()
            .spawn((Hero { lives: 2, score: 0 }, Position(HERO_AT), Hitbox(SIZE)))
            .id();
        (app, hero)
    }

    fn spawn_enemy(app: &mut App, at: Vec2) -> Entity {
        app.world_mut()
            .spawn((Enemy { score: 100 }, Position(at), Hitbox(SIZE), Sprite::default()))
            .id()
    }

    fn spawn_boss(app: &mut App, lives: i32, normal_lives: i32) -> Entity {
        app.world_mut()
            .spawn((
                Boss {
                    lives,
                    normal_lives,
                    angry_sprite: "chefeapelao".into(),
                },
                Shooter {
                    projectile_sprite: "tiro".into(),
                    maximum_projectiles: 2,
                    coefficient: (0.1, 0.0),
                },
                Position(UNDER_FEET),
                Hitbox(SIZE),
                Sprite::default(),
            ))
            .id()
    }

    fn hero(app: &App, entity: Entity) -> Hero {
        *app.world().get::<Hero>(entity).unwrap()
    }

    fn game_ended(app: &App) -> Vec<GameEnded> {
        let messages = app.world().resource::<Messages<GameEnded>>();
        messages.iter_current_update_messages().copied().collect()
    }

    #[test]
    fn stomping_kills_enemy_and_scores() {
        let (mut app, hero_entity) = test_app();
        let enemy = spawn_enemy(&mut app, UNDER_FEET);
        app.update();
        assert!(app.world().get_entity(enemy).is_err());
        assert_eq!(hero(&app, hero_entity).score, 100);
        assert_eq!(hero(&app, hero_entity).lives, 2);
    }

    #[test]
    fn body_hit_costs_one_life_even_with_two_enemies() {
        let (mut app, hero_entity) = test_app();
        spawn_enemy(&mut app, HERO_AT);
        spawn_enemy(&mut app, HERO_AT);
        app.update();
        assert_eq!(hero(&app, hero_entity).lives, 1);
        assert!(app.world().get::<Blinking>(hero_entity).is_some());

        app.update();
        assert_eq!(hero(&app, hero_entity).lives, 1);
    }

    #[test]
    fn fireball_hurts_and_disappears() {
        let (mut app, hero_entity) = test_app();
        let fireball = app
            .world_mut()
            .spawn((Fireball, Position(HERO_AT), Hitbox(SIZE)))
            .id();
        app.update();
        assert_eq!(hero(&app, hero_entity).lives, 1);
        assert!(app.world().get_entity(fireball).is_err());
    }

    #[test]
    fn potion_heals_and_scores() {
        let (mut app, hero_entity) = test_app();
        app.world_mut()
            .spawn((Healing { score: 50 }, Position(HERO_AT), Hitbox(SIZE)));
        app.update();
        assert_eq!(hero(&app, hero_entity).lives, 3);
        assert_eq!(hero(&app, hero_entity).score, 50);
    }

    #[test]
    fn stomping_boss_resets_hero_and_enrages() {
        let (mut app, hero_entity) = test_app();
        let boss = spawn_boss(&mut app, 5, 1);
        app.update();
        let boss_state = app.world().get::<Boss>(boss).unwrap();
        assert_eq!((boss_state.lives, boss_state.normal_lives), (4, 0));
        assert_eq!(app.world().get::<Hitbox>(boss).unwrap().0, ANGRY_SIZE);
        assert_eq!(app.world().get::<Shooter>(boss).unwrap().maximum_projectiles, 4);
        assert_eq!(
            app.world().get::<Position>(hero_entity).unwrap().0,
            HERO_RESET_POSITION
        );
        assert!(app.world().get::<Blinking>(hero_entity).is_some());
        assert!(game_ended(&app).is_empty());
    }

    #[test]
    fn last_boss_life_wins() {
        let (mut app, _) = test_app();
        let boss = spawn_boss(&mut app, 1, 0);
        app.update();
        assert!(app.world().get_entity(boss).is_err());
        assert_eq!(game_ended(&app), vec![GameEnded::Victory]);
    }

    #[test]
    fn last_hero_life_loses() {
        let (mut app, hero_entity) = test_app();
        app.world_mut().get_mut::<Hero>(hero_entity).unwrap().lives = 1;
        spawn_enemy(&mut app, HERO_AT);
        app.update();
        assert!(app.world().get_entity(hero_entity).is_err());
        assert_eq!(game_ended(&app), vec![GameEnded::Defeat]);
    }

    #[test]
    fn touching_edges_do_not_overlap() {
        let a = Rect::new(0.0, 0.0, 10.0, 10.0);
        assert!(!overlaps(a, Rect::new(10.0, 0.0, 20.0, 10.0)));
        assert!(overlaps(a, Rect::new(9.0, 9.0, 20.0, 20.0)));
    }
}
