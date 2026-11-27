use freya::radio::{ChannelSelection, DataReducer, RadioChannel};
use log::error;
use std::rc::Rc;

use crate::{
    collections::{EntityKey, SortedEntities},
    state::{Entity, effect::Effect},
};

#[derive(Default, Clone, Debug, PartialEq, Eq)]
pub struct AppState {
    entities: SortedEntities<Rc<str>>,
    round_num: u8,
    current_entity_idx: usize,
    last_added_entity: Option<EntityKey>,
}

impl AppState {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn from_entities(entities: Vec<Entity<Rc<str>>>) -> Self {
        let entities = SortedEntities::from_iter(entities);

        Self {
            entities,
            round_num: 0,
            current_entity_idx: 0,
            last_added_entity: None,
        }
    }

    pub fn entities(&self) -> &SortedEntities<Rc<str>> {
        &self.entities
    }

    pub fn current_entity(&self) -> usize {
        self.current_entity_idx
    }

    pub fn round_num(&self) -> u8 {
        self.round_num
    }

    pub fn last_inserted_key(&self) -> Option<EntityKey> {
        self.last_added_entity
    }
}

#[derive(PartialEq, Eq, Clone, Debug, Copy, Hash)]
pub enum AppStateChannel {
    Entities,
    Entity(EntityKey),
    NbRound,
    CurrentEntity,
    LastInsertedEntity,
}

impl RadioChannel<AppState> for AppStateChannel {
    fn derive_channel(self, _radio: &AppState) -> Vec<Self> {
        match self {
            Self::NbRound => vec![self, AppStateChannel::CurrentEntity],
            Self::LastInsertedEntity => vec![self, Self::Entities],
            _ => vec![self],
        }
    }
}

pub enum AppStateAction {
    AddEntity(Entity<Rc<str>>),
    NextEntity,
    PrevEntity,
    SortEntities,
    UpdateEntityHealth(EntityKey, u8),
    AddEntityEffect(EntityKey, Effect<Rc<str>>),
}

/// Contains reducer specific functions.
impl AppState {
    fn insert_entity(&mut self, entity: Entity<Rc<str>>) -> ChannelSelection<AppStateChannel> {
        let new_idx = self.entities.insert(entity);
        self.last_added_entity = Some(new_idx);
        ChannelSelection::Select(AppStateChannel::LastInsertedEntity)
    }

    fn next_entity(&mut self) -> ChannelSelection<AppStateChannel> {
        let max_idx = self.entities.len();
        if max_idx == 0 {
            return ChannelSelection::Silence;
        }

        let new_current_entity = self.current_entity_idx.saturating_add(1);
        if new_current_entity >= max_idx {
            // Pass to next turn
            self.current_entity_idx = 0;
            self.round_num += 1;
            return ChannelSelection::Select(AppStateChannel::NbRound);
        }

        self.current_entity_idx = new_current_entity;
        ChannelSelection::Select(AppStateChannel::CurrentEntity)
    }

    fn prev_entity(&mut self) -> ChannelSelection<AppStateChannel> {
        let max_idx = self.entities.len();
        if max_idx == 0 {
            return ChannelSelection::Silence;
        }

        let new_current_entity = self.current_entity_idx.checked_sub(1);
        match new_current_entity {
            Some(new_current_entity) => {
                self.current_entity_idx = new_current_entity;
                ChannelSelection::Select(AppStateChannel::CurrentEntity)
            }
            None => {
                self.current_entity_idx = self.entities.len().saturating_sub(1);
                self.round_num = self.round_num.saturating_sub(1);
                ChannelSelection::Select(AppStateChannel::NbRound)
            }
        }
    }

    fn update_entity(
        &mut self,
        key: EntityKey,
        entity_health: u8,
    ) -> ChannelSelection<AppStateChannel> {
        let Some(entity) = self.entities.get_mut(key) else {
            error!("Entity does not exist.");
            return ChannelSelection::Silence;
        };
        entity.set_health(entity_health);

        ChannelSelection::Select(AppStateChannel::Entity(key))
    }

    fn sort_entities(&mut self) -> ChannelSelection<AppStateChannel> {
        self.entities.sort();

        ChannelSelection::Select(AppStateChannel::Entities)
    }

    fn add_entity_effect(
        &mut self,
        key: EntityKey,
        effect: Effect<Rc<str>>,
    ) -> ChannelSelection<AppStateChannel> {
        let Some(entity) = self.entities.get_mut(key) else {
            error!("[BUG] Entity does not exist. Unable to add effect");
            return ChannelSelection::Silence;
        };

        entity.effects_mut().push(effect);

        ChannelSelection::Select(AppStateChannel::Entity(key))
    }
}

impl DataReducer for AppState {
    type Channel = AppStateChannel;
    type Action = AppStateAction;

    fn reduce(&mut self, action: Self::Action) -> ChannelSelection<Self::Channel> {
        match action {
            AppStateAction::AddEntity(entity) => self.insert_entity(entity),
            AppStateAction::NextEntity => self.next_entity(),
            AppStateAction::PrevEntity => self.prev_entity(),
            AppStateAction::SortEntities => self.sort_entities(),
            AppStateAction::UpdateEntityHealth(key, health) => self.update_entity(key, health),
            AppStateAction::AddEntityEffect(key, effect) => self.add_entity_effect(key, effect),
        }
    }
}
