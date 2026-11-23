use std::fmt::Display;

use freya::prelude::*;

type OperationValueT = u8;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OperationType {
    Set,
    Add,
    Sub,
}

impl OperationType {
    pub fn from_char(value: char) -> Self {
        value.into()
    }

    pub fn into_str(self) -> &'static str {
        self.into()
    }
}

impl From<char> for OperationType {
    fn from(value: char) -> Self {
        match value {
            '+' => Self::Add,
            '-' => Self::Sub,
            _ => Self::Set,
        }
    }
}

impl From<OperationType> for &str {
    fn from(value: OperationType) -> Self {
        match value {
            OperationType::Add => "+",
            OperationType::Sub => "-",
            OperationType::Set => "",
        }
    }
}

impl Display for OperationType {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.into_str())
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Operation {
    operation_type: OperationType,
    value: OperationValueT,
}

impl Operation {
    pub fn result(self, oth_value: OperationValueT) -> OperationValueT {
        match self.operation_type {
            OperationType::Add => oth_value + self.value,
            OperationType::Sub => oth_value - self.value,
            OperationType::Set => self.value,
        }
    }
}

impl TryFrom<&str> for Operation {
    type Error = ();

    fn try_from(raw: &str) -> Result<Self, Self::Error> {
        let operation_type = match raw.chars().next() {
            Some(raw_op) => OperationType::from(raw_op),
            None => return Err(()),
        };

        let raw_value = if operation_type == OperationType::Set {
            raw
        } else {
            &raw[1..]
        };

        let value = OperationValueT::from_str_radix(raw_value, 10).map_err(|_| ())?;

        Ok(Operation {
            operation_type,
            value,
        })
    }
}

impl Display for Operation {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}{}", self.operation_type.into_str(), self.value)
    }
}

impl From<OperationValueT> for Operation {
    fn from(value: OperationValueT) -> Self {
        Operation {
            operation_type: OperationType::Set,
            value,
        }
    }
}

#[derive(Clone, PartialEq)]
pub struct OperationInput {
    placeholder: Option<Operation>,
    value: WritableSetter<Option<Operation>>,
    on_submit: EventHandler<Option<Operation>>,
    auto_focus: bool,
}

impl OperationInput {
    pub fn new(value: impl Into<WritableSetter<Option<Operation>>>) -> Self {
        Self {
            value: value.into(),
            placeholder: None,
            auto_focus: false,
            on_submit: (|_| {}).into(),
        }
    }

    pub fn placeholder(self, placeholder: impl Into<Operation>) -> Self {
        Self {
            placeholder: Some(placeholder.into()),
            ..self
        }
    }

    pub fn auto_focus(self, value: impl Into<bool>) -> Self {
        Self {
            auto_focus: value.into(),
            ..self
        }
    }

    pub fn on_submit(self, value: impl Into<EventHandler<Option<Operation>>>) -> Self {
        Self {
            on_submit: value.into(),
            ..self
        }
    }
}

impl Component for OperationInput {
    fn render(&self) -> impl IntoElement {
        let mut value = self.value.clone();
        let placeholder = self.placeholder;
        let raw_value = use_side_effect_value({
            let value = self.value.clone();
            move || {
                value
                    .read()
                    .map(|value| value.to_string())
                    .unwrap_or_default()
            }
        });

        use_side_effect(move || {
            let operation = Operation::try_from(raw_value.read().as_ref());
            if let Ok(operation) = operation {
                value.set_if_modified(Some(operation));
            }
        });

        let on_submit = {
            let on_submit = self.on_submit.clone();
            move |value: String| on_submit.call(Operation::try_from(value.as_ref()).ok())
        };

        Input::new(raw_value)
            .map(placeholder, |el, placeholder| {
                el.placeholder(placeholder.to_string())
            })
            .on_submit(on_submit)
            .auto_focus(self.auto_focus)
    }
}
