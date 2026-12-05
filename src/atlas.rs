use std::{collections::HashMap, fmt};

use bevy::{
    asset::{AssetLoader, LoadContext, io::Reader},
    prelude::*,
};

pub struct AtlasPlugin;

impl Plugin for AtlasPlugin {
    fn build(&self, app: &mut App) {
        app.init_asset::<SpriteAtlas>()
            .init_asset_loader::<SpriteAtlasLoader>();
    }
}

#[derive(Debug, Clone, Reflect)]
pub struct AtlasPage {
    pub texture: Handle<Image>,
    pub layout: Handle<TextureAtlasLayout>,
}

#[derive(Debug, Clone, Copy, Reflect)]
pub struct AtlasRegion {
    pub page: usize,
    pub index: usize,
    pub size: Vec2,
}

#[derive(Asset, Debug, Reflect)]
pub struct SpriteAtlas {
    pub pages: Vec<AtlasPage>,
    pub regions: HashMap<String, AtlasRegion>,
}

impl SpriteAtlas {
    pub fn region(&self, name: &str) -> Option<&AtlasRegion> {
        self.regions.get(name)
    }

    pub fn sprite(&self, name: &str) -> Option<Sprite> {
        let region = self.region(name)?;
        let page = &self.pages[region.page];
        Some(Sprite::from_atlas_image(
            page.texture.clone(),
            TextureAtlas {
                layout: page.layout.clone(),
                index: region.index,
            },
        ))
    }
}

#[derive(Default, TypePath)]
pub struct SpriteAtlasLoader;

impl AssetLoader for SpriteAtlasLoader {
    type Asset = SpriteAtlas;
    type Settings = ();
    type Error = BevyError;

    async fn load(
        &self,
        reader: &mut dyn Reader,
        _settings: &(),
        load_context: &mut LoadContext<'_>,
    ) -> Result<SpriteAtlas, BevyError> {
        let mut bytes = Vec::new();
        reader.read_to_end(&mut bytes).await?;
        let text = std::str::from_utf8(&bytes)?;
        let parsed = parse_atlas(text)?;

        let mut pages = Vec::with_capacity(parsed.len());
        let mut regions = HashMap::new();
        for (page_index, page) in parsed.into_iter().enumerate() {
            let texture_path = load_context.path().resolve_embed_str(&page.file)?;
            let texture = load_context.load(texture_path);

            let mut layout = TextureAtlasLayout::new_empty(page.size);
            for region in page.regions {
                if region.rotate {
                    warn!(
                        "Região '{}' rotacionada no atlas: rotação não é suportada",
                        region.name
                    );
                }
                let index = layout.add_texture(URect::from_corners(
                    region.xy,
                    region.xy + region.size,
                ));
                regions.insert(
                    region.name,
                    AtlasRegion {
                        page: page_index,
                        index,
                        size: region.size.as_vec2(),
                    },
                );
            }
            let layout =
                load_context.add_labeled_asset(format!("page{page_index}"), layout);
            pages.push(AtlasPage { texture, layout });
        }

        Ok(SpriteAtlas { pages, regions })
    }

    fn extensions(&self) -> &[&str] {
        &["atlas"]
    }
}

#[derive(Debug)]
pub struct AtlasParseError {
    line: usize,
    message: String,
}

impl fmt::Display for AtlasParseError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "atlas inválido (linha {}): {}", self.line, self.message)
    }
}

impl std::error::Error for AtlasParseError {}

#[derive(Debug, PartialEq)]
struct ParsedPage {
    file: String,
    size: UVec2,
    regions: Vec<ParsedRegion>,
}

#[derive(Debug, PartialEq)]
struct ParsedRegion {
    name: String,
    xy: UVec2,
    size: UVec2,
    rotate: bool,
}

fn parse_atlas(text: &str) -> Result<Vec<ParsedPage>, AtlasParseError> {
    let mut pages: Vec<ParsedPage> = Vec::new();
    let mut expecting_page = true;

    for (line_number, raw_line) in text.lines().enumerate() {
        let line_number = line_number + 1;
        let error = |message: String| AtlasParseError {
            line: line_number,
            message,
        };
        let line = raw_line.trim();
        if line.is_empty() {
            expecting_page = true;
            continue;
        }
        let indented = raw_line.starts_with(char::is_whitespace);

        match line.split_once(':') {
            None if expecting_page => {
                pages.push(ParsedPage {
                    file: line.to_string(),
                    size: UVec2::ZERO,
                    regions: Vec::new(),
                });
                expecting_page = false;
            }
            None => {
                let page = pages.last_mut().ok_or_else(|| error("região sem página".into()))?;
                page.regions.push(ParsedRegion {
                    name: line.to_string(),
                    xy: UVec2::ZERO,
                    size: UVec2::ZERO,
                    rotate: false,
                });
            }
            Some((key, value)) => {
                let key = key.trim();
                let value = value.trim();
                let page = pages
                    .last_mut()
                    .ok_or_else(|| error("atributo antes da primeira página".into()))?;
                match (indented, page.regions.last_mut()) {
                    (true, Some(region)) => match key {
                        "xy" => region.xy = parse_pair(value).map_err(error)?,
                        "size" => region.size = parse_pair(value).map_err(error)?,
                        "rotate" => region.rotate = value == "true",
                        _ => {}
                    },
                    (true, None) => return Err(error("atributo de região sem região".into())),
                    (false, _) => {
                        if key == "size" {
                            page.size = parse_pair(value).map_err(error)?;
                        }
                    }
                }
            }
        }
    }

    if let Some(page) = pages.iter().find(|page| page.size == UVec2::ZERO) {
        return Err(AtlasParseError {
            line: 0,
            message: format!("página '{}' sem tamanho", page.file),
        });
    }
    Ok(pages)
}

fn parse_pair(value: &str) -> Result<UVec2, String> {
    let (x, y) = value
        .split_once(',')
        .ok_or_else(|| format!("esperado par 'x, y', encontrado '{value}'"))?;
    let parse = |n: &str| {
        n.trim()
            .parse::<u32>()
            .map_err(|err| format!("número inválido '{n}': {err}"))
    };
    Ok(UVec2::new(parse(x)?, parse(y)?))
}

#[cfg(test)]
mod tests {
    use super::*;

    const SAMPLE: &str = "\
evil_alligator.png
size: 1606,1206
format: RGBA8888
filter: Nearest,Nearest
repeat: none
alma
  rotate: false
  xy: 903, 545
  size: 49, 57
  orig: 49, 57
  offset: 0, 0
  index: -1
tiro
  rotate: false
  xy: 939, 531
  size: 12, 12
  orig: 12, 12
  offset: 0, 0
  index: -1
";

    #[test]
    fn parses_single_page() {
        let pages = parse_atlas(SAMPLE).unwrap();
        assert_eq!(pages.len(), 1);
        let page = &pages[0];
        assert_eq!(page.file, "evil_alligator.png");
        assert_eq!(page.size, UVec2::new(1606, 1206));
        assert_eq!(
            page.regions,
            vec![
                ParsedRegion {
                    name: "alma".into(),
                    xy: UVec2::new(903, 545),
                    size: UVec2::new(49, 57),
                    rotate: false,
                },
                ParsedRegion {
                    name: "tiro".into(),
                    xy: UVec2::new(939, 531),
                    size: UVec2::new(12, 12),
                    rotate: false,
                },
            ]
        );
    }

    #[test]
    fn parses_multiple_pages() {
        let text = format!("\n{SAMPLE}\noutra.png\nsize: 64,64\nx\n  xy: 1, 2\n  size: 3, 4\n");
        let pages = parse_atlas(&text).unwrap();
        assert_eq!(pages.len(), 2);
        assert_eq!(pages[1].file, "outra.png");
        assert_eq!(pages[1].regions[0].xy, UVec2::new(1, 2));
    }

    #[test]
    fn parses_project_atlas() {
        let text = std::fs::read_to_string(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/assets/evil_alligator.atlas"
        ));
        let Ok(text) = text else { return };
        let pages = parse_atlas(&text).unwrap();
        let names: Vec<_> = pages[0].regions.iter().map(|r| r.name.as_str()).collect();
        for expected in ["heroi", "cenario", "chefe", "tiro", "potion"] {
            assert!(names.contains(&expected), "região '{expected}' ausente");
        }
    }

    #[test]
    fn rejects_bad_numbers() {
        let err = parse_atlas("a.png\nsize: 10,10\nr\n  xy: 1, x\n").unwrap_err();
        assert_eq!(err.line, 4);
    }
}
