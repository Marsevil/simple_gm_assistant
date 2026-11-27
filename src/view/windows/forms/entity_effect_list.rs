//! This component shows the effect list for an entity.
//! The form show :
//! 1. A remainder of the entity label.
//! 2. A table with all the entity effects.
//!   - Label.
//!   - Remaining turn.
//!   - Total turn.
//!   - Colored circle green, red or yellow depending of the type
//!     (bonus, malus, neutral).

use std::rc::Rc;

use freya::prelude::*;
use freya::radio::use_radio;

use crate::{
    collections::EntityKey,
    state::AppStateChannel,
    state::effect::{Effect, EffectType},
    view::constants::colors,
};

#[derive(PartialEq, Eq, Hash)]
pub struct EntityEffectList {
    entity_key: EntityKey,
}

impl EntityEffectList {
    pub fn new(entity_key: EntityKey) -> Self {
        Self { entity_key }
    }
}

impl Component for EntityEffectList {
    fn render(&self) -> impl IntoElement {
        let entity_radio = use_radio(AppStateChannel::Entity(self.entity_key));
        let entities = entity_radio.slice_current(|s| s.entities());

        let (entity_label, effects) = {
            let entities = entities.read();
            let entity = entities.get(self.entity_key);
            entity.map_or((Rc::from("[ERROR] No entity"), Default::default()), |e| {
                (e.label_raw().clone(), e.effects().to_vec())
            })
        };

        rect()
            .vertical()
            .content(Content::flex())
            .spacing(12.)
            .theme_background()
            .child(entity_label.into_element())
            .child(
                Table::new()
                    .column_widths([Size::flex(1.), Size::px(80.), Size::px(80.), Size::px(40.)])
                    .child(TableRow::new().children(
                        ["Label", "Remaining turn", "Total turn"].map(|t| t.into_element()),
                    ))
                    .children(
                        effects
                            .into_iter()
                            .map(|effect| EntityEffectEntry::new(effect)),
                    ),
            )
    }
}

#[derive(PartialEq, Eq, Hash)]
pub struct EntityEffectEntry {
    effect: Effect<Rc<str>>,
    render_key: DiffKey,
}

impl EntityEffectEntry {
    pub fn new(effect: Effect<Rc<str>>) -> Self {
        Self {
            effect,
            render_key: DiffKey::None,
        }
    }

    fn circle_color(&self) -> Color {
        match self.effect.effect_type() {
            EffectType::Bonus => colors::BONUS_COLOR,
            EffectType::Malus => colors::MALUS_COLOR,
            EffectType::Neutral => colors::NEUTRAL_COLOR,
        }
    }
}

impl KeyExt for EntityEffectEntry {
    fn key_mut(&mut self) -> &mut DiffKey {
        &mut self.render_key
    }
}

impl Component for EntityEffectEntry {
    fn render(&self) -> impl IntoElement {
        let remaining_turn = self.effect.nb_turn() - self.effect.elapsed_turn();

        TableRow::new()
            .child(self.effect.label().into_element())
            .child(remaining_turn.to_string().into_element())
            .child(self.effect.nb_turn().to_string().into_element())
            .child(
                rect()
                    .width(Size::px(12.))
                    .height(Size::px(12.))
                    .background(self.circle_color())
                    .corner_radius(CornerRadius::new_all(6.)),
            )
    }
}
