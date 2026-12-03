//! This component shows the active effect list for an entity.
//! The form show :
//! 1. A remainder of the entity label.
//! 2. A table with the entity active effects.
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
    view::constants::{colors, icons},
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
                (
                    e.label_raw().clone(),
                    e.active_effects().cloned().collect::<Vec<_>>(),
                )
            })
        };

        use_side_effect({
            let effects_len = effects.len();
            move || {
                log::debug!("Effect list opened. Showing {} effect.s.", effects_len);
            }
        });

        rect()
            .vertical()
            .content(Content::flex())
            .spacing(12.)
            .theme_background()
            .child(entity_label.into_element())
            .child(
                Table::new()
                    .child(TableRow::new().children([
                        table_icon(icons::label_icon()),
                        table_icon(icons::remaining_turn_icon()),
                        table_icon(icons::turn_number_icon()),
                        table_icon(icons::any_effect_icon()),
                    ]))
                    .children(effects.into_iter().map(EntityEffectEntry::new)),
            )
    }
}

#[derive(PartialEq, Eq, Hash)]
struct EntityEffectEntry {
    effect: Effect<Rc<str>>,
    render_key: DiffKey,
}

impl EntityEffectEntry {
    fn new(effect: Effect<Rc<str>>) -> Self {
        Self {
            effect,
            render_key: DiffKey::None,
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

        let circle_color = use_memo({
            let effect_type = self.effect.effect_type();
            move || match effect_type {
                EffectType::Bonus => colors::BONUS_COLOR,
                EffectType::Malus => colors::MALUS_COLOR,
                EffectType::Neutral => colors::NEUTRAL_COLOR,
            }
        });

        TableRow::new()
            .child(self.effect.label().into_element())
            .child(remaining_turn.to_string().into_element())
            .child(self.effect.nb_turn().to_string().into_element())
            .child(
                rect()
                    .width(Size::px(12.))
                    .height(Size::px(12.))
                    .background(circle_color())
                    .corner_radius(CornerRadius::new_all(6.)),
            )
    }
}

fn table_icon(icon: impl Into<ImageSource>) -> impl IntoElement {
    const TABLE_ICON_SIZE: f32 = 16.;

    SvgViewer::new(icon)
        .width(Size::px(TABLE_ICON_SIZE))
        .height(Size::px(TABLE_ICON_SIZE))
        .main_align(Alignment::Center)
}
