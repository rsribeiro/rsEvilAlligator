use bevy::{
    asset::AssetMetaCheck,
    camera::ScalingMode,
    diagnostic::FrameTimeDiagnosticsPlugin,
    ecs::system::SystemParam,
    prelude::*,
    window::{CursorOptions, WindowResolution},
};

use crate::{
    atlas::{AtlasPlugin, SpriteAtlas},
    collision::{CollisionPlugin, Hitbox},
    config::{ConfigPlugin, SceneConfig},
    enemy::EnemyPlugin,
    entity_factory::EntityFactoryPlugin,
    flow::FlowPlugin,
    hero::HeroPlugin,
    hud::HudPlugin,
    movement::MovementPlugin,
    music::MusicPlugin,
    screen::{Position, SCREEN_HEIGHT, SCREEN_WIDTH, ScreenPlugin, layer},
};

const SCENE_PATH: &str = "scene.json";
const LOGIC_HZ: f64 = 60.0;

#[derive(States, Debug, Default, Clone, Copy, PartialEq, Eq, Hash)]
pub enum GameState {
    #[default]
    Loading,
    WaitingInput,
    Running,
    Paused,
    GameOver,
}

#[derive(SystemSet, Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum GameSystems {
    Spawn,
    Control,
    Movement,
    Combat,
    Bounds,
    Effects,
}

#[derive(Resource)]
pub struct GameAssets {
    pub atlas: Handle<SpriteAtlas>,
    pub font: Handle<Font>,
}

#[derive(SystemParam)]
pub struct Sprites<'w> {
    assets: Res<'w, GameAssets>,
    atlases: Res<'w, Assets<SpriteAtlas>>,
}

impl Sprites<'_> {
    pub fn atlas(&self) -> &SpriteAtlas {
        self.atlases
            .get(&self.assets.atlas)
            .expect("o atlas é carregado antes do jogo começar")
    }

    pub fn bundle(&self, name: &str, position: Vec2, z: f32) -> Option<impl Bundle + use<>> {
        let atlas = self.atlas();
        let (Some(sprite), Some(region)) = (atlas.sprite(name), atlas.region(name)) else {
            warn!("Sprite '{name}' não existe no atlas");
            return None;
        };
        Some((
            Name::new(name.to_string()),
            sprite,
            Position(position),
            Hitbox(region.size),
            Transform::from_xyz(0.0, 0.0, z),
        ))
    }
}

pub fn run() {
    App::new()
        .add_plugins(
            DefaultPlugins
                .set(WindowPlugin {
                    primary_window: Some(Window {
                        title: "Evil Alligator".into(),
                        name: Some("evil_alligator".into()),
                        resolution: WindowResolution::new(
                            SCREEN_WIDTH as u32,
                            SCREEN_HEIGHT as u32,
                        ),
                        resizable: false,
                        ..default()
                    }),
                    primary_cursor_options: Some(CursorOptions {
                        visible: false,
                        ..default()
                    }),
                    ..default()
                })
                .set(AssetPlugin {
                    meta_check: AssetMetaCheck::Never,
                    ..default()
                })
                .set(ImagePlugin::default_nearest()),
        )
        .add_plugins(FrameTimeDiagnosticsPlugin::default())
        .init_state::<GameState>()
        .add_plugins(configure_game_systems)
        .add_plugins((
            AtlasPlugin,
            ConfigPlugin,
            ScreenPlugin,
            MovementPlugin,
            HeroPlugin,
            EnemyPlugin,
            EntityFactoryPlugin,
            CollisionPlugin,
            FlowPlugin,
            HudPlugin,
            MusicPlugin,
        ))
        .insert_resource(ClearColor(Color::WHITE))
        .add_systems(Startup, (setup_camera, load_scene))
        .add_systems(Update, load_game_assets.run_if(in_state(GameState::Loading)))
        .add_systems(OnExit(GameState::WaitingInput), spawn_main_background)
        .add_plugins(window_icon_plugin)
        .run();
}

pub(crate) fn configure_game_systems(app: &mut App) {
    app.insert_resource(Time::<Fixed>::from_hz(LOGIC_HZ))
        .configure_sets(
            FixedUpdate,
            (
                GameSystems::Spawn,
                GameSystems::Control,
                GameSystems::Movement,
                GameSystems::Combat,
                GameSystems::Bounds,
                GameSystems::Effects,
            )
                .chain()
                .run_if(in_state(GameState::Running)),
        );
}

#[derive(Resource)]
struct SceneHandle(Handle<SceneConfig>);

fn load_scene(mut commands: Commands, asset_server: Res<AssetServer>) {
    commands.insert_resource(SceneHandle(asset_server.load(SCENE_PATH)));
}

fn load_game_assets(
    mut commands: Commands,
    scene: Res<SceneHandle>,
    scenes: Res<Assets<SceneConfig>>,
    game_assets: Option<Res<GameAssets>>,
    asset_server: Res<AssetServer>,
    mut next_state: ResMut<NextState<GameState>>,
    mut reported_failure: Local<bool>,
) {
    let mut report_failure = |what: &str| {
        if !*reported_failure {
            error!("Falha ao carregar {what}");
            *reported_failure = true;
        }
    };

    let Some(game_assets) = game_assets else {
        if let Some(config) = scenes.get(&scene.0) {
            commands.insert_resource(GameAssets {
                atlas: asset_server.load(config.atlas.clone()),
                font: asset_server.load(config.font.clone()),
            });
            commands.insert_resource(config.clone());
        } else if asset_server.load_state(&scene.0).is_failed() {
            report_failure(&format!("'{SCENE_PATH}'"));
        }
        return;
    };

    let atlas_loaded = asset_server.is_loaded_with_dependencies(&game_assets.atlas);
    let font_loaded = asset_server.is_loaded(&game_assets.font);
    if atlas_loaded && font_loaded {
        next_state.set(GameState::WaitingInput);
    } else if asset_server
        .get_recursive_dependency_load_state(&game_assets.atlas)
        .is_some_and(|state| state.is_failed())
    {
        report_failure("o atlas ou suas texturas");
    } else if asset_server.load_state(&game_assets.font).is_failed() {
        report_failure("a fonte");
    }
}

pub fn spawn_background(commands: &mut Commands, sprites: &Sprites, name: &str) {
    if let Some(bundle) = sprites.bundle(
        name,
        Vec2::new(SCREEN_WIDTH / 2.0, SCREEN_HEIGHT / 2.0),
        layer::BACKGROUND,
    ) {
        commands.spawn(bundle);
    }
}

fn spawn_main_background(mut commands: Commands, sprites: Sprites, config: Res<SceneConfig>) {
    spawn_background(&mut commands, &sprites, &config.main_background);
}

fn setup_camera(mut commands: Commands) {
    commands.spawn((
        Camera2d,
        Projection::Orthographic(OrthographicProjection {
            scaling_mode: ScalingMode::Fixed {
                width: SCREEN_WIDTH,
                height: SCREEN_HEIGHT,
            },
            ..OrthographicProjection::default_2d()
        }),
    ));
}

#[cfg(target_arch = "wasm32")]
fn window_icon_plugin(_app: &mut App) {}

#[cfg(not(target_arch = "wasm32"))]
const WINDOW_ICON_PATH: &str = "icone.png";

#[cfg(not(target_arch = "wasm32"))]
#[derive(Resource)]
struct PendingWindowIcon(Handle<Image>);

#[cfg(not(target_arch = "wasm32"))]
fn window_icon_plugin(app: &mut App) {
    app.add_systems(Startup, load_window_icon).add_systems(
        Update,
        set_window_icon.run_if(resource_exists::<PendingWindowIcon>),
    );
}

#[cfg(not(target_arch = "wasm32"))]
fn load_window_icon(mut commands: Commands, asset_server: Res<AssetServer>) {
    commands.insert_resource(PendingWindowIcon(asset_server.load(WINDOW_ICON_PATH)));
}

#[cfg(not(target_arch = "wasm32"))]
fn set_window_icon(
    _main_thread: bevy::ecs::system::NonSendMarker,
    mut commands: Commands,
    pending: Res<PendingWindowIcon>,
    asset_server: Res<AssetServer>,
    images: Res<Assets<Image>>,
    window: Single<Entity, With<bevy::window::PrimaryWindow>>,
) {
    if asset_server.load_state(&pending.0).is_failed() {
        warn!("Não foi possível carregar o ícone da janela ({WINDOW_ICON_PATH})");
        commands.remove_resource::<PendingWindowIcon>();
        return;
    }
    let Some(image) = images.get(&pending.0) else {
        return;
    };
    bevy::winit::WINIT_WINDOWS.with_borrow(|winit_windows| {
        let Some(winit_window) = winit_windows.get_window(*window) else {
            return;
        };
        let icon = image
            .clone()
            .try_into_dynamic()
            .map_err(|err| err.to_string())
            .and_then(|dynamic| {
                let rgba = dynamic.to_rgba8();
                let (width, height) = rgba.dimensions();
                winit::window::Icon::from_rgba(rgba.into_raw(), width, height)
                    .map_err(|err| err.to_string())
            });
        match icon {
            Ok(icon) => winit_window.set_window_icon(Some(icon)),
            Err(err) => warn!("Não foi possível definir o ícone da janela: {err}"),
        }
        commands.remove_resource::<PendingWindowIcon>();
    });
}
