use std::str::FromStr;

use freya::prelude::*;

#[derive(Clone, PartialEq)]
pub struct NumberInput<T>
where
    T: PartialEq + 'static,
{
    value: Writable<Option<T>>,
    placeholder: Option<T>,
    width: Option<Size>,
    compact: bool,
}

impl<T> NumberInput<T>
where
    T: PartialEq + 'static,
{
    pub fn new(value: impl IntoWritable<Option<T>>) -> Self {
        Self {
            value: value.into_writable(),
            placeholder: None,
            width: None,
            compact: false,
        }
    }

    pub fn placeholder(self, placeholder: T) -> Self {
        Self {
            placeholder: Some(placeholder),
            ..self
        }
    }

    pub fn width(self, width: Size) -> Self {
        Self {
            width: Some(width),
            ..self
        }
    }

    pub fn compact(mut self) -> Self {
        self.compact = true;
        self
    }
}

impl<T> Component for NumberInput<T>
where
    T: Clone + PartialEq + FromStr + ToString + 'static,
{
    fn render(&self) -> impl IntoElement {
        let mut text = use_state(String::new);

        use_side_effect({
            let mut value = self.value.clone();
            move || {
                let new_val = text.read().parse::<T>().ok();
                value.set_if_modified(new_val);
            }
        });

        use_side_effect({
            let value = self.value.clone();
            move || {
                let new_txt = value
                    .read()
                    .cloned()
                    .map(|val| val.to_string())
                    .unwrap_or_default();
                text.set_if_modified(new_txt);
            }
        });

        let validate_input = move |event: InputValidator| {
            let new_text = event.text();

            if new_text.is_empty() {
                event.set_valid(true);
                return;
            }

            match event.text().parse::<T>() {
                Ok(_) => event.set_valid(true),
                Err(_) => event.set_valid(false),
            }
        };

        Input::new(text)
            .on_validate(validate_input)
            .maybe(self.compact, |e| e.compact())
            .map(self.placeholder.clone(), |el, v| {
                el.placeholder(v.to_string())
            })
            .map(self.width.clone(), |el, v| el.width(v))
    }
}
