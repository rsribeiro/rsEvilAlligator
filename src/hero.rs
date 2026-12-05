use std::time::Duration;

use bevy::prelude::*;
use serde::{Deserialize, Serialize};

use crate::{
    config::SceneConfig,
    game::{GameState, GameSystems, Sprites},
    movement::Velocity,
    screen::{Position, layer},
};

const HERO_FEET_HEIGHT: f32 = 10.0;
const GROUND_Y: f32 = 425.0;
const JUMP_PEAK_Y: f32 = 300.0;
const JUMP_SPEED: f32 = 400.0;
const FALL_SPEED: f32 = 200.0;
const WALK_SPEED: f32 = 250.0;
const MIN_X: f32 = 15.0;
const MAX_X: f32 = 785.0;
const BLINK_DURATION: Duration = Duration::from_millis(1250);
const BLINK_PERIOD_SECS: f32 = 0.15;

pub struct HeroPlugin;

impl Plugin for HeroPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(OnExit(GameState::WaitingInput), spawn_hero)
            .add_systems(
                FixedUpdate,
                (
                    control_hero.in_set(GameSystems::Control),
                    clamp_hero.in_set(GameSystems::Bounds),
                    blink_hero.in_set(GameSystems::Effects),
                ),
            );
    }
}

#[derive(Serialize, Deserialize, Debug, Clone)]
#[serde(default)]
pub struct HeroConfig {
    pub sprite: String,
    pub position: Vec2,
    pub lives: i32,
}

impl Default for HeroConfig {
    fn default() -> HeroConfig {
        HeroConfig {
            sprite: "heroi".to_string(),
            position: Vec2::new(425.0, GROUND_Y),
            lives: 5,
        }
    }
}

#[derive(Component, Debug, Clone, Copy)]
#[require(Velocity)]
pub struct Hero {
    pub lives: i32,
    pub score: i32,
}

#[derive(Component, Debug, Default, Clone, Copy)]
pub struct Blinking {
    pub elapsed: Duration,
}

pub fn hero_body_feet_area(size: Vec2, center: Vec2) -> (Rect, Rect) {
    let area = Rect::from_center_size(center, size);
    let feet_top = area.max.y - HERO_FEET_HEIGHT;
    (
        Rect::from_corners(area.min, Vec2::new(area.max.x, feet_top)),
        Rect::from_corners(Vec2::new(area.min.x, feet_top), area.max),
    )
}

fn spawn_hero(mut commands: Commands, sprites: Sprites, scene: Res<SceneConfig>) {
    let config = &scene.hero_config;
    if let Some(bundle) = sprites.bundle(&config.sprite, config.position, layer::HERO) {
        commands.spawn((
            bundle,
            Hero {
                lives: config.lives,
                score: 0,
            },
        ));
    }
}

#[derive(Debug, Default, Clone, Copy)]
struct HeroInput {
    up: bool,
    left: bool,
    right: bool,
}

impl HeroInput {
    fn read(keys: &ButtonInput<KeyCode>, gamepads: &Query<&Gamepad>) -> Self {
        let pressed = |codes: [KeyCode; 2], button: GamepadButton| {
            keys.any_pressed(codes) || gamepads.iter().any(|gamepad| gamepad.pressed(button))
        };
        HeroInput {
            up: pressed([KeyCode::ArrowUp, KeyCode::KeyW], GamepadButton::DPadUp),
            left: pressed([KeyCode::ArrowLeft, KeyCode::KeyA], GamepadButton::DPadLeft),
            right: pressed([KeyCode::ArrowRight, KeyCode::KeyD], GamepadButton::DPadRight),
        }
    }
}

fn hero_velocity(current: Vec2, y: f32, input: HeroInput) -> Vec2 {
    let vy = if y >= GROUND_Y {
        if input.up { -JUMP_SPEED } else { 0.0 }
    } else if y <= JUMP_PEAK_Y {
        FALL_SPEED
    } else {
        current.y
    };
    let vx = match (input.left, input.right) {
        (false, true) => WALK_SPEED,
        (true, false) => -WALK_SPEED,
        _ => 0.0,
    };
    Vec2::new(vx, vy)
}

fn control_hero(
    keys: Res<ButtonInput<KeyCode>>,
    gamepads: Query<&Gamepad>,
    mut hero: Query<(&Position, &mut Velocity), With<Hero>>,
) {
    let input = HeroInput::read(&keys, &gamepads);
    for (position, mut velocity) in &mut hero {
        velocity.0 = hero_velocity(velocity.0, position.0.y, input);
    }
}

fn clamp_hero(mut hero: Query<&mut Position, With<Hero>>) {
    for mut position in &mut hero {
        let clamped = Vec2::new(
            position.0.x.clamp(MIN_X, MAX_X),
            position.0.y.min(GROUND_Y),
        );
        if clamped != position.0 {
            position.0 = clamped;
        }
    }
}

fn blink_visible(elapsed: Duration) -> bool {
    (elapsed.as_secs_f32() / BLINK_PERIOD_SECS) as i32 % 2 == 0
}

fn blink_hero(
    mut commands: Commands,
    time: Res<Time>,
    mut hero: Query<(Entity, &mut Blinking, &mut Visibility), With<Hero>>,
) {
    for (entity, mut blinking, mut visibility) in &mut hero {
        blinking.elapsed += time.delta();
        if blinking.elapsed > BLINK_DURATION {
            commands.entity(entity).remove::<Blinking>();
            *visibility = Visibility::Inherited;
        } else if blink_visible(blinking.elapsed) {
            *visibility = Visibility::Inherited;
        } else {
            *visibility = Visibility::Hidden;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{game::configure_game_systems, movement::MovementPlugin};
    use bevy::{state::app::StatesPlugin, time::TimeUpdateStrategy};

    fn test_app(state: GameState) -> (App, Entity) {
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, StatesPlugin))
            .insert_state(state)
            .insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_secs_f64(
                1.0 / 60.0,
            )))
            .init_resource::<ButtonInput<KeyCode>>()
            .add_plugins((configure_game_systems, MovementPlugin))
            .add_systems(
                FixedUpdate,
                (
                    control_hero.in_set(GameSystems::Control),
                    clamp_hero.in_set(GameSystems::Bounds),
                    blink_hero.in_set(GameSystems::Effects),
                ),
            );
        let hero = app
            .world_mut()
            .spawn((
                Hero { lives: 5, score: 0 },
                Position(Vec2::new(425.0, GROUND_Y)),
                Visibility::default(),
            ))
            .id();
        (app, hero)
    }

    fn press(app: &mut App, key: KeyCode) {
        app.world_mut().resource_mut::<ButtonInput<KeyCode>>().press(key);
    }

    fn position(app: &App, hero: Entity) -> Vec2 {
        app.world().get::<Position>(hero).unwrap().0
    }

    fn run_frames(app: &mut App, frames: usize) {
        for _ in 0..frames {
            app.update();
        }
    }

    #[test]
    fn walks_right_and_stops_at_wall() {
        let (mut app, hero) = test_app(GameState::Running);
        press(&mut app, KeyCode::ArrowRight);
        run_frames(&mut app, 31);
        let x = position(&app, hero).x;
        assert!((540.0..=560.0).contains(&x), "x = {x}");

        run_frames(&mut app, 120);
        assert_eq!(position(&app, hero).x, MAX_X);
    }

    #[test]
    fn jumps_and_lands() {
        let (mut app, hero) = test_app(GameState::Running);
        press(&mut app, KeyCode::KeyW);
        run_frames(&mut app, 10);
        assert!(position(&app, hero).y < GROUND_Y - 50.0);

        app.world_mut()
            .resource_mut::<ButtonInput<KeyCode>>()
            .release(KeyCode::KeyW);
        let (mut min_y, mut max_y) = (f32::MAX, f32::MIN);
        for _ in 0..90 {
            app.update();
            let y = position(&app, hero).y;
            min_y = min_y.min(y);
            max_y = max_y.max(y);
        }
        assert!(min_y >= JUMP_PEAK_Y - 10.0, "subiu demais: {min_y}");
        assert_eq!(max_y, GROUND_Y, "afundou no chão");
        assert_eq!(position(&app, hero).y, GROUND_Y, "não voltou ao chão");
    }

    #[test]
    fn blinking_ends_visible() {
        let (mut app, hero) = test_app(GameState::Running);
        app.world_mut().entity_mut(hero).insert(Blinking::default());
        run_frames(&mut app, 15);
        assert_eq!(app.world().get::<Visibility>(hero), Some(&Visibility::Hidden));
        run_frames(&mut app, 80);
        assert!(app.world().get::<Blinking>(hero).is_none());
        assert_eq!(app.world().get::<Visibility>(hero), Some(&Visibility::Inherited));
    }

    #[test]
    fn logic_is_paused_outside_running() {
        let (mut app, hero) = test_app(GameState::Loading);
        press(&mut app, KeyCode::ArrowRight);
        run_frames(&mut app, 30);
        assert_eq!(position(&app, hero), Vec2::new(425.0, GROUND_Y));
    }

    const NONE: HeroInput = HeroInput {
        up: false,
        left: false,
        right: false,
    };

    #[test]
    fn jumps_only_from_ground() {
        let up = HeroInput { up: true, ..NONE };
        assert_eq!(hero_velocity(Vec2::ZERO, GROUND_Y, up).y, -JUMP_SPEED);
        assert_eq!(hero_velocity(Vec2::ZERO, GROUND_Y, NONE).y, 0.0);
        assert_eq!(hero_velocity(Vec2::new(0.0, FALL_SPEED), 350.0, up).y, FALL_SPEED);
    }

    #[test]
    fn falls_after_peak() {
        let v = hero_velocity(Vec2::new(0.0, -JUMP_SPEED), JUMP_PEAK_Y, NONE);
        assert_eq!(v.y, FALL_SPEED);
    }

    #[test]
    fn opposite_directions_cancel() {
        let both = HeroInput {
            left: true,
            right: true,
            ..NONE
        };
        assert_eq!(hero_velocity(Vec2::ZERO, GROUND_Y, both).x, 0.0);
        let right = HeroInput { right: true, ..NONE };
        assert_eq!(hero_velocity(Vec2::ZERO, GROUND_Y, right).x, WALK_SPEED);
    }

    #[test]
    fn feet_are_bottom_strip() {
        let (body, feet) = hero_body_feet_area(Vec2::new(20.0, 40.0), Vec2::new(100.0, 100.0));
        assert_eq!(body, Rect::new(90.0, 80.0, 110.0, 110.0));
        assert_eq!(feet, Rect::new(90.0, 110.0, 110.0, 120.0));
    }

    #[test]
    fn blink_alternates() {
        assert!(blink_visible(Duration::from_millis(100)));
        assert!(!blink_visible(Duration::from_millis(200)));
        assert!(blink_visible(Duration::from_millis(310)));
    }
}
