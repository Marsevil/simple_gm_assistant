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

    /// TODO: Replace that function by a `current_entity_key`.
    /// `current_entity_key` should return an optional in case of empty list.
    /// Today, `current_entity_idx` can be dangling if entity list empty.
    pub fn current_entity_idx(&self) -> usize {
        self.current_entity_idx
    }

    /// Return `None` if there is no entity.
    pub fn current_entity(&self) -> Option<&Entity<Rc<str>>> {
        self.entities.get_by_idx(self.current_entity_idx)
    }

    pub fn round_num(&self) -> u8 {
        self.round_num
    }

    pub fn last_inserted_key(&self) -> Option<EntityKey> {
        self.last_added_entity
    }

    /// Clear all the game state.
    fn clear(&mut self) {
        self.entities.clear();
        self.current_entity_idx = 0;
        self.last_added_entity = None;
        self.round_num = 0;
    }

    /// Return `None` if there is no entity.
    fn current_entity_mut(&mut self) -> Option<&mut Entity<Rc<str>>> {
        self.entities.get_mut_by_idx(self.current_entity_idx)
    }

    fn end_turn(&mut self) {
        let current_entity_idx = self.current_entity_idx();
        let new_current_entity = current_entity_idx.saturating_add(1) % self.entities().len();
        if new_current_entity == 0 {
            // Pass to next round
            self.current_entity_idx = 0;
            self.round_num += 1;
        } else {
            self.current_entity_idx = new_current_entity;
        }
    }

    fn redo_turn(&mut self) {
        let new_current_entity = self.current_entity_idx().checked_sub(1);
        match new_current_entity {
            Some(new_current_entity) => {
                self.current_entity_idx = new_current_entity;
            }
            None => {
                self.current_entity_idx = self.entities.len().saturating_sub(1);
                self.round_num = self.round_num.saturating_sub(1);
            }
        };
    }
}

#[derive(PartialEq, Eq, Clone, Debug, Copy, Hash)]
pub enum AppStateChannel {
    Entities,
    Entity(EntityKey),
    NbRound,
    CurrentEntity,
    LastInsertedEntity,
    /// Used internally
    TurnEnd,
    /// Used internally
    TurnRedo,
    /// Used internally
    GameResetted,
}

impl RadioChannel<AppState> for AppStateChannel {
    fn derive_channel(self, radio: &AppState) -> Vec<Self> {
        match self {
            Self::NbRound => vec![self, AppStateChannel::CurrentEntity],
            Self::LastInsertedEntity => vec![self, Self::Entities],
            Self::TurnEnd => {
                if radio.entities().is_empty() {
                    return vec![];
                }

                let round_end = radio.current_entity_idx() == 0;
                let entity_turn_end = if round_end {
                    let last_idx = radio.entities().len().saturating_sub(1);
                    radio.entities().get_key(last_idx)
                } else {
                    let prev_idx = radio.current_entity_idx() - 1;
                    radio.entities().get_key(prev_idx)
                }
                .expect("[BUG] Idx from entities out of bound.");
                if round_end {
                    vec![
                        Self::NbRound,
                        Self::CurrentEntity,
                        Self::Entity(entity_turn_end),
                    ]
                } else {
                    vec![Self::CurrentEntity, Self::Entity(entity_turn_end)]
                }
            }
            Self::TurnRedo => {
                // TODO: Use optionality of `current_entity_idx` to check emptiness.
                if radio.entities().is_empty() {
                    return vec![];
                }

                let redo_round_end = radio.current_entity_idx() == radio.entities().len() - 1;
                let entity_turn_redo = if redo_round_end {
                    radio.entities().get_key(0)
                } else {
                    let next_idx = radio.current_entity_idx() + 1;
                    radio.entities().get_key(next_idx)
                }
                .expect("[BUG] Idx from entities out of bound.");
                if redo_round_end {
                    vec![
                        Self::NbRound,
                        Self::CurrentEntity,
                        Self::Entity(entity_turn_redo),
                    ]
                } else {
                    vec![Self::CurrentEntity, Self::Entity(entity_turn_redo)]
                }
            }
            Self::GameResetted => vec![Self::NbRound, Self::CurrentEntity, Self::Entities],
            _ => vec![self],
        }
    }
}

#[derive(Debug)]
pub enum AppStateAction {
    AddEntity(Entity<Rc<str>>),
    NextEntity,
    PrevEntity,
    SortEntities,
    ResetGame,
    UpdateEntityHealth(EntityKey, u8),
    AddEntityEffect(EntityKey, Effect<Rc<str>>),
}

/// Contains reducer specific functions.
impl AppState {
    fn insert_entity(&mut self, entity: Entity<Rc<str>>) -> ChannelSelection<AppStateChannel> {
        let new_idx = self.entities.insert(entity);
        self.last_added_entity = Some(new_idx);

        log::debug!("insert_entity : entity count {}", self.entities.len());
        ChannelSelection::Select(AppStateChannel::LastInsertedEntity)
    }

    /// TODO: Should only calls internal functions
    /// and then return the right channel selection.
    fn next_entity(&mut self) -> ChannelSelection<AppStateChannel> {
        {
            let Some(current_entity) = self.current_entity_mut() else {
                return ChannelSelection::Silence;
            };
            for effect in current_entity.effects_mut() {
                effect.next_turn();
            }
        }

        self.end_turn();
        ChannelSelection::Select(AppStateChannel::TurnEnd)
    }

    /// TODO: Should only calls internal functions
    /// and then return the right channel selection.
    fn prev_entity(&mut self) -> ChannelSelection<AppStateChannel> {
        {
            let Some(current_entity) = self.current_entity_mut() else {
                return ChannelSelection::Silence;
            };
            for effect in current_entity.effects_mut() {
                effect.previous_turn();
            }
        }

        self.redo_turn();
        ChannelSelection::Select(AppStateChannel::TurnRedo)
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

        log::debug!(
            "add_entity_effect : total effects {}",
            entity.effects().len()
        );
        ChannelSelection::Select(AppStateChannel::Entity(key))
    }

    fn reset_game(&mut self) -> ChannelSelection<AppStateChannel> {
        self.clear();

        ChannelSelection::Select(AppStateChannel::GameResetted)
    }
}

impl DataReducer for AppState {
    type Channel = AppStateChannel;
    type Action = AppStateAction;

    fn reduce(&mut self, action: Self::Action) -> ChannelSelection<Self::Channel> {
        log::debug!("reduce: {action:?}");

        match action {
            AppStateAction::AddEntity(entity) => self.insert_entity(entity),
            AppStateAction::NextEntity => self.next_entity(),
            AppStateAction::PrevEntity => self.prev_entity(),
            AppStateAction::SortEntities => self.sort_entities(),
            AppStateAction::UpdateEntityHealth(key, health) => self.update_entity(key, health),
            AppStateAction::AddEntityEffect(key, effect) => self.add_entity_effect(key, effect),
            AppStateAction::ResetGame => self.reset_game(),
        }
    }
}
