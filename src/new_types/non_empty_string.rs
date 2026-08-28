#[derive(Debug, Hash, PartialEq, Eq, Clone)]
pub struct NonEmptyString {
    value: String,
}

impl NonEmptyString {
    pub fn into_string(self) -> String {
        String::from(self)
    }
}

impl TryFrom<String> for NonEmptyString {
    type Error = EmptyStringError;

    fn try_from(value: String) -> Result<Self, Self::Error> {
        if value.is_empty() {
            return Err(EmptyStringError);
        }

        Ok(Self { value })
    }
}

impl From<NonEmptyString> for String {
    fn from(value: NonEmptyString) -> Self {
        value.value
    }
}

impl TryFrom<&'static str> for NonEmptyString {
    type Error = EmptyStringError;

    fn try_from(value: &'static str) -> Result<Self, Self::Error> {
        if value.is_empty() {
            return Err(EmptyStringError);
        }

        Ok(Self {
            value: value.to_string(),
        })
    }
}

impl AsRef<str> for NonEmptyString {
    fn as_ref(&self) -> &str {
        &self.value
    }
}

#[derive(Debug, Clone, Copy)]
pub struct EmptyStringError;
