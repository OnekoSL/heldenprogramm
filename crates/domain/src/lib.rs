mod hero;
mod primitives;
mod references;

use serde::{Deserialize, Deserializer};

pub use hero::*;
pub use primitives::*;
pub use references::*;

#[doc(hidden)]
pub fn deserialize_required_option<'de, D, T>(deserializer: D) -> Result<Option<T>, D::Error>
where
    D: Deserializer<'de>,
    T: Deserialize<'de>,
{
    Option::<T>::deserialize(deserializer)
}
