use std::ops::Deref;

use crate::prelude::*;

const SEPARATOR: &str = ":";
const DEFAULT_NAMESPACE: &str = "vanilla";

/// One segment of an [`Identifier`]. This is optimised for cloning and const
/// creation over a standard [`String`] or [`Arc<str>`].
#[derive(Eq, Debug, Resource, Reflect, Clone)]
enum IdentifierPart {
    Static(&'static str),
    Shared(Arc<str>),
}
impl std::ops::Deref for IdentifierPart {
    type Target = str;

    fn deref(&self) -> &Self::Target {
        match self {
            IdentifierPart::Static(str) => str,
            IdentifierPart::Shared(str) => str,
        }
    }
}
impl PartialEq for IdentifierPart {
    fn eq(&self, other: &Self) -> bool {
        match (self, other) {
            (Self::Static(a), Self::Static(b)) => *a == *b,
            (Self::Shared(a), Self::Shared(b)) => *a == *b,
            _ => self.deref() == other.deref(),
        }
    }
}
impl std::hash::Hash for IdentifierPart {
    fn hash<H: std::hash::Hasher>(&self, state: &mut H) {
        self.deref().hash(state);
    }
}
impl Display for IdentifierPart {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.deref())
    }
}

/// An identifier that allows for referring to values with a namespace. This is
/// done to prevent collisions between ids used throughout the codebase with
/// potential mods.
///
/// This is based off Minecraft's [`Identifier`](https://mcsrc.dev/2/26.3/net/minecraft/resources/Identifier)
/// type.
#[derive(PartialEq, Eq, Debug, Resource, Reflect, Clone, Hash)]
pub struct Identifier {
    namespace: IdentifierPart,
    path: IdentifierPart,
}
impl Identifier {
    pub const fn const_new(namespace: &'static str, path: &'static str) -> Self {
        Self {
            namespace: IdentifierPart::Static(namespace),
            path: IdentifierPart::Static(path),
        }
    }

    pub const fn const_vanilla(path: &'static str) -> Self {
        Self::const_new(DEFAULT_NAMESPACE, path)
    }

    pub fn namespace(&self) -> &str {
        &self.namespace
    }
    pub fn path(&self) -> &str {
        &self.path
    }

    pub fn is_valid_starting_char(char: char) -> bool {
        matches!(char, 'a'..='z' | 'A'..='Z' | '_' | ':')
    }
    pub fn is_valid_char(char: char) -> bool {
        matches!(char, 'a'..='z' | 'A'..='Z' | '0'..='9' | '_' | '.' | '-' | ':')
    }
}
impl Display for Identifier {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}{SEPARATOR}{}", self.namespace, self.path)
    }
}
impl FromStr for Identifier {
    type Err = IdentifierError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        if s.is_empty() {
            return Err(IdentifierError::EmptyIdentifier { input: s.into() });
        }

        let mut iter = s.split(SEPARATOR);

        let mut namespace = iter.next().expect("split should always return one element");
        if namespace.is_empty() {
            namespace = DEFAULT_NAMESPACE;
        }

        let Some(path) = iter.next() else {
            return Err(IdentifierError::NoSeparator { input: s.into() });
        };
        if path.is_empty() {
            return Err(IdentifierError::EmptyPath { input: s.into() });
        }

        if iter.next().is_some() {
            return Err(IdentifierError::MultipleSeparators { input: s.into() });
        }

        Ok(Self {
            namespace: IdentifierPart::Shared(Arc::from(namespace)),
            path: IdentifierPart::Shared(Arc::from(path)),
        })
    }
}

#[derive(thiserror::Error, Reflect, Debug, PartialEq, Clone)]
pub enum IdentifierError {
    #[error(
        "No separators `{SEPARATOR}` found in identifier. To refer to the vanilla namespace, use `{DEFAULT_NAMESPACE}{SEPARATOR}{input}` or the shorthand `{SEPARATOR}{input}`"
    )]
    NoSeparator { input: String },

    #[error("Multiple separators `{SEPARATOR}` found in identifier `{input}`")]
    MultipleSeparators { input: String },

    #[error("Empty identifier. Identifiers should be in the format `mod_name:resource_path`")]
    EmptyIdentifier { input: String },

    #[error("Empty path segment (part after `:`) found in identifier `{input}`")]
    EmptyPath { input: String },
}
