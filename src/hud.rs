use bevy::{
    diagnostic::{DiagnosticsStore, FrameTimeDiagnosticsPlugin},
    prelude::*,
    sprite::Anchor,
};

use crate::{
    game::{GameAssets, GameState},
    hero::Hero,
    screen::{Position, SCREEN_HEIGHT, SCREEN_WIDTH, layer},
};

const PROMPT: &str = "Press ENTER to start...";
const PROMPT_SIZE: f32 = 72.0;
const LABEL_SIZE: f32 = 48.0;
const HUD_MARGIN: f32 = 5.0;

pub struct HudPlugin;

impl Plugin for HudPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(OnEnter(GameState::WaitingInput), spawn_prompt)
            .add_systems(OnExit(GameState::WaitingInput), spawn_labels)
            .add_systems(Update, update_labels.run_if(in_state(GameState::Running)));
    }
}

#[derive(Component, Debug, Clone, Copy, PartialEq, Eq)]
pub enum Label {
    HeroLives,
    Score,
    FramesPerSecond,
    EngineVersion,
}

fn text_bundle(
    assets: &GameAssets,
    text: &str,
    size: f32,
    position: Vec2,
) -> impl Bundle + use<> {
    (
        Text2d::new(text),
        TextFont {
            font: assets.font.clone().into(),
            font_size: FontSize::Px(size),
            ..default()
        },
        TextColor(Color::BLACK),
        Position(position),
        Transform::from_xyz(0.0, 0.0, layer::HUD),
    )
}

fn spawn_prompt(mut commands: Commands, assets: Res<GameAssets>) {
    commands.spawn((
        text_bundle(
            &assets,
            PROMPT,
            PROMPT_SIZE,
            Vec2::new(SCREEN_WIDTH / 2.0, SCREEN_HEIGHT / 2.0),
        ),
        DespawnOnExit(GameState::WaitingInput),
    ));
}

fn spawn_labels(mut commands: Commands, assets: Res<GameAssets>) {
    let (left, right) = (HUD_MARGIN, SCREEN_WIDTH - HUD_MARGIN);
    let (top, bottom) = (HUD_MARGIN, SCREEN_HEIGHT - HUD_MARGIN);
    let labels = [
        (Label::HeroLives, Vec2::new(left, top), Anchor::TOP_LEFT),
        (Label::Score, Vec2::new(right, top), Anchor::TOP_RIGHT),
        (Label::FramesPerSecond, Vec2::new(left, bottom), Anchor::BOTTOM_LEFT),
        (Label::EngineVersion, Vec2::new(right, bottom), Anchor::BOTTOM_RIGHT),
    ];
    for (label, position, anchor) in labels {
        commands.spawn((label, anchor, text_bundle(&assets, "", LABEL_SIZE, position)));
    }
}

fn label_text(label: Label, hero: &Hero, fps: Option<f64>) -> String {
    match label {
        Label::HeroLives => hero.lives.to_string(),
        Label::Score => hero.score.to_string(),
        Label::FramesPerSecond => fps.map_or_else(String::new, |fps| format!("{fps:.0}")),
        Label::EngineVersion => concat!("v", env!("CARGO_PKG_VERSION")).to_string(),
    }
}

fn update_labels(
    diagnostics: Res<DiagnosticsStore>,
    hero: Query<&Hero>,
    mut labels: Query<(&Label, &mut Text2d)>,
) {
    let Ok(hero) = hero.single() else {
        return;
    };
    let fps = diagnostics
        .get(&FrameTimeDiagnosticsPlugin::FPS)
        .and_then(|fps| fps.smoothed());
    for (label, mut text) in &mut labels {
        let new_text = label_text(*label, hero, fps);
        if text.0 != new_text {
            text.0 = new_text;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn label_texts() {
        let hero = Hero { lives: 3, score: 450 };
        assert_eq!(label_text(Label::HeroLives, &hero, None), "3");
        assert_eq!(label_text(Label::Score, &hero, None), "450");
        assert_eq!(label_text(Label::FramesPerSecond, &hero, Some(59.6)), "60");
        assert!(label_text(Label::EngineVersion, &hero, None).starts_with('v'));
    }
}
