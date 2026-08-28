use std::marker::PhantomData;

use crate::new_types::NonEmptyString;

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct Entity {
    label: NonEmptyString,
    score: ScoreT,
    max_health: HealthT,
    health: HealthT,
}

impl Entity {
    pub fn label(&self) -> &str {
        self.label.as_ref()
    }

    pub fn score(&self) -> ScoreT {
        self.score
    }

    pub fn max_health(&self) -> HealthT {
        self.max_health
    }

    pub fn health(&self) -> HealthT {
        self.health
    }

    pub fn set_health(&mut self, health: HealthT) {
        self.health = health;
    }
}

pub struct EntityBuilder<State> {
    pub label: Option<NonEmptyString>,
    pub score: u8,
    pub max_health: u8,
    pub health: Option<u8>,
    _state: PhantomData<State>,
}

impl<T> EntityBuilder<T> {
    pub fn label(self, label: NonEmptyString) -> EntityBuilder<WithLabelState> {
        EntityBuilder::<WithLabelState> {
            label: Some(label),
            score: self.score,
            max_health: self.max_health,
            health: self.health,
            _state: Default::default(),
        }
    }

    pub fn score(self, score: ScoreT) -> Self {
        Self { score, ..self }
    }

    pub fn max_health(self, max_health: HealthT) -> Self {
        Self { max_health, ..self }
    }

    pub fn health(self, health: Option<HealthT>) -> Self {
        Self { health, ..self }
    }
}

impl EntityBuilder<WithLabelState> {
    pub fn build(self) -> Entity {
        let label = self.label.unwrap();
        let max_health = self.max_health;
        let health = match self.health {
            Some(health) => health,
            None => max_health,
        };
        let score = self.score;

        Entity {
            label,
            score,
            max_health,
            health,
        }
    }
}

impl Default for EntityBuilder<NoLabelState> {
    fn default() -> Self {
        Self {
            label: None,
            score: 0,
            max_health: 0,
            health: None,
            _state: Default::default(),
        }
    }
}

type ScoreT = u8;
type HealthT = u8;

pub struct NoLabelState;
pub struct WithLabelState;
