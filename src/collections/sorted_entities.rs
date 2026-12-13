use std::{cmp::Reverse, collections::HashMap};

use crate::state::Entity;

#[derive(Debug, PartialEq, Eq)]
pub struct SortedEntities<StrContainer = String>
where
    StrContainer: AsRef<str>,
{
    entities: HashMap<EntityKey, Entity<StrContainer>>,
    sorted_keys: Vec<EntityKey>,
    next_idx: usize,
}

impl<StrContainer> SortedEntities<StrContainer>
where
    StrContainer: AsRef<str>,
{
    pub fn new() -> Self {
        Self::default()
    }

    pub fn clear(&mut self) {
        self.entities.clear();
        self.sorted_keys.clear();
        self.next_idx = 0;
    }

    pub fn insert(&mut self, entity: Entity<StrContainer>) -> EntityKey {
        let key = EntityKey(self.next_idx);
        self.next_idx += 1;

        self.entities.insert(key, entity);
        self.sorted_keys.push(key);

        key
    }

    pub fn remove(&mut self, key: EntityKey) -> Option<Entity<StrContainer>> {
        let old_value = self.entities.remove(&key);

        self.sorted_keys.retain(|e| *e != key);

        old_value
    }

    pub fn get(&self, key: EntityKey) -> Option<&Entity<StrContainer>> {
        self.entities.get(&key)
    }

    pub fn get_mut(&mut self, key: EntityKey) -> Option<&mut Entity<StrContainer>> {
        self.entities.get_mut(&key)
    }

    pub fn get_key(&self, idx: usize) -> Option<EntityKey> {
        self.sorted_keys.get(idx).cloned()
    }

    pub fn get_by_idx(&self, idx: usize) -> Option<&Entity<StrContainer>> {
        self.get_key(idx).and_then(|key| self.get(key))
    }

    pub fn get_mut_by_idx(&mut self, idx: usize) -> Option<&mut Entity<StrContainer>> {
        self.get_key(idx).and_then(|key| self.get_mut(key))
    }

    pub fn sort(&mut self) {
        let mut pairs = self
            .entities
            .iter()
            .map(|(idx, val)| (*idx, val.score()))
            .collect::<Vec<_>>();
        pairs.sort_by_key(|(_, score)| Reverse(*score));
        self.sorted_keys = pairs.into_iter().map(|(key, _)| key).collect::<Vec<_>>();
    }

    pub fn len(&self) -> usize {
        self.sorted_keys.len()
    }

    pub fn is_empty(&self) -> bool {
        self.sorted_keys.is_empty()
    }

    pub fn iter(&self) -> impl Iterator<Item = (EntityKey, &Entity<StrContainer>)> {
        SortedEntitiesKeyValIter {
            src: self,
            key_iter: self.iter_keys(),
        }
    }

    pub fn iter_keys(&self) -> impl Iterator<Item = &EntityKey> {
        self.sorted_keys.iter()
    }

    pub fn iter_values(&self) -> impl Iterator<Item = &Entity<StrContainer>> {
        SortedEntitiesValueIter {
            src: self,
            key_iterator: self.iter_keys(),
        }
    }
}

impl<StrContainer> Clone for SortedEntities<StrContainer>
where
    StrContainer: AsRef<str> + Clone,
{
    fn clone(&self) -> Self {
        Self {
            entities: self.entities.clone(),
            next_idx: self.next_idx,
            sorted_keys: self.sorted_keys.clone(),
        }
    }
}

impl<StrContainer> Default for SortedEntities<StrContainer>
where
    StrContainer: AsRef<str>,
{
    fn default() -> Self {
        Self {
            entities: Default::default(),
            sorted_keys: Default::default(),
            next_idx: 0,
        }
    }
}

impl<StrContainer> FromIterator<Entity<StrContainer>> for SortedEntities<StrContainer>
where
    StrContainer: AsRef<str>,
{
    fn from_iter<T: IntoIterator<Item = Entity<StrContainer>>>(iter: T) -> Self {
        let entities = iter
            .into_iter()
            .enumerate()
            .map(|(key, val)| (EntityKey(key), val))
            .collect::<HashMap<_, _>>();
        let next_idx = entities.len();
        let sorted_keys = (0..next_idx).map(EntityKey).collect::<Vec<_>>();

        Self {
            entities,
            next_idx,
            sorted_keys,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct EntityKey(usize);

pub struct SortedEntitiesValueIter<'a, StrContainer, KeyIterator>
where
    StrContainer: AsRef<str>,
    KeyIterator: Iterator<Item = &'a EntityKey>,
{
    src: &'a SortedEntities<StrContainer>,
    key_iterator: KeyIterator,
}

impl<'a, StrContainer, KeyIterator> Iterator
    for SortedEntitiesValueIter<'a, StrContainer, KeyIterator>
where
    StrContainer: AsRef<str>,
    KeyIterator: Iterator<Item = &'a EntityKey>,
{
    type Item = &'a Entity<StrContainer>;

    fn next(&mut self) -> Option<Self::Item> {
        let key = self.key_iterator.next()?;
        let val = self.src.entities.get(key).unwrap();

        Some(val)
    }
}

pub struct SortedEntitiesKeyValIter<'a, StrContainer, KeyIterator>
where
    StrContainer: AsRef<str>,
    KeyIterator: Iterator<Item = &'a EntityKey>,
{
    src: &'a SortedEntities<StrContainer>,
    key_iter: KeyIterator,
}

impl<'a, StrContainer, KeyIterator> Iterator
    for SortedEntitiesKeyValIter<'a, StrContainer, KeyIterator>
where
    StrContainer: AsRef<str>,
    KeyIterator: Iterator<Item = &'a EntityKey>,
{
    type Item = (EntityKey, &'a Entity<StrContainer>);

    fn next(&mut self) -> Option<Self::Item> {
        let key = self.key_iter.next()?;
        let val = self.src.entities.get(key).unwrap();

        Some((*key, val))
    }
}

#[cfg(test)]
mod test {
    use crate::state::EntityBuilder;

    use super::*;

    #[test]
    fn from_iterator() {
        //! Test if from iterator build a correct `SortedEntities` object.
        //! Order from source should be kept.

        let entities = vec![
            EntityBuilder::default()
                .label("Entity 1".try_into().unwrap())
                .score(5)
                .build(),
            EntityBuilder::default()
                .label("Entity 2".try_into().unwrap())
                .score(20)
                .build(),
            EntityBuilder::default()
                .label("Entity 3".try_into().unwrap())
                .score(6)
                .build(),
        ];

        let entities = SortedEntities::from_iter(entities);
        // Check internals
        assert_eq!(entities.next_idx, 3);
        assert_eq!(entities.entities.len(), 3);
        assert_eq!(entities.sorted_keys.len(), 3);

        // Check ordering
        let mut iter = entities.iter();
        let mut entity = iter.next().unwrap();
        assert_eq!(entity.0.0, 0);
        assert_eq!(entity.1.label(), "Entity 1");
        assert_eq!(entity.1.score(), 5);

        entity = iter.next().unwrap();
        assert_eq!(entity.0.0, 1);
        assert_eq!(entity.1.label(), "Entity 2");
        assert_eq!(entity.1.score(), 20);

        entity = iter.next().unwrap();
        assert_eq!(entity.0.0, 2);
        assert_eq!(entity.1.label(), "Entity 3");
        assert_eq!(entity.1.score(), 6);
    }

    #[test]
    fn sort() {
        //! After calling sort function entities should be sorted by score.

        let entities = vec![
            EntityBuilder::default()
                .label("Entity 1".try_into().unwrap())
                .score(5)
                .build(),
            EntityBuilder::default()
                .label("Entity 2".try_into().unwrap())
                .score(20)
                .build(),
            EntityBuilder::default()
                .label("Entity 3".try_into().unwrap())
                .score(6)
                .build(),
        ];

        let mut entities = SortedEntities::from_iter(entities);
        entities.sort();

        // Check ordering (descending by score: 20, 6, 5)
        let mut iter = entities.iter();
        let mut entity = iter.next().unwrap();
        assert_eq!(entity.0.0, 1);
        assert_eq!(entity.1.label(), "Entity 2");
        assert_eq!(entity.1.score(), 20);

        entity = iter.next().unwrap();
        assert_eq!(entity.0.0, 2);
        assert_eq!(entity.1.label(), "Entity 3");
        assert_eq!(entity.1.score(), 6);

        entity = iter.next().unwrap();
        assert_eq!(entity.0.0, 0);
        assert_eq!(entity.1.label(), "Entity 1");
        assert_eq!(entity.1.score(), 5);
    }

    #[test]
    fn insert() {
        //! Inserting a new value should append at the end.

        let entities = vec![
            EntityBuilder::default()
                .label("Entity 1".try_into().unwrap())
                .score(5)
                .build(),
            EntityBuilder::default()
                .label("Entity 2".try_into().unwrap())
                .score(20)
                .build(),
            EntityBuilder::default()
                .label("Entity 3".try_into().unwrap())
                .score(6)
                .build(),
        ];

        let mut entities = SortedEntities::from_iter(entities);
        entities.sort();

        // Insert a new entity with score 10
        entities.insert(
            EntityBuilder::default()
                .label("Entity 4".try_into().unwrap())
                .score(10)
                .build(),
        );

        assert_eq!(entities.len(), 4);

        {
            let entity = entities.iter().last().unwrap();
            assert_eq!(entity.0, EntityKey(3));
            assert_eq!(entity.1.label(), "Entity 4");
            assert_eq!(entity.1.score(), 10);
        }

        // After insert, the new item is appended (unsorted)
        // Sort it and check the new order (20, 10, 6, 5)
        entities.sort();

        let mut iter = entities.iter();
        let mut entity = iter.next().unwrap();
        assert_eq!(entity.1.label(), "Entity 2");
        assert_eq!(entity.1.score(), 20);

        entity = iter.next().unwrap();
        assert_eq!(entity.1.label(), "Entity 4");
        assert_eq!(entity.1.score(), 10);

        entity = iter.next().unwrap();
        assert_eq!(entity.1.label(), "Entity 3");
        assert_eq!(entity.1.score(), 6);

        entity = iter.next().unwrap();
        assert_eq!(entity.1.label(), "Entity 1");
        assert_eq!(entity.1.score(), 5);
    }

    #[test]
    fn delete() {
        //! Delete a value should keep ordering.

        let entities = vec![
            EntityBuilder::default()
                .label("Entity 1".try_into().unwrap())
                .score(5)
                .build(),
            EntityBuilder::default()
                .label("Entity 2".try_into().unwrap())
                .score(20)
                .build(),
            EntityBuilder::default()
                .label("Entity 3".try_into().unwrap())
                .score(6)
                .build(),
        ];

        let mut entities = SortedEntities::from_iter(entities);

        // Delete the middle element.
        let deleted = entities.remove(EntityKey(1)).unwrap();
        assert_eq!(deleted.label(), "Entity 2");
        assert_eq!(deleted.score(), 20);

        // Check internals
        assert_eq!(entities.entities.len(), 2);
        assert_eq!(entities.sorted_keys.len(), 2);
        assert_eq!(entities.len(), 2);
        assert_eq!(entities.next_idx, 3);

        // Order should be preserved: 6, 5
        let mut iter = entities.iter();
        let mut entity = iter.next().unwrap();
        assert_eq!(entity.1.label(), "Entity 1");
        assert_eq!(entity.1.score(), 5);

        entity = iter.next().unwrap();
        assert_eq!(entity.1.label(), "Entity 3");
        assert_eq!(entity.1.score(), 6);
    }
}
