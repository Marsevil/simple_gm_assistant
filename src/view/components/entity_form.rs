use freya::prelude::*;

use crate::view::components::NumberInput;

#[derive(PartialEq, Clone)]
pub struct EntityForm<ScoreT, MaxHealthT, HealthT, LabelT>
where
    ScoreT: IntoWritable<Option<u8>>,
    MaxHealthT: IntoWritable<Option<u8>>,
    HealthT: IntoWritable<Option<u8>>,
    LabelT: Into<Writable<String>>,
{
    score: ScoreT,
    health: HealthT,
    max_health: MaxHealthT,
    label: LabelT,
    btn_label: Option<Element>,
    on_submit: EventHandler<Event<PressEventData>>,
}

impl<ScoreT, MaxHealthT, HealthT, LabelT> EntityForm<ScoreT, MaxHealthT, HealthT, LabelT>
where
    ScoreT: IntoWritable<Option<u8>>,
    MaxHealthT: IntoWritable<Option<u8>>,
    HealthT: IntoWritable<Option<u8>>,
    LabelT: Into<Writable<String>>,
{
    pub fn new(score: ScoreT, max_health: MaxHealthT, health: HealthT, label: LabelT) -> Self {
        Self {
            score,
            health,
            max_health,
            label,
            btn_label: Default::default(),
            on_submit: EventHandler::new(|_| {}),
        }
    }

    pub fn btn_label(self, btn_label: impl IntoElement) -> Self {
        Self {
            btn_label: btn_label.into_element().into(),
            ..self
        }
    }

    pub fn on_submit(self, on_submit: impl Into<EventHandler<Event<PressEventData>>>) -> Self {
        Self {
            on_submit: on_submit.into(),
            ..self
        }
    }
}

impl<ScoreT, MaxHealthT, HealthT, LabelT> ComponentOwned
    for EntityForm<ScoreT, MaxHealthT, HealthT, LabelT>
where
    ScoreT: PartialEq + IntoWritable<Option<u8>> + Clone + 'static,
    MaxHealthT: PartialEq + IntoWritable<Option<u8>> + Clone + 'static,
    HealthT: PartialEq + IntoWritable<Option<u8>> + Clone + 'static,
    LabelT: PartialEq + Into<Writable<String>> + Clone + 'static,
{
    fn render(self) -> impl IntoElement {
        let max_health = self.max_health.clone().into_writable();

        rect()
            .vertical()
            .spacing(5.0)
            .child(
                rect()
                    .horizontal()
                    .spacing(5.)
                    .width(Size::fill())
                    .content(Content::flex())
                    .child(Input::new(self.label.into()).width(Size::flex(4.)))
                    .child(NumberInput::new(self.score).width(Size::flex(1.)))
                    .child(
                        NumberInput::new(self.health)
                            .width(Size::flex(1.))
                            .map(*max_health.read(), |el, val| el.placeholder(val)),
                    )
                    .child("/")
                    .child(NumberInput::new(self.max_health).width(Size::flex(1.))),
            )
            .child(
                Button::new()
                    .width(Size::fill())
                    .map(self.btn_label, |el, val| el.child(val))
                    .on_press(self.on_submit),
            )
    }
}
