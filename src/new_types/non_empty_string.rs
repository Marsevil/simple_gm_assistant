//! Define a string that can't be empty.

use std::{borrow::Cow, ops::Deref, rc::Rc, sync::Arc};

#[derive(Debug, Hash, PartialEq, Eq)]
pub struct NonEmpty<InnerStr = String>
where
    InnerStr: AsRef<str>,
{
    value: InnerStr,
}

impl<InnerStr> NonEmpty<InnerStr>
where
    InnerStr: AsRef<str>,
{
    pub fn new(value: InnerStr) -> Result<Self, EmptyStringError<InnerStr>> {
        if value.as_ref().trim().is_empty() {
            return Err(EmptyStringError(value));
        }

        Ok(Self { value })
    }

    pub fn inner(&self) -> &InnerStr {
        &self.value
    }

    pub fn into_inner(self) -> InnerStr {
        self.value
    }
}

impl<InnerStr> Clone for NonEmpty<InnerStr>
where
    InnerStr: AsRef<str> + Clone,
{
    fn clone(&self) -> Self {
        Self {
            value: self.value.clone(),
        }
    }
}

impl<InnerStr> Deref for NonEmpty<InnerStr>
where
    InnerStr: AsRef<str>,
{
    type Target = InnerStr;

    fn deref(&self) -> &Self::Target {
        self.inner()
    }
}

impl<'a> TryFrom<&'a str> for NonEmpty<&'a str> {
    type Error = EmptyStringError<&'a str>;

    fn try_from(value: &'a str) -> Result<Self, Self::Error> {
        NonEmpty::new(value)
    }
}

impl<'a> TryFrom<Cow<'a, str>> for NonEmpty<Cow<'a, str>> {
    type Error = EmptyStringError<Cow<'a, str>>;

    fn try_from(value: Cow<'a, str>) -> Result<Self, Self::Error> {
        Self::new(value)
    }
}

macro_rules! impl_try_from_owned {
    ($($t:ty),* $(,)?) => {$(
        impl TryFrom<$t> for NonEmpty<$t> {
            type Error = EmptyStringError<$t>;

            fn try_from(value: $t) -> Result<Self, Self::Error> {
                NonEmpty::new(value)
            }
        }
    )*};
}

impl_try_from_owned!(String, Rc<str>, Arc<str>, Box<str>);

impl<Str> AsRef<str> for NonEmpty<Str>
where
    Str: AsRef<str>,
{
    fn as_ref(&self) -> &str {
        self.value.as_ref()
    }
}

#[derive(Debug, Clone, Copy)]
pub struct EmptyStringError<T>(pub T);

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn should_success_on_non_empty_string() {
        let value = "Hello, world !";
        let non_empty = NonEmpty::try_from(value);
        assert!(matches!(non_empty, Ok(_)))
    }

    #[test]
    fn should_fail_on_empty() {
        let value = "";
        let non_empty = NonEmpty::try_from(value);
        assert!(matches!(non_empty, Err(EmptyStringError(_))))
    }

    #[test]
    fn should_fail_on_whitespace() {
        let value = "\t  \n";
        let non_empty = NonEmpty::try_from(value);

        assert!(matches!(non_empty, Err(EmptyStringError(_))))
    }

    #[test]
    fn should_handle_shared_reference() {
        let value = Rc::<str>::from("Hello, world");
        let non_empty = NonEmpty::try_from(value.clone()).unwrap();
        let _non_empty = non_empty.clone();

        assert_eq!(Rc::strong_count(&value), 3)
    }
}
