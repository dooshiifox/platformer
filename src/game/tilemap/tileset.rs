use bevy::{asset::AssetLoader, math::U8Vec2};

use super::surroundings::*;
use crate::{audio::AudioList, prelude::*};

#[derive(Asset, Clone, Debug, PartialEq, Reflect)]
pub struct Tileset {
    pub meta: TilesetMeta,
    pub sprite: Handle<Image>,
    pub sfx_jump: Handle<AudioList>,
    pub sfx_land: Handle<AudioList>,
    pub set: TilesetTileData,
}
impl Tileset {
    pub fn get_list(&self, surrounding: SurroundingTiles) -> &SmallVec<[U8Vec2; 8]> {
        self.set.get_list(surrounding)
    }

    pub fn get(&self, seed: u32, position: TileCoords, surrounding: SurroundingTiles) -> U8Vec2 {
        self.set.get(seed, position, surrounding)
    }
}

impl RegistryItem for Tileset {
    type Meta = TilesetMeta;

    fn is_path_type(path: std::path::PathBuf) -> bool {
        path.extension().is_some_and(|ext| ext == "tileset")
    }
}

#[derive(Reflect, PartialEq, Eq, Debug, Hash, Clone, Copy, Default)]
pub struct TilesetLoader;
impl AssetLoader for TilesetLoader {
    type Asset = Tileset;
    type Settings = ();
    type Error = ParseTilesetError;

    fn load(
        &self,
        reader: &mut dyn bevy::asset::io::Reader,
        _settings: &Self::Settings,
        load_context: &mut bevy::asset::LoadContext,
    ) -> impl bevy::tasks::ConditionalSendFuture<Output = Result<Self::Asset, Self::Error>> {
        Box::pin(async move {
            let mut parser = Parser::new_async(reader);
            let meta = TilesetMeta::from_parser(&mut parser).await?;
            let str = str::from_utf8(parser.remaining_bytes().await)
                .map_err(ParseTilesetError::InvalidContents)?;

            Ok(Tileset {
                set: TilesetTileData::from_str(str)?,
                sprite: load_context.load_builder().load(meta.image.to_string()),
                // TODO: fix this so its not hardcoded. probably means making registries global
                sfx_jump: load_context
                    .load(format!("audio/material/{}/jump.audiolist", meta.material)),
                sfx_land: load_context
                    .load(format!("audio/material/{}/land.audiolist", meta.material)),
                meta,
            })
        })
    }
}

const MINIMUM_SUPPORTED_FORMAT: u32 = 1;
const LATEST_SUPPORTED_FORMAT: u32 = 2;

#[derive(PartialEq, Clone, Debug, Reflect)]
pub struct TilesetMeta {
    pub format: u32,
    pub id: Identifier,
    pub name: Arc<str>,
    pub author: Arc<str>,
    pub image: Arc<str>,
    pub material: Arc<str>,
    pub map: IdMap,
}
impl TilesetMeta {
    const HEADER: &[u8] = b"TILESET ";
    const ID_ID: Identifier = Identifier::const_vanilla("id");
    const NAME_ID: Identifier = Identifier::const_vanilla("name");
    const AUTHOR_ID: Identifier = Identifier::const_vanilla("author");
    const IMAGE_ID: Identifier = Identifier::const_vanilla("image");
    const MATERIAL_ID: Identifier = Identifier::const_vanilla("material");

    pub async fn parse_header(parser: &mut Parser<'_>) -> Result<u32, ParseTilesetError> {
        parser
            .expect_bytes(Self::HEADER)
            .await
            .map_err(ParseTilesetError::Header)?;
        let format = parser
            .parse_until_from_string::<u32>(|b| b == b'\n')
            .await
            .map_err(ParseTilesetError::Format)?;

        if format < MINIMUM_SUPPORTED_FORMAT {
            return Err(ParseTilesetError::UnsupportedFormat {
                got_format: format,
                last_supported_version: match format {
                    // TODO: we need to make this more robust. we will forget.
                    0 => "[NEVER]".into(),
                    _ => "[UNKNOWN]".into(),
                },
            });
        }
        if format > LATEST_SUPPORTED_FORMAT {
            return Err(ParseTilesetError::FutureFormat { got_format: format });
        }

        Ok(format)
    }

    pub async fn from_parser(parser: &mut Parser<'_>) -> Result<Self, ParseTilesetError> {
        let format = Self::parse_header(parser).await?;

        if format == 1 {
            Self::parse_format_1(parser, format).await
        } else if format == 2 {
            Self::parse_format_2(parser, format).await
        } else {
            unreachable!()
        }
    }

    pub async fn parse_format_1(
        parser: &mut Parser<'_>,
        format: u32,
    ) -> Result<Self, ParseTilesetError> {
        let id = parser
            .read_line()
            .await
            .map_err(ParseTilesetError::Identifier1)?;
        let name = parser.read_line().await.map_err(ParseTilesetError::Name1)?;
        let author = parser
            .read_line()
            .await
            .map_err(ParseTilesetError::Author1)?;
        let image = parser
            .read_line()
            .await
            .map_err(ParseTilesetError::Image1)?;
        let material = parser
            .read_line()
            .await
            .map_err(ParseTilesetError::Material1)?;

        Ok(Self {
            id,
            name: name.into(),
            author: author.into(),
            image: image.into(),
            material: material.into(),
            format,
            map: default(),
        })
    }

    pub async fn parse_format_2(
        parser: &mut Parser<'_>,
        format: u32,
    ) -> Result<Self, ParseTilesetError> {
        let mut map: IdMap = parser
            .get()
            .await
            .map_err(ParseTilesetError::MetadataMap2)?;
        let id = map
            .take_id(&Self::ID_ID)
            .map_err(ParseTilesetError::Identifier2)?;
        let name = map
            .take_str(&Self::NAME_ID)
            .map_err(ParseTilesetError::Name2)?;
        let author = map
            .take_str(&Self::AUTHOR_ID)
            .map_err(ParseTilesetError::Author2)?;
        let image = map
            .take_str(&Self::IMAGE_ID)
            .map_err(ParseTilesetError::Image2)?;
        let material = map
            .take_str(&Self::MATERIAL_ID)
            .map_err(ParseTilesetError::Material2)?;
        Ok(Self {
            id,
            name,
            author,
            image,
            material,
            format,
            map,
        })
    }
}
impl RegistryMeta for TilesetMeta {
    type Error = ParseTilesetError;

    async fn parse(reader: &mut dyn bevy::asset::io::Reader) -> Result<Self, Self::Error> {
        let mut parser = Parser::new_async(reader);
        Self::from_parser(&mut parser).await
    }

    fn get_id(&self) -> Identifier {
        self.id.clone()
    }
}
#[derive(Debug, thiserror::Error)]
pub enum ParseTilesetError {
    #[error("Couldn't parse tileset header: {0}")]
    Header(ExpectBytesError),

    #[error("Couldn't parse tileset format: {0}")]
    Format(ParseFromStringError<u32>),

    #[error(
        "This format is not supported. The tileset format is v{got_format} but this was last supported in game version {last_supported_version}. The minimum supported level format is v{MINIMUM_SUPPORTED_FORMAT} (running {GAME_VERSION})"
    )]
    UnsupportedFormat {
        got_format: u32,
        last_supported_version: String,
    },
    #[error(
        "This format is not supported. The tileset supported file format is v{LATEST_SUPPORTED_FORMAT} but got v{got_format}. Try update the game."
    )]
    FutureFormat { got_format: u32 },

    ///
    /// METADATA
    ///
    ///
    #[error("Empty name field")]
    EmptyName,
    #[error("Empty author field")]
    EmptyAuthor,
    #[error("Empty image field")]
    ImageName,

    #[error(
        "Couldn't parse the identifier of the tileset (this is expected to be on the second line): {0}"
    )]
    Identifier1(ParseFromStringError<Identifier>),
    #[error(
        "Couldn't parse the name of the tileset (this is expected to be on the third line): {0}"
    )]
    Name1(ParseFromStringError<String>),
    #[error(
        "Couldn't parse the author of the tileset (this is expected to be on the fourth line): {0}"
    )]
    Author1(ParseFromStringError<String>),
    #[error(
        "Couldn't parse the image path of the tileset (this is expected to be on the fifth line): {0}"
    )]
    Image1(ParseFromStringError<String>),
    #[error(
        "Couldn't parse the material path of the tileset (this is expected to be on the sixth line): {0}"
    )]
    Material1(ParseFromStringError<String>),

    #[error("Couldn't parse tileset metadata map: {0}")]
    MetadataMap2(ReadValueError),
    #[error(transparent)]
    Identifier2(GetError),
    #[error(transparent)]
    Name2(GetError),
    #[error(transparent)]
    Author2(GetError),
    #[error(transparent)]
    Image2(GetError),
    #[error(transparent)]
    Material2(GetError),

    ///
    /// CONTENTS
    ///
    #[error("Invalid file contents: {0}")]
    InvalidContents(#[from] std::str::Utf8Error),

    #[error(transparent)]
    TilesetTileDataError(#[from] TilesetTileDataError),
}

#[derive(Clone, Debug, PartialEq, Reflect)]
pub struct TilesetTileData(pub(super) [SmallVec<[U8Vec2; 8]>; 256]);
impl TilesetTileData {
    pub fn get_list(&self, surrounding: SurroundingTiles) -> &SmallVec<[U8Vec2; 8]> {
        &self.0[surrounding.bits() as usize]
    }

    pub fn get(&self, seed: u32, position: TileCoords, surrounding: SurroundingTiles) -> U8Vec2 {
        let possible_tiles = self.get_list(surrounding);
        let rand = Self::random_number_at_coord(seed, position) % possible_tiles.len() as u32;
        possible_tiles[rand as usize]
    }

    fn random_number_at_coord(seed: u32, position: TileCoords) -> u32 {
        // keep in sync with the shader file
        let a = seed.wrapping_mul(7121);
        let b = position.x.cast_unsigned().wrapping_mul(7283);
        let c = position.y.cast_unsigned().wrapping_mul(6311);
        a.wrapping_add(b).wrapping_add(c)
    }
}

impl FromStr for TilesetTileData {
    type Err = TilesetTileDataError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let segments = s.split("\n\n");
        let mut data = [const { SmallVec::new_const() }; 256];
        for segment in segments {
            let mut lines = segment.lines();
            let surround_tiles =
                ManyTiles::from_str(&(&mut lines).take(3).join("\n")).map_err(|e| {
                    TilesetTileDataError::SurroundingTilesError {
                        error: e,
                        str: segment.into(),
                    }
                })?;
            let positions = lines
                .map(|line| -> Result<U8Vec2, TilesetTileDataError> {
                    let (x, y) = line.split_once(',').ok_or_else(|| {
                        TilesetTileDataError::InvalidCoordinateFormat { coord: line.into() }
                    })?;
                    let x: u8 =
                        x.parse()
                            .map_err(|e| TilesetTileDataError::InvalidCoordinateNumber {
                                error: e,
                                number: x.into(),
                            })?;
                    let y: u8 =
                        y.parse()
                            .map_err(|e| TilesetTileDataError::InvalidCoordinateNumber {
                                error: e,
                                number: y.into(),
                            })?;
                    Ok(U8Vec2::new(x, y))
                })
                .collect::<Result<SmallVec<[U8Vec2; 8]>, _>>()?;

            for surround_tile in surround_tiles.0 {
                let index = surround_tile.bits() as usize;
                if !data[index].is_empty() {
                    return Err(TilesetTileDataError::AlreadyDefined {
                        tile: surround_tile,
                        defined: data[index].clone(),
                        overwrite: positions,
                    });
                }
                data[index] = positions.clone();
            }
        }

        for (i, tile) in data.iter().enumerate() {
            if tile.is_empty() {
                return Err(TilesetTileDataError::NeverDefined {
                    tile: SurroundingTiles::from_bits_retain(i as u8),
                });
            }
        }

        Ok(TilesetTileData(data))
    }
}
#[derive(thiserror::Error, Debug, Clone)]
pub enum TilesetTileDataError {
    #[error("Error parsing surrounding tiles data: {error}\nIn `{str}`")]
    SurroundingTilesError {
        error: SurroundingTilesError,
        str: String,
    },
    #[error("Invalid coordinate - expected the format `x,y`, got `{coord}`")]
    InvalidCoordinateFormat { coord: String },
    #[error("Invalid coordinate - Could not parse `{number}` as a number: `{error}`")]
    InvalidCoordinateNumber {
        error: std::num::ParseIntError,
        number: String,
    },
    #[error(
        "The tile `{tile}` was already defined with `{defined:?}`, but you tried to overwrite it with `{overwrite:?}`"
    )]
    AlreadyDefined {
        tile: SurroundingTiles,
        defined: SmallVec<[U8Vec2; 8]>,
        overwrite: SmallVec<[U8Vec2; 8]>,
    },
    #[error("The tile `{tile}` was never defined anywhere")]
    NeverDefined { tile: SurroundingTiles },
}
