//! What the search reads from the game's files: each on its first use, kept
//! while the box is in use, and all let go together after.
use crate::items::Things;
use serde::de::DeserializeOwned;
use std::any::{Any, TypeId};
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, OnceLock};
use woke_core::data::{GameData, Records};

pub struct World {
    pub poe2: bool,
    pub data: Arc<GameData>,
    pub root: PathBuf,
    things: OnceLock<Things>,
    kept: Mutex<HashMap<TypeId, Arc<dyn Any + Send + Sync>>>,
}
impl World {
    pub fn new(data: Arc<GameData>, root: &Path) -> World { World { poe2: data.is_poe2(), data, root: root.into(), things: OnceLock::new(), kept: Mutex::default() } }
    pub fn things(&self) -> &Things { self.things.get_or_init(|| Things::read(&self.data)) }
    /// A list of its own type, made on its first use.
    pub fn kept<T: Send + Sync + 'static>(&self, make: impl FnOnce(&World) -> T) -> Arc<T> {
        let all = || self.kept.lock().unwrap_or_else(|e| e.into_inner());
        if let Some(had) = all().get(&TypeId::of::<T>()) { return had.clone().downcast().expect("kept by its type") }
        // Made without the lock: one list may be made from another.
        let made = Arc::new(make(self));
        all().insert(TypeId::of::<T>(), made.clone());
        made
    }
    /// A file of the data folder; what can't be read counts as empty.
    pub fn json<T: DeserializeOwned + Default>(&self, name: &str) -> T {
        std::fs::read(self.root.join("data").join(name)).ok().and_then(|b| serde_json::from_slice(&b).ok()).unwrap_or_default()
    }
    pub fn text(&self, name: &str) -> String { std::fs::read_to_string(self.root.join("data").join(name)).unwrap_or_default() }
    pub fn records(&self, name: &str, inside: Option<&str>) -> Option<Records> { Records::open(&self.root.join("data").join(name), inside).ok() }
}

/// An object of a file as a list, in the file's order.
#[derive(Clone, Debug)]
pub struct Ordered<T>(pub Vec<(String, T)>);
impl<T> Default for Ordered<T> { fn default() -> Self { Ordered(vec![]) } }
impl<T> Ordered<T> {
    pub fn get(&self, key: &str) -> Option<&T> { self.0.iter().find(|e| e.0 == key).map(|e| &e.1) }
    pub fn iter(&self) -> impl Iterator<Item = &(String, T)> { self.0.iter() }
}
impl<'de, T: serde::Deserialize<'de>> serde::Deserialize<'de> for Ordered<T> {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        struct V<T>(std::marker::PhantomData<T>);
        impl<'de, T: serde::Deserialize<'de>> serde::de::Visitor<'de> for V<T> {
            type Value = Ordered<T>;
            fn expecting(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result { f.write_str("an object") }
            fn visit_map<A: serde::de::MapAccess<'de>>(self, mut m: A) -> Result<Ordered<T>, A::Error> {
                let mut out = vec![];
                while let Some(e) = m.next_entry()? { out.push(e) }
                Ok(Ordered(out))
            }
        }
        d.deserialize_map(V(std::marker::PhantomData))
    }
}
