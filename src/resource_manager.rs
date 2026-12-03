use slotmap::{DefaultKey, SlotMap};
use std::marker::PhantomData;

#[derive(Debug)]
pub struct Handle<T> {
    key: DefaultKey,
    _marker: PhantomData<T>,
}

impl<T> PartialEq for Handle<T> {
    fn eq(&self, other: &Self) -> bool {
        self.key == other.key
    }
}

impl<T> Eq for Handle<T> {}

impl<T> std::hash::Hash for Handle<T> {
    fn hash<H: std::hash::Hasher>(&self, state: &mut H) {
        self.key.hash(state);
    }
}

impl<T> Copy for Handle<T> {}
impl<T> Clone for Handle<T> {
    fn clone(&self) -> Self {
        *self
    }
}

pub struct ResourceManager<T> {
    entries: SlotMap<DefaultKey, T>,
}

impl<T> Default for ResourceManager<T> {
    fn default() -> Self {
        Self::new()
    }
}

impl<T> ResourceManager<T> {
    pub fn new() -> Self {
        Self {
            entries: SlotMap::new(),
        }
    }

    pub fn insert(&mut self, value: T) -> Handle<T> {
        let key = self.entries.insert(value);
        Handle {
            key,
            _marker: PhantomData,
        }
    }

    pub fn get(&self, handle: Handle<T>) -> Option<&T> {
        self.entries.get(handle.key)
    }

    pub fn get_mut(&mut self, handle: Handle<T>) -> Option<&mut T> {
        self.entries.get_mut(handle.key)
    }

    pub fn remove(&mut self, handle: Handle<T>) -> Option<T> {
        self.entries.remove(handle.key)
    }
}
