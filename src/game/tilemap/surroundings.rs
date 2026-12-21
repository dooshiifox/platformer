use crate::prelude::*;

bitflags! {
    #[derive(Clone, Copy, Debug)]
    pub struct SurroundingTiles: u8 {
        const TOP_LEFT = 0b100_00_000;
        const TOP_MIDDLE = 0b010_00_000;
        const TOP_RIGHT = 0b001_00_000;
        const MIDDLE_LEFT = 0b000_10_000;
        const MIDDLE_RIGHT = 0b000_01_000;
        const BOTTOM_LEFT = 0b000_00_100;
        const BOTTOM_MIDDLE = 0b000_00_010;
        const BOTTOM_RIGHT = 0b000_00_001;
    }
}
impl Display for SurroundingTiles {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let display = |coord| if self.contains(coord) { "x" } else { "." };
        write!(f, "{}", display(SurroundingTiles::TOP_LEFT))?;
        write!(f, "{}", display(SurroundingTiles::TOP_MIDDLE))?;
        write!(f, "{}", display(SurroundingTiles::TOP_RIGHT))?;
        writeln!(f)?;
        write!(f, "{}", display(SurroundingTiles::MIDDLE_LEFT))?;
        write!(f, "x")?;
        write!(f, "{}", display(SurroundingTiles::MIDDLE_RIGHT))?;
        writeln!(f)?;
        write!(f, "{}", display(SurroundingTiles::BOTTOM_LEFT))?;
        write!(f, "{}", display(SurroundingTiles::BOTTOM_MIDDLE))?;
        write!(f, "{}", display(SurroundingTiles::BOTTOM_RIGHT))
    }
}

pub struct ManyTiles(pub(super) Vec<SurroundingTiles>);
impl FromStr for ManyTiles {
    type Err = SurroundingTilesError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        #[derive(Clone, Copy, PartialEq, Eq, Debug)]
        enum TileType {
            Empty,
            Full,
            Either,
        }
        impl TileType {
            fn from_char(c: char) -> Result<Self, char> {
                Ok(match c {
                    '.' => TileType::Empty,
                    'x' => TileType::Full,
                    '?' => TileType::Either,
                    c => return Err(c),
                })
            }
        }

        let mut lines = s.lines();
        let mut tile_types = [TileType::Empty; 9];
        for line_index in 0..3 {
            let mut line_chars = lines
                .next()
                .ok_or(SurroundingTilesError::WrongLineCount(line_index))?
                .chars();
            for char_index in 0..3 {
                let char = line_chars
                    .next()
                    .ok_or(SurroundingTilesError::WrongLineLength(
                        line_index + 1,
                        char_index,
                    ))?;
                let tile_type = TileType::from_char(char).map_err(|c| {
                    SurroundingTilesError::InvalidChar(line_index + 1, char_index + 1, c)
                })?;
                tile_types[line_index * 3 + char_index] = tile_type;
            }

            if line_chars.next().is_some() {
                return Err(SurroundingTilesError::WrongLineLength(
                    line_index + 1,
                    line_chars.count() + 4,
                ));
            }
        }
        if lines.next().is_some() {
            return Err(SurroundingTilesError::WrongLineCount(lines.count() + 4));
        }

        let mut tiles = vec![SurroundingTiles::empty()];
        for (i, tile_type) in tile_types.iter().enumerate() {
            let flag = match i {
                0 => SurroundingTiles::TOP_LEFT,
                1 => SurroundingTiles::TOP_MIDDLE,
                2 => SurroundingTiles::TOP_RIGHT,
                3 => SurroundingTiles::MIDDLE_LEFT,
                4 => {
                    // center piece
                    if *tile_type != TileType::Full {
                        return Err(SurroundingTilesError::CenterNotFilled);
                    }
                    continue;
                }
                5 => SurroundingTiles::MIDDLE_RIGHT,
                6 => SurroundingTiles::BOTTOM_LEFT,
                7 => SurroundingTiles::BOTTOM_MIDDLE,
                8 => SurroundingTiles::BOTTOM_RIGHT,
                _ => unreachable!(),
            };

            match *tile_type {
                TileType::Empty => {
                    tiles.iter_mut().for_each(|x| x.remove(flag));
                }
                TileType::Full => {
                    tiles.iter_mut().for_each(|x| x.insert(flag));
                }
                TileType::Either => {
                    // remove flag from existing tiles
                    tiles.iter_mut().for_each(|x| x.remove(flag));
                    // set flag on another set of tiles
                    let tiles_set = tiles
                        .iter()
                        .cloned()
                        .map(|mut x| {
                            x.insert(flag);
                            x
                        })
                        .collect::<Vec<_>>();
                    // and merge them
                    tiles.extend(tiles_set);
                }
            }
        }
        Ok(ManyTiles(tiles))
    }
}
#[derive(thiserror::Error, Debug, Clone)]
pub enum SurroundingTilesError {
    #[error("Expected exactly 3 lines, got {0}")]
    WrongLineCount(usize),
    #[error("Expected exactly 3 characters on line {0} but got {1}")]
    WrongLineLength(usize, usize),
    #[error("Invalid character on line {0} character {1}: `{2}`")]
    InvalidChar(usize, usize, char),
    #[error("Expected the center character to be filled (`x`)")]
    CenterNotFilled,
}
