use bevy::{audio::Volume, prelude::*};

use crate::config::SceneConfig;

const MUSIC_VOLUME: f32 = 0.75;

pub struct MusicPlugin;

impl Plugin for MusicPlugin {
    fn build(&self, app: &mut App) {
        app.add_message::<ChangeMusic>().add_systems(
            Update,
            change_music.run_if(resource_exists::<SceneConfig>),
        );
    }
}

#[derive(Message, Debug, Clone, Copy, PartialEq, Eq)]
pub enum ChangeMusic {
    Normal,
    Boss,
    GameOver,
    Victory,
    Stop,
}

#[derive(Component)]
struct Music;

fn change_music(
    mut commands: Commands,
    mut requests: MessageReader<ChangeMusic>,
    config: Res<SceneConfig>,
    asset_server: Res<AssetServer>,
    playing: Query<Entity, With<Music>>,
) {
    let Some(track) = requests.read().last() else {
        return;
    };
    for entity in &playing {
        commands.entity(entity).despawn();
    }
    let path = match track {
        ChangeMusic::Normal => &config.normal_music,
        ChangeMusic::Boss => &config.boss_music,
        ChangeMusic::GameOver => &config.game_over_music,
        ChangeMusic::Victory => &config.victory_music,
        ChangeMusic::Stop => return,
    };
    info!("Tocando música '{path}'");
    commands.spawn((
        Music,
        AudioPlayer::new(asset_server.load(path.clone())),
        PlaybackSettings {
            volume: Volume::Linear(MUSIC_VOLUME),
            ..PlaybackSettings::LOOP
        },
    ));
}
