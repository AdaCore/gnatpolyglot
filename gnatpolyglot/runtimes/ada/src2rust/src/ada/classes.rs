//
//  Copyright (C) 2026, AdaCore
//  SPDX-License-Identifier: Apache-2.0
//

//! Support for borrowing class instances across Ada calls.

/// An exclusive class instance borrow. The binding reads the handle through [`AsRef`] for the Ada call.
pub struct ClassMut<'a, T>(&'a mut T);

impl<'a, T> From<&'a mut T> for ClassMut<'a, T> {
    fn from(instance: &'a mut T) -> Self {
        Self(instance)
    }
}

impl<T> AsRef<T> for ClassMut<'_, T> {
    fn as_ref(&self) -> &T {
        self.0
    }
}

/// A class instance that can be borrowed for an Ada `in out` parameter.
/// Generated bindings implement this for owned class instances and exclusive class views.
pub trait ClassInOut<T> {
    /// Reborrow the class instance for the duration of a call. A wrapper can convert an `&mut T`
    /// with `into()` or delegate to the class instance it wraps.
    fn borrow_class(&mut self) -> ClassMut<'_, T>;
}

// Preserve mutable deref coercions, including a tagged child passed as its parent.
impl<T, R: std::ops::DerefMut> ClassInOut<T> for R
where
    R::Target: ClassInOut<T>,
{
    fn borrow_class(&mut self) -> ClassMut<'_, T> {
        ClassInOut::borrow_class(self.deref_mut())
    }
}
