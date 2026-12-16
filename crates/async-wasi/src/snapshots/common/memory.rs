use super::{
    error::Errno,
    types::{__wasi_ciovec_t, __wasi_iovec_t, __wasi_size_t},
};
use bytemuck::{AnyBitPattern, NoUninit};
use std::{
    io::{IoSlice, IoSliceMut},
    ops::{Add, Deref, DerefMut, Sub},
};

/// The views of a [Memory] read bytes that a guest picks, and the guest reads the bytes that they
/// write, so they take only types without invalid values or uninitialized bytes. None of these
/// compile:
///
/// ```compile_fail,E0277
/// use async_wasi::snapshots::common::memory::{Memory, WasmPtr};
/// // Only 0 and 1 are bools, and a guest can store any byte.
/// fn flag<M: Memory>(mem: &M, ptr: WasmPtr<bool>) -> bool {
///     *mem.get_data(ptr).unwrap()
/// }
/// ```
///
/// ```compile_fail,E0277
/// use async_wasi::snapshots::common::memory::{Memory, WasmPtr};
/// // A mutable view reads the guest bytes too.
/// fn flags<M: Memory>(mem: &mut M, ptr: WasmPtr<bool>) -> &mut [bool] {
///     mem.mut_slice(ptr, 1).unwrap()
/// }
/// ```
///
/// ```compile_fail,E0277
/// use async_wasi::snapshots::common::memory::{Memory, WasmPtr};
/// // A struct has to derive NoUninit, which checks that it has no padding: padding bytes are
/// // uninitialized, and would carry host bytes to the guest.
/// #[derive(Clone, Copy)]
/// #[repr(C)]
/// struct Padded {
///     a: u8,
///     b: u16,
/// }
/// fn put<M: Memory>(mem: &mut M, ptr: WasmPtr<Padded>) {
///     mem.write_data(ptr, Padded { a: 1, b: 2 }).unwrap();
/// }
/// ```
#[cfg(doctest)]
pub struct ViewsTakePlainOldData;

/// The slices of [get_iovec](Memory::get_iovec) borrow the memory, so it cannot change while they
/// are alive. This does not compile:
///
/// ```compile_fail,E0502
/// use async_wasi::snapshots::common::{
///     memory::{Memory, WasmPtr},
///     types::__wasi_ciovec_t,
/// };
/// fn keep<M: Memory>(mem: &mut M, iovs: WasmPtr<__wasi_ciovec_t>, n: WasmPtr<u32>) -> usize {
///     let bufs = mem.get_iovec(iovs, 1).unwrap();
///     mem.write_data(n, 0).unwrap();
///     bufs.len()
/// }
/// ```
#[cfg(doctest)]
pub struct IovecSlicesBorrowTheMemory;

pub trait Memory {
    /// Returns the `T` at `offset`. A guest can store any bytes there, so every bit pattern has to
    /// be a valid `T`.
    fn get_data<T: AnyBitPattern>(&self, offset: WasmPtr<T>) -> Result<&T, Errno>;

    /// Returns the `len` values of `T` at `offset`, with the bounds of [get_data](Self::get_data).
    fn get_slice<T: AnyBitPattern>(&self, offset: WasmPtr<T>, len: usize) -> Result<&[T], Errno>;

    /// Returns the buffers that the `iovec_len` iovecs at `iovec_ptr` point at, for a write to
    /// send. The slices borrow the memory, so it cannot change while they are alive. More than
    /// 1024 iovecs are INVAL, as in WasmEdge's WASI.
    fn get_iovec(
        &self,
        iovec_ptr: WasmPtr<__wasi_ciovec_t>,
        iovec_len: __wasi_size_t,
    ) -> Result<Vec<IoSlice<'_>>, Errno>;

    /// Returns a mutable reference to the `T` at `offset`. Every bit pattern has to be a valid
    /// `T`, as for [get_data](Self::get_data), and a `T` must not have uninitialized bytes, as
    /// for [write_data](Self::write_data).
    fn mut_data<T: AnyBitPattern + NoUninit>(
        &mut self,
        offset: WasmPtr<T>,
    ) -> Result<&mut T, Errno>;

    /// Returns the `len` values of `T` at `offset` as a mutable slice, with the bounds of
    /// [mut_data](Self::mut_data).
    fn mut_slice<T: AnyBitPattern + NoUninit>(
        &mut self,
        offset: WasmPtr<T>,
        len: usize,
    ) -> Result<&mut [T], Errno>;

    /// Returns the buffers that the `iovec_len` iovecs at `iovec_ptr` point at, for a read to fill.
    /// The slices are mutable, so they must not overlap: return the buffers up to the first one
    /// that overlaps an earlier one. A read into fewer buffers is a short read, which readv may
    /// return as well. More than 1024 iovecs are INVAL, as in WasmEdge's WASI.
    fn mut_iovec(
        &mut self,
        iovec_ptr: WasmPtr<__wasi_iovec_t>,
        iovec_len: __wasi_size_t,
    ) -> Result<Vec<IoSliceMut<'_>>, Errno>;

    /// Writes `data` to the `T` at `offset`. The guest can read every byte of it, so a `T` must not
    /// have uninitialized bytes, such as padding.
    fn write_data<T: NoUninit>(&mut self, offset: WasmPtr<T>, data: T) -> Result<(), Errno>;
}

#[derive(Debug, Clone, Copy)]
pub struct WasmPtr<T: Sized>(pub usize, std::marker::PhantomData<T>);
impl<T: Sized> WasmPtr<T> {
    pub fn is_null(&self) -> bool {
        self.0 == 0
    }
}
impl<T: Sized> From<usize> for WasmPtr<T> {
    fn from(i: usize) -> Self {
        WasmPtr(i, Default::default())
    }
}
impl<T: Sized> From<WasmPtr<T>> for usize {
    fn from(val: WasmPtr<T>) -> Self {
        val.0
    }
}
impl<T: Sized> Add<usize> for WasmPtr<T> {
    type Output = Self;
    fn add(mut self, rhs: usize) -> Self::Output {
        self.0 += rhs * std::mem::size_of::<T>();
        self
    }
}
impl<T: Sized> Sub<usize> for WasmPtr<T> {
    type Output = Self;
    fn sub(mut self, rhs: usize) -> Self::Output {
        self.0 -= rhs * std::mem::size_of::<T>();
        self
    }
}
