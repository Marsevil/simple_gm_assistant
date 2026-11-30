//! That struct handles an effect and the number of turns remaining for the effect.

use crate::new_types::NonEmpty;

#[derive(Debug, PartialEq, Eq, Hash)]
pub struct Effect<StrContainer = String>
where
    StrContainer: AsRef<str>,
{
    effect_type: EffectType,
    label: NonEmpty<StrContainer>,
    nb_turn: TurnCountT,
    elapsed_turn: TurnCountT,
}

impl<StrContainer> Effect<StrContainer>
where
    StrContainer: AsRef<str>,
{
    pub fn new(
        label: NonEmpty<StrContainer>,
        nb_turn: TurnCountT,
        effect_type: EffectType,
    ) -> Self {
        Self {
            label,
            nb_turn,
            elapsed_turn: 0,
            effect_type,
        }
    }

    pub fn label(&self) -> &str {
        self.label.as_ref()
    }

    pub fn label_raw(&self) -> &NonEmpty<StrContainer> {
        &self.label
    }

    pub fn elapsed_turn(&self) -> TurnCountT {
        self.elapsed_turn
    }

    pub fn nb_turn(&self) -> TurnCountT {
        self.nb_turn
    }

    pub fn effect_type(&self) -> EffectType {
        self.effect_type
    }

    /// Is active accept 0 and `nb_turn` to avoid dealing with
    /// "Until the end of your next turn" effects.
    pub fn is_active(&self) -> bool {
        self.elapsed_turn >= 0 && self.elapsed_turn <= self.nb_turn
    }

    pub fn next_turn(&mut self) {
        self.elapsed_turn += 1;
    }

    pub fn previous_turn(&mut self) {
        self.elapsed_turn -= 1;
    }
}

impl<StrContainer> Clone for Effect<StrContainer>
where
    StrContainer: AsRef<str> + Clone,
{
    fn clone(&self) -> Self {
        Self {
            label: self.label.clone(),
            nb_turn: self.nb_turn,
            elapsed_turn: self.elapsed_turn,
            effect_type: self.effect_type,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum EffectType {
    Bonus,
    Malus,
    Neutral,
}

type TurnCountT = i8;
