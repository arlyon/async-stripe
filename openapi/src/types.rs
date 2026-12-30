use std::borrow::Borrow;
use std::fmt::{Debug, Display, Formatter};
use std::ops::Deref;

use heck::ToUpperCamelCase;

#[derive(Debug, Clone, Eq, PartialEq, Hash, Ord, PartialOrd)]
pub struct RustIdent(String);

impl RustIdent {
    /// Only to be used safely when `val` is known to be a valid
    /// and we don't want to convert to camelcase since it strips
    /// underscores (e.g. `ApiVersion`).
    pub fn unchanged<T: ToString>(val: T) -> Self {
        Self(val.to_string())
    }

    pub fn create<T: AsRef<str>>(val: T) -> Self {
        let val = val.as_ref();
        if val.contains('.') {
            Self(val.replace('.', "_").to_upper_camel_case())
        } else {
            Self(val.to_upper_camel_case())
        }
    }

    pub fn joined<T: Display, U: Display>(piece1: T, piece2: U) -> Self {
        Self::create(format!("{piece1}_{piece2}"))
    }
}

impl Deref for RustIdent {
    type Target = str;

    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

impl AsRef<str> for RustIdent {
    fn as_ref(&self) -> &str {
        &self.0
    }
}

impl Display for RustIdent {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.0.as_str())
    }
}
#[derive(Clone, Eq, PartialEq, Hash, Ord, PartialOrd)]
pub struct ComponentName(String);

impl ComponentName {
    pub const fn new(path: String) -> Self {
        Self(path)
    }
}

// Petgraph uses `Debug` for DOT node labels. Print only the OpenAPI component name so generated
// graphs contain `charge` rather than the newtype's structural debug representation.
impl Debug for ComponentName {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.0)
    }
}

impl Display for ComponentName {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.0)
    }
}

impl AsRef<str> for ComponentName {
    fn as_ref(&self) -> &str {
        &self.0
    }
}

impl Deref for ComponentName {
    type Target = str;

    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

impl Borrow<str> for ComponentName {
    fn borrow(&self) -> &str {
        &self.0
    }
}

/// Defines a dense, run-local identity for an entry in a catalog `Vec`.
///
/// Only the owner of the `Vec` should allocate IDs; everything else can read
/// the index back to look the entry up.
macro_rules! index_id {
    ($(#[$meta:meta])* $name:ident) => {
        $(#[$meta])*
        #[derive(Debug, Copy, Clone, Eq, PartialEq, Hash, Ord, PartialOrd)]
        pub struct $name(u32);

        impl $name {
            pub(crate) fn from_index(index: usize) -> Self {
                Self(index.try_into().expect(concat!("too many ", stringify!($name), " values")))
            }

            pub const fn index(self) -> usize {
                self.0 as usize
            }
        }
    };
}
pub(crate) use index_id;
