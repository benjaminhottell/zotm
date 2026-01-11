//! The [`Zotm`] type has three possible states:
//!
//! * [`Zotm::Zero`] represents the absence of any values, like [`Option::None`].
//! * [`Zotm::One`] represents the presence of exactly one value, like [`Option::Some`].
//! * [`Zotm::TooMany`] represents the presence of two or more values.
//!
//! This is intended for situations where only one value is expected, but it is theoretically
//! possible that any number of values may appear as an error condition or an edge case.
//!
//! Note that all values are discarded in the `TooMany` case. `Zotm` was designed with the
//! assumption that the user does not need to know how many values were encountered or what those
//! values were.
//!
//! Example use cases:
//!
//! - Parsing a file where a certain field should be specified exactly once, but we want error
//!   messages for cases where the field is missing or specified more than once.
//! - Detecting ambiguous configuration values, where a value should be provided zero times (to
//!   imply the default) or one time (to override the default), but no more times.
//! - A slightly less verbose `Result<Option<_>, _>` or `Option<Result<_, _>>`
//!
//! Example:
//!
//! Suppose we are reading a file where someone accidentally wrote `Author:` instead of `Title:`
//!
//! ```
//! use zotm::Zotm;
//!
//! let mut version: Zotm<&str> = Zotm::Zero;
//! let mut author: Zotm<&str> = Zotm::Zero;
//! let mut title: Zotm<&str> = Zotm::Zero;
//!
//! let lines = vec![
//!     "Author: Example Person",
//!     "Author: My book (oops, I wrote Author:, not Title:)",
//!     "Version: 123",
//! ];
//!
//! for line in lines.iter() {
//!     if line.starts_with("Version:") {
//!         version.accept(line);
//!     }
//!     if line.starts_with("Author:") {
//!         author.accept(line);
//!     }
//!     if line.starts_with("Title:") {
//!         title.accept(line);
//!     }
//! }
//!
//! match version {
//!     Zotm::Zero => eprintln!("Version not specified"),
//!     Zotm::TooMany => eprintln!("Version specified multiple times"),
//!     Zotm::One(x) => eprintln!("Version specified properly: {x}"),
//! }
//!
//! assert!(version.is_one());
//! assert!(author.is_too_many());
//! assert!(title.is_zero());
//! ```
//!
//!
//! # Iteration
//!
//! Iteration is not supported directly because the [`Zotm::TooMany`] value does not actually
//! contain any items, which could cause confusion.
//!
//! However, it is easy to convert a [`Zotm`] into a [std::option::Option] with the [`Zotm::one`]
//! method, which can be iterated over.
//!
//! Therefore, iteration is indirectly supported.
//!
//! ```
//! use zotm::Zotm;
//!
//! let x: Zotm<u32> = Zotm::Zero;
//! let values: Vec<u32> = x.one().into_iter().collect();
//! assert_eq!(Vec::<u32>::new(), values);
//!
//! let x: Zotm<u32> = Zotm::One(42);
//! let values: Vec<u32> = x.one().into_iter().collect();
//! assert_eq!(vec![42], values);
//!
//! let x: Zotm<u32> = Zotm::TooMany;
//! let values: Vec<u32> = x.one().into_iter().collect();
//! assert_eq!(Vec::<u32>::new(), values);
//! ```
//!
//!
//! # Creation
//!
//! ## Directly
//!
//! ```
//! use zotm::Zotm;
//!
//! let x: Zotm<u32> = Zotm::Zero;
//! assert!(x.is_zero());
//!
//! let x: Zotm<u32> = Zotm::One(123);
//! assert_eq!(Zotm::One(123), x);
//!
//! let x: Zotm<u32> = Zotm::TooMany;
//! assert!(x.is_too_many());
//! ```
//!
//! ## From an optional value
//!
//! ```
//! use zotm::Zotm;
//!
//! let value: Option<u32> = None;
//! let x: Zotm<u32> = value.into();
//! assert!(x.is_zero());
//!
//! let value: Option<u32> = Some(123);
//! let x: Zotm<u32> = value.into();
//! assert_eq!(Zotm::One(123), x);
//! ```
//!
//! ## From an iterator
//!
//! [`FromIterator`] is implemented. At most only two values will be pulled from the iterator. This
//! optimization means that a Zotm can be constructed from an infinite (or arbitrarily large) data
//! source without getting stuck in a loop.
//!
//! ```
//! use zotm::Zotm;
//!
//! let values: Vec<u32> = vec![];
//! let value: Zotm<u32> = values.into_iter().collect();
//! assert!(value.is_zero());
//!
//! let values: Vec<u32> = vec![1];
//! let value: Zotm<u32> = values.into_iter().collect();
//! assert_eq!(Zotm::One(1), value);
//!
//! let values = std::iter::repeat(1);
//! let value: Zotm<u32> = values.into_iter().collect();
//! assert!(value.is_too_many());
//! ```
//!
//! ## From default
//!
//! A [`Default`] implementation is provided that always returns [`Zotm::Zero`]. This is to provide
//! symmetry with [`Option`].
//!
//! ```
//! use zotm::Zotm;
//!
//! let x = Zotm::<u32>::default();
//! assert_eq!(Zotm::Zero, x);
//!
//! let y = Option::<u32>::default();
//! assert_eq!(None, y);
//! ```
//!
//!
//! # Mutation
//!
//! Values can be added to a [`Zotm`] using [`Zotm::accept`] or [`Zotm::extend`].
//!
//! Adding a value to a [`Zotm::Zero`] will cause it to turn into a [`Zotm::One`].
//!
//! Likewise, adding a value to a `Zotm::One` will cause it to turn into a `Zotm::TooMany`.
//!
//! Adding values to a `Zotm::TooMany` does nothing.
//!
//! `Zotm::extend` is implemented in terms of repeated calls to `Zotm::accept`. This means that at
//! most only two elements will be pulled from the given iterator.
//!
//! ```
//! use zotm::Zotm;
//!
//! let mut x: Zotm<u32> = Zotm::Zero;
//!
//! x.accept(1);
//! assert_eq!(Zotm::One(1), x);
//!
//! x.accept(2);
//! assert_eq!(Zotm::TooMany, x);
//!
//! let mut x: Zotm<u32> = Zotm::Zero;
//! x.extend(vec![]);
//! assert_eq!(Zotm::Zero, x);
//!
//! let mut x: Zotm<u32> = Zotm::Zero;
//! x.extend(vec![1]);
//! assert_eq!(Zotm::One(1), x);
//!
//! let mut x: Zotm<u32> = Zotm::One(1);
//! x.extend(vec![2]);
//! assert_eq!(Zotm::TooMany, x);
//!
//! let mut x: Zotm<u32> = Zotm::Zero;
//! x.extend(vec![1, 2]);
//! assert_eq!(Zotm::TooMany, x);
//! ```


#[doc = include_str!("../README.md")]
#[cfg(doctest)]
pub struct ReadmeDoctests;

mod zotm;

pub use zotm::Zotm;
