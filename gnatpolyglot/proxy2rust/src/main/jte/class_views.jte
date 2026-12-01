<%--
Copyright (C) 2026, AdaCore
SPDX-License-Identifier: GPL-3.0-or-later
Shared and mutable class views and per-class method forwarding.
--%>
@import com.adacore.gnatpolyglot.proxy.ClassDecl
@import com.adacore.gnatpolyglot.proxy2rust.RustAPI
@import java.util.List

@param RustAPI api
@param List<ClassDecl> classes

use gnatpolyglot_runtime::ada::classes::{ClassInOut, ClassMut};
use std::marker::PhantomData;
use std::mem::ManuallyDrop;

/// Shared access to a class instance whose storage belongs to another object.
/// Class field getters preserve the original owner's borrow, so their results can
/// outlive this view. The owner must stay alive and shared for the duration of use.
pub struct ClassView<'a, T> {
    pub(crate) element: ManuallyDrop<T>,
    pub(crate) _borrow: PhantomData<&'a T>,
}

impl<'a, T> ClassView<'a, T> {
    /// Wrap a generated class instance handle for the duration of its owner's borrow.
    #[doc(hidden)]
    pub fn new<Owner>(_owner: &'a Owner, element: T) -> Self {
        Self {
            element: ManuallyDrop::new(element),
            _borrow: PhantomData,
        }
    }
}

impl<T> std::ops::Deref for ClassView<'_, T> {
    type Target = T;

    fn deref(&self) -> &T {
        &self.element
    }
}

/// Exclusive access to a class instance borrowed from an Ada object.
/// Nested field views reborrow this view and must not outlive it.
pub struct ClassViewMut<'a, T> {
    pub(crate) element: ManuallyDrop<T>,
    pub(crate) _borrow: PhantomData<&'a mut T>,
}

// Shared methods can use Deref. Mutable methods forward through the private handle.
// Exposing &mut T would let callers replace the handle and take ownership of a borrowed class instance.
impl<T> std::ops::Deref for ClassViewMut<'_, T> {
    type Target = T;

    fn deref(&self) -> &T {
        &self.element
    }
}

impl<T, R: ClassInOut<T>> ClassInOut<T> for ClassViewMut<'_, R> {
    fn borrow_class(&mut self) -> ClassMut<'_, T> {
        ClassInOut::borrow_class(&mut *self.element)
    }
}

@for (var classDecl : classes)
!{var elementPath = api.rustTypePath(classDecl.name);}
!{var members = api.classViewMembers(classDecl);}
impl<'a> ClassView<'a, ${elementPath}> {
@for (var getter : members.methods())
@if (api.isClassGetter(getter) && getter.type.parameters.get(0).type.isConst())
    pub fn ${api.rustFunctionName(getter)}(&self)${api.classViewReturnTypeSuffix(getter, "'a")} {
        let child = ${api.rustTypePath(getter.role.type.getName())}::${api.rustFunctionName(getter)}(&self.element);
        // Embedded fields share the original owner's Ada storage. Transfer the handle
        // while preserving that owner's borrow, independently of this view's lifetime.
        ClassView { element: child.element, _borrow: PhantomData }
    }

@endif
@endfor
}

impl ClassViewMut<'_, ${elementPath}> {
@for (var method : members.methods())
@if (!method.type.parameters.get(0).type.isConst())
    pub fn ${api.rustFunctionName(method)}(${api.methodSignatureParams(method)})${api.rustReturnTypeSuffix(method)} {
        ${api.rustTypePath(method.role.type.getName())}::${api.rustFunctionName(method)}(&mut self.element${method.type.parameters.size() > 1 ? ", " + api.methodArgumentNames(method) : ""})
    }

@endif
@endfor
@for (var getter : members.mutAccessorGetters())
    pub fn ${api.rustMutAccessorName(getter)}(&mut self)${api.mutAccessorReturnTypeSuffix(getter)} {
        ${api.rustTypePath(getter.role.type.getName())}::${api.rustMutAccessorName(getter)}(&mut self.element)
    }

@endfor
}

@endfor
