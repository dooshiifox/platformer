use bevy::{
    asset::{AssetLoader, AsyncReadExt},
    math::U8Vec2,
};

use super::surroundings::*;
use crate::prelude::*;

#[derive(Asset, Clone, Debug, PartialEq, Reflect)]
pub struct Tileset {
    pub sprite: Handle<Image>,
    pub set: TilesetTileData,
}

#[derive(Reflect, PartialEq, Eq, Debug, Hash, Clone, Copy, Default)]
pub struct TilesetLoader;
impl AssetLoader for TilesetLoader {
    type Asset = Tileset;
    type Settings = ();
    type Error = TilesetTileDataError;

    fn load(
        &self,
        reader: &mut dyn bevy::asset::io::Reader,
        _settings: &Self::Settings,
        load_context: &mut bevy::asset::LoadContext,
    ) -> impl bevy::tasks::ConditionalSendFuture<Output = Result<Self::Asset, Self::Error>> {
        Box::pin(async move {
            let mut str = String::new();
            reader
                .read_to_string(&mut str)
                .await
                .expect("couldnt read tileset");
            let image_path = load_context.path().path().with_extension("png");
            Ok(Tileset {
                set: TilesetTileData::from_str(&str)?,
                sprite: load_context.load_builder().load(image_path),
            })
        })
    }
}

#[derive(Clone, Debug, PartialEq, Reflect)]
pub struct TilesetTileData([SmallVec<[U8Vec2; 8]>; 256]);
impl TilesetTileData {
    pub fn get_sprite_index_at(
        &self,
        surrounding: SurroundingTiles,
        tile_pos: TileCoords,
    ) -> U8Vec2 {
        let possible = &self.0[surrounding.bits() as usize];

        // low quality but fast. since this is only used for graphics i dont
        // really care about quality.
        let random_number_from_tile = (tile_pos.x as isize) * 7283 + (tile_pos.y as isize) * 6311;
        let possible_index = random_number_from_tile.cast_unsigned() % possible.len();
        possible[possible_index]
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
