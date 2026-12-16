use crate::{
    game::level::{
        Level,
        format::{IdMap, ParseLevelError, Value, parse_value::ByteReadWrite, parser::Parser},
        metadata::LevelMetadata,
        room::{Room, RoomEntity},
    },
    prelude::*,
};

const META_VERSION_ID: Identifier = Identifier::const_vanilla("version");
const META_ID_ID: Identifier = Identifier::const_vanilla("id");
const META_AUTHOR_ID: Identifier = Identifier::const_vanilla("author");
const META_NAME_ID: Identifier = Identifier::const_vanilla("name");

const ROOM_NAME_ID: Identifier = Identifier::const_vanilla("name");
const ROOM_POSITION_ID: Identifier = Identifier::const_vanilla("pos");
const ROOM_SIZE_ID: Identifier = Identifier::const_vanilla("size");
const ROOM_ENTITIES_ID: Identifier = Identifier::const_vanilla("entities");
const ROOM_TILES_ID: Identifier = Identifier::const_vanilla("tiles");
const ROOM_BLOCKS_ID: Identifier = Identifier::const_vanilla("blocks");

const ENTITY_INDEX_ID: Identifier = Identifier::const_vanilla("id");
const ENTITY_TYPE_ID: Identifier = Identifier::const_vanilla("type");
const ENTITY_POSITION_ID: Identifier = Identifier::const_vanilla("pos");

/// Parse the metadata from a level with level format version 1.
pub async fn parse_metadata<'a>(parser: &mut Parser<'a>) -> Result<LevelMetadata, ParseLevelError> {
    let info = parser
        .get::<IdMap>()
        .await
        .map_err(ParseLevelError::MetadataMap)?;

    let version = info
        .get_str(&META_VERSION_ID)
        .map_err(ParseLevelError::Version)?;
    let version = version
        .parse()
        .map_err(|error| ParseLevelError::VersionCouldntParse {
            version: version.to_string(),
            error,
        })?;

    let id = info
        .get_id(&META_ID_ID)
        .map_err(ParseLevelError::Identifier)?;

    let author = info
        .get_str(&META_AUTHOR_ID)
        .map_err(ParseLevelError::Author)?;
    if author.is_empty() {
        return Err(ParseLevelError::EmptyAuthor);
    }

    let name = info.get_str(&META_NAME_ID).map_err(ParseLevelError::Name)?;
    if name.is_empty() {
        return Err(ParseLevelError::EmptyName);
    }

    Ok(LevelMetadata {
        format: 1,
        version: Version(version),
        id: id.clone(),
        author,
        name,
        extra: info,
    })
}

pub fn write_metadata(metadata: &LevelMetadata, writer: &mut Vec<u8>) {
    let mut data = metadata.extra.clone();
    data.insert(
        META_VERSION_ID,
        Value::String(metadata.version.to_string().into()),
    );
    data.insert(META_ID_ID, Value::Identifier(metadata.id.clone()));
    data.insert(META_AUTHOR_ID, Value::String(metadata.author.clone()));
    data.insert(META_NAME_ID, Value::String(metadata.name.clone()));

    data.write(writer);
}

pub async fn parse_level<'a>(
    parser: &mut Parser<'a>,
    meta: LevelMetadata,
) -> Result<Level, ParseLevelError> {
    // read all the rooms
    let mut rooms: HashMap<u32, Room> = default();
    // A 0 indicates the end of the room list
    while let Ok(room_id) = u32::read(parser).await
        && room_id != 0
    {
        rooms.insert(room_id, parse_room(parser).await?);
    }

    Ok(Level {
        metadata: meta,
        rooms,
    })
}

pub fn write_level(level: &Level, writer: &mut Vec<u8>) {
    for (room_id, room) in &level.rooms {
        room_id.write(writer);
        write_room(room, writer);
    }
}

fn write_room(room: &Room, writer: &mut Vec<u8>) {
    let mut data = room.extra.clone();
    data.insert(ROOM_NAME_ID, Value::String(room.name.to_string().into()));
    data.insert(ROOM_TILES_ID, Value::U8IdMap(room.tiles.clone()));
    data.insert(
        ROOM_BLOCKS_ID,
        Value::RleBytes(super::parse_value::RunLengthEncoding(Arc::clone(
            &room.blocks,
        ))),
    );
    data.insert(ROOM_POSITION_ID, Value::IVec2(room.bottom_left.0));
    data.insert(ROOM_SIZE_ID, Value::UVec2(room.size.0.as_uvec2()));

    data.insert(
        ROOM_ENTITIES_ID,
        Value::VecIdMap(
            room.entities
                .iter()
                .map(|(id, entity)| {
                    let mut data = entity.attrs.clone();

                    data.insert(ENTITY_INDEX_ID, Value::U64(*id));
                    data.insert(ENTITY_TYPE_ID, Value::Identifier(entity.ty.clone()));
                    data.insert(ENTITY_POSITION_ID, Value::Vec2(entity.pos));

                    data
                })
                .collect(),
        ),
    );

    data.write(writer);
}

pub async fn parse_room<'a>(parser: &mut Parser<'a>) -> Result<Room, ParseLevelError> {
    let mut room_data = parser
        .get::<IdMap>()
        .await
        .map_err(ParseLevelError::RoomMap)?;

    // room_data.
    let name = room_data
        .get_str(&ROOM_NAME_ID)
        .map_err(ParseLevelError::RoomName)?;
    let tiles = room_data
        .take_u8id_map(&ROOM_TILES_ID)
        .map_err(ParseLevelError::RoomTiles)?;
    let blocks = room_data
        .get_bytes(&ROOM_BLOCKS_ID)
        .map_err(ParseLevelError::RoomBlocks)?;
    let pos = room_data
        .get_ivec2(&ROOM_POSITION_ID)
        .map_err(ParseLevelError::RoomPos)?;
    let size = room_data
        .get_uvec2(&ROOM_SIZE_ID)
        .map_err(ParseLevelError::RoomSize)?;

    let entities = room_data
        .take_vec_id_map(&ROOM_ENTITIES_ID)
        .map_err(ParseLevelError::RoomEntitiesType)?
        .into_iter()
        .map(|entity| {
            let id = entity
                .get_u64(&ENTITY_INDEX_ID)
                .map_err(ParseLevelError::EntityIndex)?;
            let ty = entity
                .get_id(&ENTITY_TYPE_ID)
                .map_err(ParseLevelError::EntityType)?;
            let pos = entity
                .get_vec2(&ENTITY_POSITION_ID)
                .map_err(ParseLevelError::EntityPosition)?;

            Ok((
                id,
                RoomEntity {
                    ty,
                    pos,
                    attrs: entity,
                },
            ))
        })
        .collect::<Result<HashMap<_, _>, ParseLevelError>>()?;

    let room = Room {
        name,
        tiles,
        blocks,
        bottom_left: TileCoords(pos),
        size: TileCoords(size.as_ivec2()),
        entities,
        extra: room_data,
    };

    Ok(room)
}
