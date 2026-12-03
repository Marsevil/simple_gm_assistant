//! `AddEffectForm` displays a vertical stack of :
//! 1. Text input for effect name
//! 2. Number input for turns
//! 3. Three effect type buttons (Bonus/Malus/Neutral) with icon representation
//! 4. Validation button
//!
//! Clicking a type button selects it with color/border emphasis.
//! The validation button is disabled when turns input is empty or label is empty.

use std::rc::Rc;

use freya::prelude::*;
use freya::radio::{RadioReducer, use_radio};

use crate::collections::EntityKey;
use crate::new_types::NonEmpty;
use crate::state::effect::{Effect, EffectType};
use crate::state::{AppStateAction, AppStateChannel};
use crate::view::components::NumberInput;
use crate::view::constants::{colors, icons};

#[derive(PartialEq)]
pub struct AddEffectForm {
    entity_key: EntityKey,
    on_submit: Option<EventHandler<()>>,
}

impl AddEffectForm {
    pub fn new(entity_key: EntityKey) -> Self {
        Self {
            entity_key,
            on_submit: None,
        }
    }

    pub fn on_submit(self, on_submit: impl Into<EventHandler<()>>) -> Self {
        Self {
            on_submit: Some(on_submit.into()),
            ..self
        }
    }
}

impl Component for AddEffectForm {
    fn render(&self) -> impl IntoElement {
        const SPACING: f32 = 6.;

        let mut state_radio = use_radio(AppStateChannel::Entity(self.entity_key));

        let label = use_state(String::new);
        let turns = use_state(|| Option::<i8>::None);
        let mut selected_effect_type = use_state(|| EffectType::Malus);

        let validate_enabled =
            use_memo(move || !label.read().is_empty() && !turns.read().is_none());

        let mut on_submit = {
            let entity_key = self.entity_key;
            let on_submit = self.on_submit.clone();
            move || {
                let Ok(label) = NonEmpty::try_from(Rc::<str>::from(label.peek().as_str())) else {
                    log::debug!("Label is empty. Unable to create an effect.");
                    return;
                };
                // TODO: `nb_turn` accepts negative value. On creation we need to enforce positive
                // Fix: `nb_turn` should be `u8` and `remaining_turn` should be `i16` to
                // to handle previous.
                let Some(nb_turn) = *turns.peek() else {
                    log::debug!("Nb turn is empty. Unable to create an effect.");
                    return;
                };

                let effect_type = *selected_effect_type.peek();

                let effect = Effect::new(label, nb_turn, effect_type);
                state_radio.apply(AppStateAction::AddEntityEffect(entity_key, effect));

                on_submit.as_ref().inspect(|cb| cb.call(()));
            }
        };

        rect()
            .width(Size::auto())
            .height(Size::auto())
            .vertical()
            .spacing(SPACING)
            .children(vec![
                rect()
                    .width(Size::auto())
                    .height(Size::auto())
                    .horizontal()
                    .spacing(SPACING)
                    .content(Content::flex())
                    .cross_align(Alignment::Center)
                    .children(vec![
                        label_icon(icons::label_icon()).into_element(),
                        Input::new(label)
                            .width(Size::flex(1.))
                            .auto_focus(true)
                            .compact()
                            .into_element(),
                    ]),
                rect()
                    .width(Size::auto())
                    .height(Size::auto())
                    .horizontal()
                    .spacing(SPACING)
                    .content(Content::flex())
                    .cross_align(Alignment::Center)
                    .children(vec![
                        label_icon(icons::turn_number_icon()).into_element(),
                        NumberInput::new(turns)
                            .width(Size::flex(1.))
                            .compact()
                            .into_element(),
                    ]),
                rect()
                    .width(Size::fill())
                    .horizontal()
                    .content(Content::flex())
                    .main_align(Alignment::SpaceEvenly)
                    .children(vec![
                        IconBtn::new(icons::bonus_icon())
                            .selected(*selected_effect_type.read() == EffectType::Bonus)
                            .selected_color(colors::BONUS_COLOR)
                            .on_press(move |_| selected_effect_type.set(EffectType::Bonus)),
                        IconBtn::new(icons::malus_icon())
                            .selected(*selected_effect_type.read() == EffectType::Malus)
                            .selected_color(colors::MALUS_COLOR)
                            .on_press(move |_| selected_effect_type.set(EffectType::Malus)),
                        IconBtn::new(icons::neutral_icon())
                            .selected(*selected_effect_type.read() == EffectType::Neutral)
                            .selected_color(colors::NEUTRAL_COLOR)
                            .on_press(move |_| selected_effect_type.set(EffectType::Neutral)),
                    ]),
                rect().center().child(
                    Button::new()
                        .on_press(move |_| on_submit())
                        .enabled(validate_enabled())
                        .child(
                            SvgViewer::new(icons::validate_icon())
                                .width(Size::fill())
                                .height(Size::px(40.)),
                        ),
                ),
            ])
    }
}

#[derive(PartialEq, Clone)]
struct IconBtn {
    on_press: Option<EventHandler<Event<PressEventData>>>,
    icon: ImageSource,
    selected: bool,
    selected_color: Option<Color>,
}

impl IconBtn {
    pub fn new(icon: impl Into<ImageSource>) -> Self {
        Self {
            icon: icon.into(),
            on_press: None,
            selected_color: None,
            selected: false,
        }
    }

    pub fn selected(mut self, selected: impl Into<bool>) -> Self {
        self.selected = selected.into();
        self
    }

    pub fn on_press(mut self, cb: impl Into<EventHandler<Event<PressEventData>>>) -> Self {
        self.on_press = Some(cb.into());
        self
    }

    pub fn selected_color(mut self, color: impl Into<Color>) -> Self {
        self.selected_color = Some(color.into());
        self
    }
}

impl ComponentOwned for IconBtn {
    fn render(self) -> impl IntoElement {
        const BTN_SIZE_PX: f32 = 40.;

        Button::new()
            .child(
                SvgViewer::new(self.icon)
                    .width(Size::px(BTN_SIZE_PX))
                    .height(Size::px(BTN_SIZE_PX)),
            )
            .maybe(self.selected, |e| {
                e.map(self.selected_color, |e, color| {
                    e.border_fill(color).color(color)
                })
            })
            .map(self.on_press, |e, cb| e.on_press(cb))
    }
}

fn label_icon(icon: impl Into<ImageSource>) -> SvgViewer {
    const LABEL_ICON_SIZE: f32 = 20.;

    SvgViewer::new(icon)
        .width(Size::px(LABEL_ICON_SIZE))
        .height(Size::px(LABEL_ICON_SIZE))
}
