/// Represents none, one, or too many values.
///
/// Please see [the crate-level documentation](super).
#[derive(Default, Debug, Hash, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub enum Zotm<T> {
    /// No values
    #[default]
    Zero,
    /// Exactly one value
    One(T),
    /// Two or more values, where the exact values do not matter and the exact quantity of values
    /// does not matter.
    TooMany,
}

impl<T> Zotm<T> {

    /// Returns `true` if this is a [`Zotm::Zero`] value.
    pub fn is_zero(&self) -> bool {
        matches!(self, Zotm::Zero)
    }

    /// Returns `true` if this is a [`Zotm::One`] value.
    pub fn is_one(&self) -> bool {
        matches!(self, Zotm::One(_))
    }

    /// Returns `true` if this is a [`Zotm::One`] value and the contained value matches a given
    /// predicate function.
    pub fn is_one_and<F: FnOnce(T) -> bool>(self, f: F) -> bool {
        match self {
            Zotm::One(x) => f(x),
            _ => false,
        }
    }

    /// Returns `true` if this is a [`Zotm::TooMany`] value.
    pub fn is_too_many(&self) -> bool {
        matches!(self, Zotm::TooMany)
    }

    /// Convert from `Zotm<T>` to `Option<T>`.
    ///
    /// If this value is [`Zotm::One`], returns [`Option::Some`].
    ///
    /// If this value is [`Zotm::Zero`] or [`Zotm::TooMany`], returns [`Option::None`].
    pub fn one(self) -> Option<T> {
        match self {
            Zotm::One(x) => Some(x),
            _ => None,
        }
    }

    /// Get the contained value, or a given value, or [`None`].
    ///
    /// If this value is [`Zotm::Zero`], returns `Some(given)`
    ///
    /// If this value is [`Zotm::One`], returns the contained value wrapped in [`Some`].
    ///
    /// If this value is [`Zotm::TooMany`], returns [`None`].
    pub fn one_or(self, given: T) -> Option<T> {
        match self {
            Zotm::Zero => Some(given),
            Zotm::One(x) => Some(x),
            Zotm::TooMany => None,
        }
    }

    /// Get the contained value, or evaluate a closure, or [`None`].
    ///
    /// If this value is [`Zotm::Zero`], calls the given closure and wraps the result in [`Some`].
    ///
    /// If this value is [`Zotm::One`], returns the contained value wrapped in [`Some`].
    ///
    /// If this value is [`Zotm::TooMany`], returns [`None`].
    pub fn one_or_else<F: FnOnce() -> T>(self, f: F) -> Option<T> {
        match self {
            Zotm::Zero => Some(f()),
            Zotm::One(x) => Some(x),
            Zotm::TooMany => None,
        }
    }

    /// Convert from `Zotm<T>` to `T`.
    ///
    /// If this value is [`Zotm::One`], returns the contained value.
    ///
    /// If this value is [`Zotm::Zero`] or [`Zotm::TooMany`], panics.
    pub fn unwrap_one(self) -> T {
        match self {
            Zotm::Zero => panic!("called `Zotm::unwrap_one()` on a `Zotm::Zero` value"),
            Zotm::One(x) => x,
            Zotm::TooMany => panic!("called `Zotm::unwrap_one()` on a `Zotm::TooMany` value"),
        }
    }

    /// Analogous to [`Self::unwrap_one`] but with a custom panic message.
    pub fn expect_one(self, msg: &str) -> T {
        match self {
            Zotm::One(x) => x,
            _ => panic!("{msg}"),
        }
    }

    /// Add a value to this object.
    ///
    /// If this value is [`Zotm::Zero`], then it will become [`Zotm::One`].
    ///
    /// If this value is already `Zotm::One`, all values are dropped and this becomes
    /// [`Zotm::TooMany`].
    ///
    /// If this value is already `Zotm::TooMany`, the given value is dropped and nothing else
    /// happens.
    pub fn accept(&mut self, next_value: T) {
        *self = match self {
            Zotm::Zero => Zotm::One(next_value),
            Zotm::One(_) | Zotm::TooMany => Zotm::TooMany,
        }
    }

    /// Map from `Zotm<T>` to `Zotm<U>` by using a mapping function.
    ///
    /// If this value is [`Zotm::One`], the given function is called on the contained value.
    ///
    /// If this value is [`Zotm::Zero`] or [`Zotm::TooMany`], nothing happens.
    pub fn map_one<U, F: FnOnce(T) -> U>(self, op: F) -> Zotm<U> {
        match self {
            Zotm::Zero => Zotm::Zero,
            Zotm::One(x) => Zotm::One(op(x)),
            Zotm::TooMany => Zotm::TooMany,
        }
    }

    /// Call a function with a reference to the contained value, if applicable.
    ///
    /// If this value is [`Zotm::One`], the given function is called on the contained value.
    ///
    /// If this value is [`Zotm::Zero`] or [`Zotm::TooMany`], nothing happens.
    ///
    /// Returns this object.
    pub fn inspect_one<F: FnOnce(&T)>(self, op: F) -> Zotm<T> {
        if let Zotm::One(ref x) = self {
            op(x);
        }
        self
    }

    /// Convert from `Zotm<T>` to `Zotm<&T>`
    pub fn as_ref(&self) -> Zotm<&T> {
        match self {
            Zotm::Zero => Zotm::Zero,
            Zotm::One(x) => Zotm::One(x),
            Zotm::TooMany => Zotm::TooMany,
        }
    }

    /// Convert from `&mut Zotm<T>` to `Zotm<&mut T>`
    pub fn as_mut(&mut self) -> Zotm<&mut T> {
        match self {
            Zotm::Zero => Zotm::Zero,
            Zotm::One(x) => Zotm::One(x),
            Zotm::TooMany => Zotm::TooMany,
        }
    }

}

impl<T> From<Option<T>> for Zotm<T> {
    fn from(value: Option<T>) -> Self {
        match value {
            None => Zotm::Zero,
            Some(x) => Zotm::One(x),
        }
    }
}

impl<A> FromIterator<A> for Zotm<A> {
    fn from_iter<T: IntoIterator<Item = A>>(iter: T) -> Self {
        let mut iter = iter.into_iter();
        if let Some(first) = iter.next() {
            if let Some(_second) = iter.next() {
                Zotm::TooMany
            } else {
                Zotm::One(first)
            }
        } else {
            Zotm::Zero
        }
    }
}

impl<A> Extend<A> for Zotm<A> {
    fn extend<T: IntoIterator<Item = A>>(&mut self, iter: T) {
        let mut iter = iter.into_iter();
        match self {
            Zotm::Zero => {
                if let Some(first) = iter.next() {
                    if let Some(_second) = iter.next() {
                        *self = Zotm::TooMany
                    } else {
                        *self = Zotm::One(first)
                    }
                }
            }
            Zotm::One(_) => {
                if let Some(_first) = iter.next() {
                    *self = Zotm::TooMany
                }
            }
            Zotm::TooMany => (),
        }
    }
}

impl<T> Zotm<Zotm<T>> {

    /// Converts from `Zotm<Zotm<T>>` to `Zotm<T>`
    ///
    /// # Examples
    ///
    /// ```rust
    /// use zotm::Zotm;
    ///
    /// let x: Zotm<Zotm<u32>> = Zotm::Zero;
    /// assert_eq!(Zotm::Zero, x.flatten());
    ///
    /// let x: Zotm<Zotm<u32>> = Zotm::One(Zotm::Zero);
    /// assert_eq!(Zotm::Zero, x.flatten());
    ///
    /// let x: Zotm<Zotm<u32>> = Zotm::One(Zotm::One(42));
    /// assert_eq!(Zotm::One(42), x.flatten());
    ///
    /// let x: Zotm<Zotm<u32>> = Zotm::One(Zotm::TooMany);
    /// assert_eq!(Zotm::TooMany, x.flatten());
    ///
    /// let x: Zotm<Zotm<u32>> = Zotm::TooMany;
    /// assert_eq!(Zotm::TooMany, x.flatten());
    /// ```
    pub fn flatten(self) -> Zotm<T> {
        match self {
            Zotm::Zero => Zotm::Zero,
            Zotm::One(x) => x,
            Zotm::TooMany => Zotm::TooMany,
        }
    }
}

impl<T> Zotm<Option<T>> {

    /// Converts from `Zotm<Option<T>>` to `Zotm<T>`
    ///
    /// # Examples
    ///
    /// ```rust
    /// use zotm::Zotm;
    ///
    /// let x: Zotm<Option<u32>> = Zotm::Zero;
    /// assert_eq!(Zotm::Zero, x.flatten_option());
    ///
    /// let x: Zotm<Option<u32>> = Zotm::One(None);
    /// assert_eq!(Zotm::Zero, x.flatten_option());
    ///
    /// let x: Zotm<Option<u32>> = Zotm::One(Some(42));
    /// assert_eq!(Zotm::One(42), x.flatten_option());
    ///
    /// let x: Zotm<Option<u32>> = Zotm::TooMany;
    /// assert_eq!(Zotm::TooMany, x.flatten_option());
    /// ```
    ///
    /// Multi-level nesting:
    ///
    /// ```
    /// use zotm::Zotm;
    ///
    /// let x: Zotm<Option<Zotm<u32>>> = Zotm::One(Some(Zotm::One(42)));
    /// assert_eq!(Zotm::One(42), x.flatten_option().flatten());
    /// ```
    pub fn flatten_option(self) -> Zotm<T> {
        match self {
            Zotm::Zero => Zotm::Zero,
            Zotm::One(None) => Zotm::Zero,
            Zotm::One(Some(x)) => Zotm::One(x),
            Zotm::TooMany => Zotm::TooMany,
        }
    }
}

impl<T: Default> Zotm<T> {

    /// Get the contained value, or a default value, or [`None`].
    ///
    /// If this value is [`Zotm::Zero`], returns `Some(T::default())`
    ///
    /// If this value is [`Zotm::One`], returns the contained value wrapped in [`Some`].
    ///
    /// If this value is [`Zotm::TooMany`], returns `None`.
    pub fn one_or_default(self) -> Option<T> {
        match self {
            Zotm::Zero => Some(T::default()),
            Zotm::One(x) => Some(x),
            Zotm::TooMany => None,
        }
    }

    /// Analogous to [`Self::unwrap_one_or_default`] but with a custom panic message.
    pub fn expect_one_or_default(self, msg: &str) -> T {
        match self {
            Zotm::Zero => T::default(),
            Zotm::One(x) => x,
            Zotm::TooMany => panic!("{msg}"),
        }
    }

    /// Convert from `Zotm<T>` to `T`.
    ///
    /// If this value is [`Zotm::Zero`], returns `Some(T::default())`
    ///
    /// If this value is [`Zotm::One`], returns the contained value.
    ///
    /// If this value is [`Zotm::TooMany`], panics.
    pub fn unwrap_one_or_default(self) -> T {
        match self {
            Zotm::Zero => T::default(),
            Zotm::One(x) => x,
            Zotm::TooMany => panic!("called `Zotm::unwrap_one_or_default()` on a `Zotm::TooMany` value"),
        }
    }

}
