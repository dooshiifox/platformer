use crate::prelude::*;

const SEPARATOR: &str = ":";
const DEFAULT_NAMESPACE: &str = "vanilla";

#[derive(PartialEq, Eq, Debug, Resource, Reflect, Clone, Hash)]
pub struct Identifier {
    namespace: String,
    path: String,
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
            namespace: namespace.into(),
            path: path.into(),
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
