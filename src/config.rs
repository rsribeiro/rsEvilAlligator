use bevy::{
    asset::{AssetLoader, LoadContext, io::Reader},
    prelude::*,
};
use serde::{Deserialize, Serialize};

use crate::{enemy::BossConfig, entity_factory::EntityFactoryConfig, hero::HeroConfig};

pub struct ConfigPlugin;

impl Plugin for ConfigPlugin {
    fn build(&self, app: &mut App) {
        app.init_asset::<SceneConfig>()
            .init_asset_loader::<SceneConfigLoader>();
    }
}

#[derive(Asset, Resource, TypePath, Serialize, Deserialize, Debug, Clone)]
#[serde(default)]
pub struct SceneConfig {
    pub atlas: String,
    pub font: String,
    pub main_background: String,
    pub defeat_background: String,
    pub victory_background: String,
    pub hero_config: HeroConfig,
    pub boss_config: BossConfig,
    pub entity_factory_config: EntityFactoryConfig,
    pub boss_cycle: u32,
    pub new_body_cycle: u64,
    pub normal_music: String,
    pub boss_music: String,
    pub game_over_music: String,
    pub victory_music: String,
}

impl Default for SceneConfig {
    fn default() -> SceneConfig {
        SceneConfig {
            atlas: "evil_alligator.atlas".to_string(),
            font: "cmunrm.ttf".to_string(),
            main_background: "cenario".to_string(),
            defeat_background: "inferno".to_string(),
            victory_background: "ceu".to_string(),
            hero_config: HeroConfig::default(),
            boss_config: BossConfig::default(),
            entity_factory_config: EntityFactoryConfig::default(),
            boss_cycle: 11,
            new_body_cycle: 210,
            normal_music: "music/normal.ogg".to_string(),
            boss_music: "music/boss.ogg".to_string(),
            game_over_music: "music/gameover.ogg".to_string(),
            victory_music: "music/victory.ogg".to_string(),
        }
    }
}

#[derive(Default, TypePath)]
pub struct SceneConfigLoader;

impl AssetLoader for SceneConfigLoader {
    type Asset = SceneConfig;
    type Settings = ();
    type Error = BevyError;

    async fn load(
        &self,
        reader: &mut dyn Reader,
        _settings: &(),
        _load_context: &mut LoadContext<'_>,
    ) -> Result<SceneConfig, BevyError> {
        let mut bytes = Vec::new();
        reader.read_to_end(&mut bytes).await?;
        Ok(serde_json::from_slice(&bytes)?)
    }

    fn extensions(&self) -> &[&str] {
        &["json"]
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::entity_factory::FactoryType;

    #[test]
    fn partial_file_keeps_defaults() {
        let config: SceneConfig =
            serde_json::from_str(r#"{ "boss_cycle": 20, "boss_config": { "lives": 15 } }"#)
                .unwrap();
        assert_eq!(config.boss_cycle, 20);
        assert_eq!(config.boss_config.lives, 15);
        assert_eq!(config.boss_config.sprite, "chefe");
        assert_eq!(config.new_body_cycle, 210);
    }

    #[test]
    fn parses_project_scene() {
        let text = std::fs::read_to_string(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/assets/scene.json"
        ));
        let Ok(text) = text else { return };
        let config: SceneConfig = serde_json::from_str(&text).unwrap();
        assert_eq!(config.boss_config.shooter_config.projectile_sprite, "bossfireball");
        assert!(matches!(
            config.entity_factory_config.factory_type,
            FactoryType::Random
        ));
        assert_eq!(config.entity_factory_config.healing_interval, Some(3));
    }
}
