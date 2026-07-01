use std::{
    any::{Any, TypeId},
    collections::HashMap,
};
#[derive(Debug)]
pub struct Metadata {
    map: HashMap<TypeId, Box<dyn Any>>,
}
impl Metadata {
    pub fn insert<T: 'static>(&mut self, value: T) {
        self.map
            .insert(std::any::TypeId::of::<T>(), Box::new(value));
    }
    pub fn get<T: 'static>(&self) -> Option<&T> {
        self.map
            .get(&std::any::TypeId::of::<T>())
            .and_then(|v| v.downcast_ref())
    }
}

impl Default for Metadata {
    fn default() -> Self {
        Self {
            map: HashMap::new(),
        }
    }
}
