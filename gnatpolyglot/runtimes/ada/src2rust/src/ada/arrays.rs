//
//  Copyright (C) 2025-2026, AdaCore
//  SPDX-License-Identifier: Apache-2.0
//

//! Ada array support. Contains the shared `ArrayData` ABI descriptor, the
//! `PolyglotArray<T>` owned wrapper, and the `PolyglotArrayElement` trait binding
//! the per-element-type FFI entry points.

use std::fmt;
use std::marker::PhantomData;
use std::ops::RangeInclusive;
use std::os::raw::{c_int, c_void};

/// The C ABI descriptor every Ada array and string crosses the FFI boundary as:
/// `struct array_data { int begin; int end; void *data; }`. The bounds are
/// Ada-style (1-based, inclusive); `data` points at the element storage. The
/// struct is a plain handle and frees nothing itself — the owning wrapper
/// (`PolyglotArray<T>`, `PolyglotString`) is responsible for the lifecycle.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArrayData {
    pub begin: c_int,
    pub end: c_int,
    pub data: *mut c_void,
}

/// An element type that can be stored in a [`PolyglotArray`]. Each implementation binds the Ada
/// runtime's allocate / free / clone / element-access entry points for that element type. The
/// runtime implements it for the native integer widths below; generated bindings implement it for
/// class element types, wiring the per-type accessor symbols emitted into the proxy.
///
/// This is FFI plumbing, not part of the user-facing surface: client code drives arrays through
/// [`PolyglotArray`]'s inherent methods (`get`/`set`/`new`/...), never these entry points. Hidden
/// from the docs accordingly.
#[doc(hidden)]
pub trait PolyglotArrayElement: Sized {
    /// What reading an element yields: a copy for a scalar element, a non-owning view for a class instance
    /// element (the view borrows the array's storage and must not outlive it).
    type Ref<'a>
    where
        Self: 'a;

    /// Allocate a fresh array with Ada bounds `begin ..= end`.
    ///
    /// # Safety
    /// Calls into the Ada runtime; the returned descriptor owns freshly allocated storage.
    unsafe fn _ada_array_alloc(begin: c_int, end: c_int) -> ArrayData;

    /// Free the storage described by `data`.
    ///
    /// # Safety
    /// `data` must describe a live array allocated by the matching element type.
    unsafe fn _ada_array_free(data: ArrayData);

    /// Allocate a deep copy of the array described by `data`.
    ///
    /// # Safety
    /// `data` must describe a live array allocated by the matching element type.
    unsafe fn _ada_array_clone(data: ArrayData) -> ArrayData;

    /// Read the element at Ada index `index`.
    ///
    /// # Safety
    /// `index` must be within the bounds of `array`.
    unsafe fn _ada_array_get(array: &PolyglotArray<Self>, index: c_int) -> Self::Ref<'_>;

    /// Overwrite the element at Ada index `index` with `value`.
    ///
    /// # Safety
    /// `data` must be live and `index` within `begin ..= end`.
    unsafe fn _ada_array_set(data: ArrayData, index: c_int, value: Self);
}

/// Implemented by generated class types that provide an exclusive view of an array element.
#[doc(hidden)]
pub trait ClassArrayElement: PolyglotArrayElement {
    type Mut<'a>
    where
        Self: 'a;

    /// # Safety
    /// `index` must be in bounds. The caller must grant exclusive access to the
    /// designated element for the lifetime of the returned view.
    unsafe fn _ada_array_get_mut(array: &PolyglotArray<Self>, index: c_int) -> Self::Mut<'_>;
}

/// An owned Ada array that frees its backing storage on drop. Generic over the element type, which
/// supplies the FFI entry points through [`PolyglotArrayElement`]. Indexing uses Ada-style (1-based,
/// arbitrary lower bound) indices, matching the bounds the Ada side chose.
pub struct PolyglotArray<T: PolyglotArrayElement> {
    data: ArrayData,
    // `T` never appears in a concrete field -- the elements live behind the untyped `*mut c_void`
    // in `data`, and `T` only selects which FFI entry points to call. This marker ties `T` to the
    // struct so the compiler accepts the otherwise-unused parameter, and the `PhantomData<T>`
    // flavor (rather than `PhantomData<*const T>`) makes it behave as if it *owns* `T` values:
    // correct for drop-check (Drop frees the elements), variance, and Send/Sync inference.
    _marker: PhantomData<T>,
}

impl<T: PolyglotArrayElement> PolyglotArray<T> {
    /// Take ownership of a raw `array_data` returned by the library.
    ///
    /// # Safety
    /// `data` must describe a live array of `T` whose ownership is being transferred to the
    /// caller; it will be freed when the `PolyglotArray` drops.
    pub unsafe fn from_raw(data: ArrayData) -> PolyglotArray<T> {
        PolyglotArray { data, _marker: PhantomData }
    }

    /// Allocate a new array with Ada bounds `begin ..= end`.
    pub fn new(begin: i32, end: i32) -> PolyglotArray<T> {
        unsafe { PolyglotArray::from_raw(T::_ada_array_alloc(begin, end)) }
    }

    /// The raw `array_data` descriptor to hand to the FFI layer. `Copy`, and non-owning: the
    /// underlying buffer is shared, so a callee can mutate the elements in place.
    pub fn raw(&self) -> ArrayData {
        self.data
    }

    /// The first valid (Ada) index.
    pub fn begin(&self) -> i32 {
        self.data.begin
    }

    /// The last valid (Ada) index.
    pub fn end(&self) -> i32 {
        self.data.end
    }

    /// The number of elements.
    pub fn len(&self) -> i32 {
        self.data.end - self.data.begin + 1
    }

    /// Whether the array has no elements.
    pub fn is_empty(&self) -> bool {
        self.len() <= 0
    }

    /// Read the element at Ada index `index`, or `None` when `index` is outside the array's bounds
    /// (`begin ..= end`). The element is a copy for a scalar element, a non-owning view for a
    /// class element.
    pub fn get(&self, index: i32) -> Option<T::Ref<'_>> {
        if index < self.data.begin || index > self.data.end {
            return None;
        }
        Some(unsafe { T::_ada_array_get(self, index) })
    }

    /// Overwrite the element at Ada index `index`. For a class element the value is copied into
    /// the array and the passed wrapper is consumed (and freed).
    pub fn set(&mut self, index: i32, value: T) {
        unsafe { T::_ada_array_set(self.data, index, value) }
    }

    /// Iterate the elements in Ada index order, yielding for each what [`get`](Self::get) yields:
    /// a copy for a scalar element, a non-owning view for a class element. This is the iterator
    /// backing `for x in &array`.
    pub fn iter(&self) -> Iter<'_, T> {
        Iter { array: self, indices: self.begin()..=self.end() }
    }
}

impl<T: ClassArrayElement> PolyglotArray<T> {
    /// Borrow a class instance for in-place updates, or return `None` outside the Ada bounds.
    pub fn get_mut(&mut self, index: i32) -> Option<T::Mut<'_>> {
        if !(self.begin()..=self.end()).contains(&index) {
            return None;
        }
        // The returned view borrows this array exclusively.
        Some(unsafe { T::_ada_array_get_mut(self, index) })
    }

    /// Borrow each class instance for in-place updates in Ada index order.
    pub fn iter_mut(&mut self) -> IterMut<'_, T> {
        let indices = self.begin()..=self.end();
        IterMut { array: self, indices }
    }
}

impl<T: PolyglotArrayElement> Drop for PolyglotArray<T> {
    fn drop(&mut self) {
        unsafe { T::_ada_array_free(self.data) }
    }
}

impl<T: PolyglotArrayElement> Clone for PolyglotArray<T> {
    fn clone(&self) -> PolyglotArray<T> {
        unsafe { PolyglotArray::from_raw(T::_ada_array_clone(self.data)) }
    }
}

impl<T: PolyglotArrayElement> fmt::Debug for PolyglotArray<T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("PolyglotArray")
            .field("begin", &self.begin())
            .field("end", &self.end())
            .field("len", &self.len())
            .finish()
    }
}

/// Iterator over the elements of a [`PolyglotArray`], created by [`PolyglotArray::iter`] or by
/// `IntoIterator` on a `&PolyglotArray`. Yields `T::Ref<'a>` (a copy for a scalar element, a non-owning
/// view for a class element) walking the Ada bounds inclusively.
pub struct Iter<'a, T: PolyglotArrayElement> {
    array: &'a PolyglotArray<T>,
    indices: RangeInclusive<i32>,
}

impl<'a, T: PolyglotArrayElement> Iterator for Iter<'a, T> {
    type Item = T::Ref<'a>;

    fn next(&mut self) -> Option<Self::Item> {
        let index = self.indices.next()?;
        Some(unsafe { T::_ada_array_get(self.array, index) })
    }

    fn size_hint(&self) -> (usize, Option<usize>) {
        self.indices.size_hint()
    }
}

impl<'a, T: PolyglotArrayElement> DoubleEndedIterator for Iter<'a, T> {
    fn next_back(&mut self) -> Option<Self::Item> {
        let index = self.indices.next_back()?;
        Some(unsafe { T::_ada_array_get(self.array, index) })
    }
}

impl<'a, T: PolyglotArrayElement> ExactSizeIterator for Iter<'a, T> {}

impl<'a, T: PolyglotArrayElement> IntoIterator for &'a PolyglotArray<T> {
    type Item = T::Ref<'a>;
    type IntoIter = Iter<'a, T>;

    fn into_iter(self) -> Iter<'a, T> {
        self.iter()
    }
}

/// Exclusive class views yielded by [`PolyglotArray::iter_mut`]. The range hands out each
/// index once, even when calls to `next` and `next_back` are interleaved. Views of distinct
/// elements may therefore remain live together for the duration of the array borrow.
pub struct IterMut<'a, T: ClassArrayElement> {
    // Construction requires an exclusive borrow. Only the descriptor is read here.
    array: &'a PolyglotArray<T>,
    indices: RangeInclusive<i32>,
}

impl<'a, T: ClassArrayElement> Iterator for IterMut<'a, T> {
    type Item = T::Mut<'a>;

    fn next(&mut self) -> Option<Self::Item> {
        let index = self.indices.next()?;
        Some(unsafe { T::_ada_array_get_mut(self.array, index) })
    }

    fn size_hint(&self) -> (usize, Option<usize>) {
        self.indices.size_hint()
    }
}

impl<T: ClassArrayElement> DoubleEndedIterator for IterMut<'_, T> {
    fn next_back(&mut self) -> Option<Self::Item> {
        let index = self.indices.next_back()?;
        Some(unsafe { T::_ada_array_get_mut(self.array, index) })
    }
}

impl<T: ClassArrayElement> ExactSizeIterator for IterMut<'_, T> {}

impl<'a, T: ClassArrayElement> IntoIterator for &'a mut PolyglotArray<T> {
    type Item = T::Mut<'a>;
    type IntoIter = IterMut<'a, T>;

    fn into_iter(self) -> Self::IntoIter {
        self.iter_mut()
    }
}

// Bind the fixed entry points the Ada runtime exports for native scalar arrays. The symbol suffix
// is the Ada type name (short_short = 8-bit int, short = 16-bit int, ..., float = 32-bit float,
// double = 64-bit float). Reads borrow the element pointer the getter returns; writes go through
// the setter, the same entry points the class element implementations (arrays.jte) and the other backends
// use. The extern declarations are function-local so each element type keeps its own correctly
// typed signatures.
macro_rules! impl_native_array_element {
    ($elem:ty, $alloc:ident, $free:ident, $clone:ident, $get:ident, $set:ident) => {
        impl PolyglotArrayElement for $elem {
            type Ref<'a> = $elem;

            unsafe fn _ada_array_alloc(begin: c_int, end: c_int) -> ArrayData {
                extern "C" {
                    fn $alloc(begin: c_int, end: c_int) -> ArrayData;
                }
                $alloc(begin, end)
            }

            unsafe fn _ada_array_free(data: ArrayData) {
                extern "C" {
                    fn $free(data: ArrayData);
                }
                $free(data)
            }

            unsafe fn _ada_array_clone(data: ArrayData) -> ArrayData {
                extern "C" {
                    fn $clone(data: ArrayData) -> ArrayData;
                }
                $clone(data)
            }

            unsafe fn _ada_array_get(array: &PolyglotArray<Self>, index: c_int) -> $elem {
                extern "C" {
                    fn $get(data: ArrayData, index: c_int) -> *mut $elem;
                }
                *$get(array.data, index)
            }

            unsafe fn _ada_array_set(data: ArrayData, index: c_int, value: $elem) {
                extern "C" {
                    fn $set(data: ArrayData, index: c_int, value: $elem);
                }
                $set(data, index, value)
            }
        }
    };
}

impl_native_array_element!(
    i8,
    gnatpolyglot__ada__arrays__native__short_short_array_alloc,
    gnatpolyglot__ada__arrays__native__short_short_array_free,
    gnatpolyglot__ada__arrays__native__short_short_array_clone,
    gnatpolyglot__ada__arrays__native__short_short_array_get,
    gnatpolyglot__ada__arrays__native__short_short_array_set
);
impl_native_array_element!(
    u8,
    gnatpolyglot__ada__arrays__native__unsigned_short_short_array_alloc,
    gnatpolyglot__ada__arrays__native__unsigned_short_short_array_free,
    gnatpolyglot__ada__arrays__native__unsigned_short_short_array_clone,
    gnatpolyglot__ada__arrays__native__unsigned_short_short_array_get,
    gnatpolyglot__ada__arrays__native__unsigned_short_short_array_set
);
impl_native_array_element!(
    i16,
    gnatpolyglot__ada__arrays__native__short_array_alloc,
    gnatpolyglot__ada__arrays__native__short_array_free,
    gnatpolyglot__ada__arrays__native__short_array_clone,
    gnatpolyglot__ada__arrays__native__short_array_get,
    gnatpolyglot__ada__arrays__native__short_array_set
);
impl_native_array_element!(
    u16,
    gnatpolyglot__ada__arrays__native__unsigned_short_array_alloc,
    gnatpolyglot__ada__arrays__native__unsigned_short_array_free,
    gnatpolyglot__ada__arrays__native__unsigned_short_array_clone,
    gnatpolyglot__ada__arrays__native__unsigned_short_array_get,
    gnatpolyglot__ada__arrays__native__unsigned_short_array_set
);
impl_native_array_element!(
    i32,
    gnatpolyglot__ada__arrays__native__int_array_alloc,
    gnatpolyglot__ada__arrays__native__int_array_free,
    gnatpolyglot__ada__arrays__native__int_array_clone,
    gnatpolyglot__ada__arrays__native__int_array_get,
    gnatpolyglot__ada__arrays__native__int_array_set
);
impl_native_array_element!(
    u32,
    gnatpolyglot__ada__arrays__native__unsigned_int_array_alloc,
    gnatpolyglot__ada__arrays__native__unsigned_int_array_free,
    gnatpolyglot__ada__arrays__native__unsigned_int_array_clone,
    gnatpolyglot__ada__arrays__native__unsigned_int_array_get,
    gnatpolyglot__ada__arrays__native__unsigned_int_array_set
);
impl_native_array_element!(
    i64,
    gnatpolyglot__ada__arrays__native__long_array_alloc,
    gnatpolyglot__ada__arrays__native__long_array_free,
    gnatpolyglot__ada__arrays__native__long_array_clone,
    gnatpolyglot__ada__arrays__native__long_array_get,
    gnatpolyglot__ada__arrays__native__long_array_set
);
impl_native_array_element!(
    u64,
    gnatpolyglot__ada__arrays__native__unsigned_long_array_alloc,
    gnatpolyglot__ada__arrays__native__unsigned_long_array_free,
    gnatpolyglot__ada__arrays__native__unsigned_long_array_clone,
    gnatpolyglot__ada__arrays__native__unsigned_long_array_get,
    gnatpolyglot__ada__arrays__native__unsigned_long_array_set
);
impl_native_array_element!(
    f32,
    gnatpolyglot__ada__arrays__native__float_array_alloc,
    gnatpolyglot__ada__arrays__native__float_array_free,
    gnatpolyglot__ada__arrays__native__float_array_clone,
    gnatpolyglot__ada__arrays__native__float_array_get,
    gnatpolyglot__ada__arrays__native__float_array_set
);
impl_native_array_element!(
    f64,
    gnatpolyglot__ada__arrays__native__double_array_alloc,
    gnatpolyglot__ada__arrays__native__double_array_free,
    gnatpolyglot__ada__arrays__native__double_array_clone,
    gnatpolyglot__ada__arrays__native__double_array_get,
    gnatpolyglot__ada__arrays__native__double_array_set
);

// A boolean element cannot go through the macro: the Ada runtime stores it as a 0/1 byte, and
// reading an arbitrary byte as a Rust `bool` (whose only valid bit patterns are 0 and 1) would be
// undefined behavior. So the getter reads the byte and converts it to a `bool`, and the setter
// passes the value back as a `u8` (the `char`-sized boolean ABI the runtime exports).
impl PolyglotArrayElement for bool {
    type Ref<'a> = bool;

    unsafe fn _ada_array_alloc(begin: c_int, end: c_int) -> ArrayData {
        extern "C" {
            fn gnatpolyglot__ada__arrays__native__boolean_array_alloc(
                begin: c_int,
                end: c_int,
            ) -> ArrayData;
        }
        gnatpolyglot__ada__arrays__native__boolean_array_alloc(begin, end)
    }

    unsafe fn _ada_array_free(data: ArrayData) {
        extern "C" {
            fn gnatpolyglot__ada__arrays__native__boolean_array_free(data: ArrayData);
        }
        gnatpolyglot__ada__arrays__native__boolean_array_free(data)
    }

    unsafe fn _ada_array_clone(data: ArrayData) -> ArrayData {
        extern "C" {
            fn gnatpolyglot__ada__arrays__native__boolean_array_clone(data: ArrayData)
                -> ArrayData;
        }
        gnatpolyglot__ada__arrays__native__boolean_array_clone(data)
    }

    unsafe fn _ada_array_get(array: &PolyglotArray<Self>, index: c_int) -> bool {
        extern "C" {
            fn gnatpolyglot__ada__arrays__native__boolean_array_get(
                data: ArrayData,
                index: c_int,
            ) -> *mut u8;
        }
        *gnatpolyglot__ada__arrays__native__boolean_array_get(array.data, index) != 0
    }

    unsafe fn _ada_array_set(data: ArrayData, index: c_int, value: bool) {
        extern "C" {
            fn gnatpolyglot__ada__arrays__native__boolean_array_set(
                data: ArrayData,
                index: c_int,
                value: u8,
            );
        }
        gnatpolyglot__ada__arrays__native__boolean_array_set(data, index, value as u8);
    }
}
