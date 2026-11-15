use std::{cmp::Reverse, collections::HashMap};

use crate::state::Entity;

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct SortedEntities {
    entities: HashMap<EntityKey, Entity>,
    sorted_keys: Vec<EntityKey>,
    next_idx: usize,
}

impl SortedEntities {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn from_vec(vec: Vec<Entity>) -> Self {
        Self::from(vec)
    }

    pub fn is_empty(&self) -> bool {
        self.entities.is_empty()
    }

    pub fn len(&self) -> usize {
        self.entities.len()
    }

    pub fn insert(&mut self, entity: Entity) -> EntityKey {
        let key = EntityKey(self.next_idx);
        self.next_idx += 1;

        self.entities.insert(key, entity);

        self.rebuild_sorted_idx();

        key
    }

    pub fn remove(&mut self, key: EntityKey) -> Option<Entity> {
        let old_value = self.entities.remove(&key);

        if old_value.is_some() {
            self.rebuild_sorted_idx();
        }

        old_value
    }

    pub fn get(&self, key: EntityKey) -> Option<&Entity> {
        self.entities.get(&key)
    }

    pub fn get_mut(&mut self, key: EntityKey) -> Option<&mut Entity> {
        self.entities.get_mut(&key)
    }

    pub fn get_key(&self, idx: usize) -> Option<EntityKey> {
        self.sorted_keys.get(idx).cloned()
    }

    pub fn iter(&self) -> impl Iterator<Item = (EntityKey, &Entity)> {
        SortedEntitiesKeyValIter { raw: self, idx: 0 }
    }

    pub fn iter_keys(&self) -> impl Iterator<Item = &EntityKey> {
        self.sorted_keys.iter()
    }

    pub fn iter_values(&self) -> impl Iterator {
        SortedEntitiesValueIter { raw: self, idx: 0 }
    }

    fn rebuild_sorted_idx(&mut self) {
        let mut pairs = self
            .entities
            .iter()
            .map(|(idx, val)| (*idx, val.score()))
            .collect::<Vec<_>>();
        pairs.sort_by_key(|(_, score)| Reverse(*score));
        self.sorted_keys = pairs.into_iter().map(|(key, _)| key).collect::<Vec<_>>();
    }
}

impl From<Vec<Entity>> for SortedEntities {
    fn from(mut value: Vec<Entity>) -> Self {
        value.sort_by_key(|val| Reverse(val.score()));

        let next_idx = value.len();
        let sorted_keys = (0..next_idx).map(EntityKey).collect::<Vec<_>>();
        let entities = sorted_keys
            .clone()
            .into_iter()
            .zip(value)
            .collect::<HashMap<_, _>>();

        Self {
            entities,
            sorted_keys,
            next_idx,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct EntityKey(usize);

pub struct SortedEntitiesValueIter<'a> {
    raw: &'a SortedEntities,
    idx: usize,
}

impl<'a> SortedEntitiesValueIter<'a> {
    fn new(raw: &'a SortedEntities) -> Self {
        Self { raw, idx: 0 }
    }
}

impl<'a> Iterator for SortedEntitiesValueIter<'a> {
    type Item = &'a Entity;

    fn next(&mut self) -> Option<Self::Item> {
        let key = *self.raw.sorted_keys.get(self.idx)?;
        let val = self.raw.get(key)?;

        self.idx = self.idx.saturating_add(1);

        Some(val)
    }
}

pub struct SortedEntitiesKeyValIter<'a> {
    raw: &'a SortedEntities,
    idx: usize,
}

impl<'a> Iterator for SortedEntitiesKeyValIter<'a> {
    type Item = (EntityKey, &'a Entity);

    fn next(&mut self) -> Option<Self::Item> {
        let key = self.raw.sorted_keys.get(self.idx).unwrap();
        let val = self.raw.entities.get(key).unwrap();

        self.idx += 1;

        (*key, val).into()
    }
}
