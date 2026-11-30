use crate::{
    level::{
        Level, LevelMetadata,
        format::{IdMap, ParseLevelError, ParsedValue, parse_value::ParseValue, parser::Parser},
        room::Room,
    },
    prelude::*,
};

/// Parse the metadata from a level with level format version 1.
pub async fn parse_metadata<'a>(parser: &mut Parser<'a>) -> Result<LevelMetadata, ParseLevelError> {
    let info = parser
        .get::<IdMap>()
        .await
        .map_err(ParseLevelError::MetadataMap)?;

    let version = info
        .get_str(&":version".parse().unwrap())
        .map_err(ParseLevelError::Version)?;
    let version = version
        .parse()
        .map_err(|error| ParseLevelError::VersionCouldntParse {
            version: version.to_string(),
            error,
        })?;

    let id = info
        .get_id(&":id".parse().unwrap())
        .map_err(ParseLevelError::Identifier)?;

    let author = info
        .get_str(&":author".parse().unwrap())
        .map_err(ParseLevelError::Author)?;
    if author.is_empty() {
        return Err(ParseLevelError::EmptyAuthor);
    }

    let name = info
        .get_str(&":name".parse().unwrap())
        .map_err(ParseLevelError::Name)?;
    if name.is_empty() {
        return Err(ParseLevelError::EmptyName);
    }

    Ok(LevelMetadata {
        format: 1,
        version: Version(version),
        id: id.clone(),
        author: author.to_string(),
        name: name.to_string(),
        extra: info,
    })
}

pub fn write_metadata(metadata: &LevelMetadata, writer: &mut Vec<u8>) {
    let mut data = metadata.extra.clone();
    data.insert(
        ":version".parse().unwrap(),
        ParsedValue::String(metadata.version.to_string()),
    );
    data.insert(
        ":id".parse().unwrap(),
        ParsedValue::Identifier(metadata.id.clone()),
    );
    data.insert(
        ":author".parse().unwrap(),
        ParsedValue::String(metadata.author.clone()),
    );
    data.insert(
        ":name".parse().unwrap(),
        ParsedValue::String(metadata.name.clone()),
    );

    data.write(writer);
}

pub async fn parse_level<'a>(
    parser: &mut Parser<'a>,
    meta: LevelMetadata,
) -> Result<Level, ParseLevelError> {
    // read all the rooms
    let mut rooms = vec![];
    while let Some(room) = parse_room(parser).await? {
        rooms.push(room);
    }

    Ok(Level {
        metadata: meta,
        rooms: HashMap::new(),
    })
}

pub fn write_level(level: &Level, writer: &mut Vec<u8>) {}

pub async fn parse_room<'a>(_parser: &mut Parser<'a>) -> Result<Option<Room>, ParseLevelError> {
    todo!()
}
