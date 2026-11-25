use std::marker::PhantomData;

use crate::new_types::NonEmpty;

#[derive(Debug, PartialEq, Eq, Hash)]
pub struct Entity<StrContainer = String>
where
    StrContainer: AsRef<str>,
{
    label: NonEmpty<StrContainer>,
    score: ScoreT,
    max_health: HealthT,
    health: HealthT,
}

impl<StrContainer> Entity<StrContainer>
where
    StrContainer: AsRef<str>,
{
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

impl<StrContainer> Clone for Entity<StrContainer>
where
    StrContainer: AsRef<str> + Clone,
{
    fn clone(&self) -> Self {
        Self {
            health: self.health,
            max_health: self.max_health,
            label: self.label.clone(),
            score: self.score,
        }
    }
}

pub struct EntityBuilder<StrContainer, State>
where
    StrContainer: AsRef<str>,
{
    pub label: Option<NonEmpty<StrContainer>>,
    pub score: u8,
    pub max_health: u8,
    pub health: Option<u8>,
    _state: PhantomData<State>,
}

impl<StrContainer, State> EntityBuilder<StrContainer, State>
where
    StrContainer: AsRef<str>,
{
    pub fn label<OutStrContainer>(
        self,
        label: NonEmpty<OutStrContainer>,
    ) -> EntityBuilder<OutStrContainer, WithLabelState>
    where
        OutStrContainer: AsRef<str>,
    {
        EntityBuilder::<OutStrContainer, WithLabelState> {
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

impl<StrContainer> EntityBuilder<StrContainer, WithLabelState>
where
    StrContainer: AsRef<str>,
{
    pub fn build(self) -> Entity<StrContainer> {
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

impl Default for EntityBuilder<String, NoLabelState> {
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
