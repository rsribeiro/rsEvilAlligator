use bevy::prelude::*;

use crate::{
    collision::GameEnded,
    config::SceneConfig,
    game::{GameState, Sprites, spawn_background},
    music::ChangeMusic,
    screen::Position,
};

pub struct FlowPlugin;

impl Plugin for FlowPlugin {
    fn build(&self, app: &mut App) {
        let in_match = in_state(GameState::Running).or_else(in_state(GameState::Paused));
        app.add_systems(
            Update,
            (
                start_game.run_if(in_state(GameState::WaitingInput)),
                (toggle_pause, give_up, finish_match)
                    .chain()
                    .run_if(in_match),
                leave_game_over.run_if(in_state(GameState::GameOver)),
            ),
        )
        .add_systems(OnExit(GameState::WaitingInput), play_normal_music)
        .add_systems(OnEnter(GameState::GameOver), show_game_over)
        .add_systems(OnExit(GameState::GameOver), clear_game_over);
    }
}

#[derive(Resource, Debug, Clone, Copy, PartialEq, Eq)]
pub struct Outcome(pub GameEnded);

fn just_pressed(
    keys: &ButtonInput<KeyCode>,
    gamepads: &Query<&Gamepad>,
    key_codes: &[KeyCode],
    buttons: &[GamepadButton],
) -> bool {
    keys.any_just_pressed(key_codes.iter().copied())
        || gamepads
            .iter()
            .any(|gamepad| gamepad.any_just_pressed(buttons.iter().copied()))
}

fn start_game(
    keys: Res<ButtonInput<KeyCode>>,
    gamepads: Query<&Gamepad>,
    mut next_state: ResMut<NextState<GameState>>,
) {
    if just_pressed(
        &keys,
        &gamepads,
        &[KeyCode::Enter, KeyCode::NumpadEnter],
        &[GamepadButton::Start],
    ) {
        next_state.set(GameState::Running);
    }
}

fn play_normal_music(mut music: MessageWriter<ChangeMusic>) {
    music.write(ChangeMusic::Normal);
}

fn toggle_pause(
    keys: Res<ButtonInput<KeyCode>>,
    gamepads: Query<&Gamepad>,
    state: Res<State<GameState>>,
    mut next_state: ResMut<NextState<GameState>>,
) {
    if just_pressed(
        &keys,
        &gamepads,
        &[KeyCode::KeyP, KeyCode::Pause],
        &[GamepadButton::Start],
    ) {
        next_state.set(match state.get() {
            GameState::Paused => GameState::Running,
            _ => GameState::Paused,
        });
    }
}

fn give_up(keys: Res<ButtonInput<KeyCode>>, mut game_ended: MessageWriter<GameEnded>) {
    if keys.just_pressed(KeyCode::Escape) {
        game_ended.write(GameEnded::Defeat);
    }
}

fn finish_match(
    mut commands: Commands,
    mut game_ended: MessageReader<GameEnded>,
    mut next_state: ResMut<NextState<GameState>>,
) {
    if let Some(&outcome) = game_ended.read().next() {
        info!("Fim de jogo: {outcome:?}");
        commands.insert_resource(Outcome(outcome));
        next_state.set(GameState::GameOver);
    }
}

fn show_game_over(
    mut commands: Commands,
    outcome: Res<Outcome>,
    config: Res<SceneConfig>,
    sprites: Sprites,
    entities: Query<Entity, With<Position>>,
    mut music: MessageWriter<ChangeMusic>,
) {
    for entity in &entities {
        commands.entity(entity).despawn();
    }
    let (background, track) = match outcome.0 {
        GameEnded::Victory => (&config.victory_background, ChangeMusic::Victory),
        GameEnded::Defeat => (&config.defeat_background, ChangeMusic::GameOver),
    };
    spawn_background(&mut commands, &sprites, background);
    music.write(track);
}

#[cfg(not(target_arch = "wasm32"))]
fn leave_game_over(
    keys: Res<ButtonInput<KeyCode>>,
    gamepads: Query<&Gamepad>,
    mut exit: MessageWriter<AppExit>,
) {
    if just_pressed(
        &keys,
        &gamepads,
        &[KeyCode::Enter, KeyCode::NumpadEnter, KeyCode::Escape],
        &[GamepadButton::Start],
    ) {
        exit.write(AppExit::Success);
    }
}

#[cfg(target_arch = "wasm32")]
fn leave_game_over(
    keys: Res<ButtonInput<KeyCode>>,
    mut next_state: ResMut<NextState<GameState>>,
) {
    if keys.any_just_pressed([KeyCode::Escape, KeyCode::Enter, KeyCode::NumpadEnter]) {
        next_state.set(GameState::WaitingInput);
    }
}

fn clear_game_over(
    mut commands: Commands,
    entities: Query<Entity, With<Position>>,
    mut music: MessageWriter<ChangeMusic>,
) {
    for entity in &entities {
        commands.entity(entity).despawn();
    }
    commands.remove_resource::<Outcome>();
    music.write(ChangeMusic::Stop);
}

#[cfg(test)]
mod tests {
    use super::*;
    use bevy::state::app::StatesPlugin;

    fn test_app() -> App {
        let mut app = App::new();
        let in_match = in_state(GameState::Running).or_else(in_state(GameState::Paused));
        app.add_plugins((MinimalPlugins, StatesPlugin))
            .insert_state(GameState::WaitingInput)
            .init_resource::<ButtonInput<KeyCode>>()
            .add_message::<GameEnded>()
            .add_systems(
                Update,
                (
                    start_game.run_if(in_state(GameState::WaitingInput)),
                    (toggle_pause, give_up, finish_match)
                        .chain()
                        .run_if(in_match),
                ),
            );
        app
    }

    fn tap(app: &mut App, key: KeyCode) {
        app.world_mut().resource_mut::<ButtonInput<KeyCode>>().press(key);
        app.update();
        let mut keys = app.world_mut().resource_mut::<ButtonInput<KeyCode>>();
        keys.release(key);
        keys.clear();
        app.update();
    }

    fn state(app: &App) -> GameState {
        *app.world().resource::<State<GameState>>().get()
    }

    #[test]
    fn enter_starts_and_p_toggles_pause() {
        let mut app = test_app();
        tap(&mut app, KeyCode::KeyP);
        assert_eq!(state(&app), GameState::WaitingInput, "P não começa o jogo");

        tap(&mut app, KeyCode::Enter);
        assert_eq!(state(&app), GameState::Running);
        tap(&mut app, KeyCode::KeyP);
        assert_eq!(state(&app), GameState::Paused);
        tap(&mut app, KeyCode::KeyP);
        assert_eq!(state(&app), GameState::Running);
    }

    #[test]
    fn escape_gives_up_even_when_paused() {
        let mut app = test_app();
        tap(&mut app, KeyCode::Enter);
        tap(&mut app, KeyCode::KeyP);
        tap(&mut app, KeyCode::Escape);
        assert_eq!(state(&app), GameState::GameOver);
        assert_eq!(
            app.world().resource::<Outcome>(),
            &Outcome(GameEnded::Defeat)
        );
    }

    #[test]
    fn game_ended_message_finishes_match() {
        let mut app = test_app();
        tap(&mut app, KeyCode::Enter);
        app.world_mut().write_message(GameEnded::Victory);
        app.update();
        app.update();
        assert_eq!(state(&app), GameState::GameOver);
        assert_eq!(
            app.world().resource::<Outcome>(),
            &Outcome(GameEnded::Victory)
        );
    }

    #[test]
    fn leaving_game_over_clears_screen_and_music() {
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, StatesPlugin))
            .insert_state(GameState::GameOver)
            .add_message::<ChangeMusic>()
            .insert_resource(Outcome(GameEnded::Defeat))
            .add_systems(OnExit(GameState::GameOver), clear_game_over);
        let background = app.world_mut().spawn(Position(Vec2::ZERO)).id();
        app.update();

        app.world_mut()
            .resource_mut::<NextState<GameState>>()
            .set(GameState::WaitingInput);
        app.update();

        assert!(app.world().get_entity(background).is_err());
        assert!(app.world().get_resource::<Outcome>().is_none());
        let music = app.world().resource::<Messages<ChangeMusic>>();
        assert!(
            music
                .iter_current_update_messages()
                .any(|m| *m == ChangeMusic::Stop)
        );
    }
}
