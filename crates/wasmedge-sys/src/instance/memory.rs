//! Defines WasmEdge Memory and MemType structs.
//!
//! A WasmEdge `Memory` defines a linear memory as described by `MemType`.
//! `MemType` specifies the limits on the size of a memory by a range. The start of
//! the limit range specifies min size (initial size) of that memory, while the end
//! restricts the size to which the memory can grow later.

use crate::{ffi, types::WasmEdgeLimit, utils::check, WasmEdgeResult};
use bytemuck::{AnyBitPattern, NoUninit};
use wasmedge_types::error::{CoreError, CoreExecutionError, MemError, WasmEdgeError};

/// The size of a WebAssembly page in bytes.
const PAGE_SIZE: u64 = 65536;

/// Defines a WebAssembly memory instance, which is a linear memory described by its [type](wasmedge_types::MemoryType). Each memory instance consists of a vector of bytes and an optional maximum size, and its size is a multiple of the WebAssembly page size (*64KiB* of each page).
#[derive(Debug)]
pub struct Memory {
    pub(crate) inner: InnerMemory,
}
impl Memory {
    /// Create a new [Memory] to be associated with the given capacity limit.
    ///
    /// # Arguments
    ///
    /// * `ty` - The type of the new [Memory] instance.
    ///
    /// # Errors
    ///
    /// * If fail to create the memory instance, then [WasmEdgeError::Mem(MemError::Create)](wasmedge_types::error::MemError) is returned.
    ///
    pub fn create(ty: &wasmedge_types::MemoryType) -> WasmEdgeResult<Self> {
        let ty: MemType = ty.into();
        let ctx = unsafe { ffi::WasmEdge_MemoryInstanceCreate(ty.inner.0 as *const _) };

        match ctx.is_null() {
            true => Err(Box::new(WasmEdgeError::Mem(MemError::Create))),
            false => Ok(Memory {
                inner: InnerMemory(ctx),
            }),
        }
    }

    /// Creates a new [Memory] that never holds more than the given number of pages.
    ///
    /// The memory grows up to the limit or the maximum size of the type, whichever is smaller. If the
    /// minimum size of the type is larger than the limit, the memory gets the limit as its size.
    ///
    /// # Arguments
    ///
    /// * `ty` - The type of the new [Memory] instance.
    ///
    /// * `limit` - The maximum number of pages.
    ///
    /// # Errors
    ///
    /// * If fail to create the memory instance, then [WasmEdgeError::Mem(MemError::Create)](wasmedge_types::error::MemError) is returned.
    ///
    pub fn create_with_page_limit(
        ty: &wasmedge_types::MemoryType,
        limit: u64,
    ) -> WasmEdgeResult<Self> {
        let ty: MemType = ty.into();
        let ctx = unsafe {
            ffi::WasmEdge_MemoryInstanceCreateWithPageLimit(ty.inner.0 as *const _, limit)
        };

        match ctx.is_null() {
            true => Err(Box::new(WasmEdgeError::Mem(MemError::Create))),
            false => Ok(Memory {
                inner: InnerMemory(ctx),
            }),
        }
    }

    /// Returns the type of the [Memory].
    ///
    /// # Errors
    ///
    /// If fail to get the type from the [Memory], then an error is returned.
    ///
    pub fn ty(&self) -> WasmEdgeResult<wasmedge_types::MemoryType> {
        let ty_ctx = unsafe { ffi::WasmEdge_MemoryInstanceGetMemoryType(self.inner.0) };
        match ty_ctx.is_null() {
            true => Err(Box::new(WasmEdgeError::Mem(MemError::Type))),
            false => {
                let ty = std::mem::ManuallyDrop::new(MemType {
                    inner: InnerMemType(ty_ctx as *mut _),
                });
                Ok((&*ty).into())
            }
        }
    }

    /// Copies the data from the [Memory] to the output buffer.
    ///
    /// # Arguments
    ///
    /// * `offset` - The data start offset in the [Memory].
    ///
    /// * `len` - The requested data length.
    ///
    /// # Errors
    ///
    /// If the `offset + len` is larger than the data size in the [Memory], then an error is returned.
    ///
    pub fn get_data(&self, offset: u64, len: u64) -> WasmEdgeResult<Vec<u8>> {
        // Check the range as the C API does before allocating a buffer of its length.
        let size = self.size().saturating_mul(PAGE_SIZE);
        let in_bounds = offset.checked_add(len).is_some_and(|end| end <= size);
        let capacity = usize::try_from(len)
            .ok()
            .filter(|_| in_bounds)
            .ok_or_else(|| {
                Box::new(WasmEdgeError::Core(CoreError::Execution(
                    CoreExecutionError::MemoryOutOfBounds,
                )))
            })?;
        let mut data = Vec::with_capacity(capacity);
        unsafe {
            check(ffi::WasmEdge_MemoryInstanceGetData(
                self.inner.0,
                data.as_mut_ptr(),
                offset,
                len,
            ))?;
            data.set_len(capacity);
        }

        Ok(data)
    }

    /// Copies the data from the given input buffer into the [Memory].
    ///
    /// # Arguments
    ///
    /// * `data` - The data buffer to copy.
    ///
    /// * `offset` - The data start offset in the [Memory].
    ///
    /// # Errors
    ///
    /// If the sum of the `offset` and the data length is larger than the size of the [Memory],
    /// then an error is returned.
    ///
    pub fn set_data(&mut self, data: impl AsRef<[u8]>, offset: u64) -> WasmEdgeResult<()> {
        let data = data.as_ref();
        // A slice holds at most isize::MAX bytes, which fits u64.
        let len = data.len() as u64;
        unsafe {
            check(ffi::WasmEdge_MemoryInstanceSetData(
                self.inner.0,
                data.as_ptr(),
                offset,
                len,
            ))
        }
    }

    /// Returns the const data pointer to the [Memory].
    ///
    /// # Arguments
    ///
    /// * `offset` - The data start offset in the [Memory].
    ///
    /// * `len` - The requested data length. If the size of `offset` + `len` is larger than the data size in the [Memory]
    ///
    ///
    /// # Errors
    ///
    /// If fail to get the data pointer, then an error is returned.
    ///
    /// # Safety
    ///
    /// The lifetime of the returned pointer must not exceed that of the object itself.
    ///
    pub unsafe fn data_pointer(&self, offset: u64, len: u64) -> WasmEdgeResult<*const u8> {
        let ptr = unsafe { ffi::WasmEdge_MemoryInstanceGetPointerConst(self.inner.0, offset, len) };
        match ptr.is_null() {
            true => Err(Box::new(WasmEdgeError::Mem(MemError::ConstPtr))),
            false => Ok(ptr),
        }
    }

    /// Returns the data pointer to the [Memory].
    ///
    /// # Arguments
    ///
    /// * `offset` - The data start offset in the [Memory].
    ///
    /// * `len` - The requested data length. If the size of `offset` + `len` is larger than the data size in the [Memory]
    ///
    /// # Errors
    ///
    /// If fail to get the data pointer, then an error is returned.
    ///
    /// # Safety
    ///
    /// The lifetime of the returned pointer must not exceed that of the object itself.
    ///
    pub unsafe fn data_pointer_mut(&mut self, offset: u64, len: u64) -> WasmEdgeResult<*mut u8> {
        let ptr = unsafe { ffi::WasmEdge_MemoryInstanceGetPointer(self.inner.0, offset, len) };
        match ptr.is_null() {
            true => Err(Box::new(WasmEdgeError::Mem(MemError::MutPtr))),
            false => Ok(ptr),
        }
    }

    /// Returns the size, in WebAssembly pages (64 KiB of each page), of this wasm memory.
    pub fn size(&self) -> u64 {
        unsafe { ffi::WasmEdge_MemoryInstanceGetPageSize(self.inner.0) }
    }

    /// Grows this WebAssembly memory by `count` pages.
    ///
    /// # Arguments
    ///
    /// * `count` - The page counts to be extended to the [Memory].
    ///
    /// # Errors
    ///
    /// If fail to grow the page count, then an error is returned.
    ///
    pub fn grow(&mut self, count: u64) -> WasmEdgeResult<()> {
        unsafe { check(ffi::WasmEdge_MemoryInstanceGrowPage(self.inner.0, count)) }
    }

    /// # Safety
    ///
    /// Provides a raw pointer to the inner memory context.
    /// The lifetime of the returned pointer must not exceed that of the object itself.
    pub unsafe fn as_ptr(&self) -> *const ffi::WasmEdge_MemoryInstanceContext {
        self.inner.0
    }
}
impl Drop for Memory {
    fn drop(&mut self) {
        unsafe { ffi::WasmEdge_MemoryInstanceDelete(self.inner.0) };
    }
}

/// Returns the offset and the byte length of `len` values of `T` at `offset`, as the C API takes
/// them, or `None` if they do not fit. The C API checks this range against the memory, so a view
/// built from a truncated length would reach past it.
pub(crate) fn view_range<T: Sized>(offset: usize, len: usize) -> Option<(u64, u64)> {
    let bytes = std::mem::size_of::<T>().checked_mul(len)?;
    Some((u64::try_from(offset).ok()?, u64::try_from(bytes).ok()?))
}

/// Returns `ptr` as a pointer to `T`, or `None` if it is not aligned for `T`, as a reference to a
/// `T` has to be. A guest picks the offset of a view, and WASM does not need it to be aligned.
pub(crate) fn aligned<T>(ptr: *const u8) -> Option<*const T> {
    let ptr = ptr.cast::<T>();
    // An alignment is a power of two. pointer::is_aligned needs Rust 1.79.
    (ptr as usize & (std::mem::align_of::<T>() - 1) == 0).then_some(ptr)
}

/// The typed views of a memory read and write bytes that a guest controls, so they take only
/// types without invalid values or uninitialized bytes. None of these compile:
///
/// ```compile_fail,E0277
/// // Only 0 and 1 are bools, and a guest can store any byte.
/// fn flag(memory: &wasmedge_sys::Memory) -> Option<bool> {
///     memory.get_ref::<bool>(0).copied()
/// }
/// ```
///
/// ```compile_fail,E0277
/// // A reference made of guest bytes could point anywhere in the host.
/// fn name(memory: &wasmedge_sys::Memory) -> Option<&'static str> {
///     memory.get_ref::<&'static str>(0).copied()
/// }
/// ```
///
/// ```compile_fail,E0277
/// // A mutable view reads the guest bytes too.
/// fn flags(memory: &mut wasmedge_sys::Memory) -> Option<&mut [bool]> {
///     memory.mut_slice::<bool>(0, 1)
/// }
/// ```
///
/// ```compile_fail,E0277
/// // A struct has to derive NoUninit, which checks that it has no padding: padding bytes are
/// // uninitialized, and would carry host bytes to the guest.
/// #[derive(Clone, Copy)]
/// #[repr(C)]
/// struct Padded {
///     a: u8,
///     b: u16,
/// }
/// fn put(memory: &mut wasmedge_sys::Memory) -> Option<()> {
///     memory.write(0, Padded { a: 1, b: 2 })
/// }
/// ```
#[cfg(doctest)]
pub struct TypedViewsTakePlainOldData;

/// A mutable view borrows the memory mutably, so no other view of its bytes can be alive at the
/// same time. This does not compile:
///
/// ```compile_fail,E0502
/// fn copy_first(memory: &mut wasmedge_sys::Memory) {
///     let shared = memory.slice::<u8>(0, 1).unwrap();
///     let unique = memory.mut_slice::<u8>(0, 1).unwrap();
///     unique[0] = shared[0];
/// }
/// ```
#[cfg(doctest)]
pub struct MutableViewsBorrowTheMemory;

impl Memory {
    /// Returns a reference to the `T` at `offset`, or `None` if it does not fit in the memory or
    /// is not aligned for `T`.
    ///
    /// A guest can store any bytes there, so every bit pattern has to be a valid `T`, as
    /// [AnyBitPattern] promises. Integers and floats are, and so is a `#[repr(C)]` struct of them
    /// that derives [Pod](bytemuck::Pod) or [AnyBitPattern].
    pub fn get_ref<T: AnyBitPattern>(&self, offset: usize) -> Option<&T> {
        let (offset, bytes) = view_range::<T>(offset, 1)?;
        unsafe {
            let ptr = aligned::<T>(self.data_pointer(offset, bytes).ok()?)?;
            ptr.as_ref()
        }
    }

    /// Returns the `len` values of `T` at `offset`, or `None` if they do not fit in the memory or
    /// are not aligned for `T`.
    ///
    /// Every bit pattern has to be a valid `T`, as for [get_ref](Self::get_ref).
    pub fn slice<T: AnyBitPattern>(&self, offset: usize, len: usize) -> Option<&[T]> {
        let (offset, bytes) = view_range::<T>(offset, len)?;
        unsafe {
            let ptr = aligned::<T>(self.data_pointer(offset, bytes).ok()?)?;
            Some(std::slice::from_raw_parts(ptr, len))
        }
    }

    /// Returns a mutable reference to the `T` at `offset`, or `None` if it does not fit in the
    /// memory or is not aligned for `T`.
    ///
    /// Every bit pattern has to be a valid `T`, as for [get_ref](Self::get_ref), and a `T` must
    /// not have uninitialized bytes, as for [write](Self::write).
    pub fn get_ref_mut<T: AnyBitPattern + NoUninit>(&mut self, offset: usize) -> Option<&mut T> {
        let (offset, bytes) = view_range::<T>(offset, 1)?;
        unsafe {
            let ptr = aligned::<T>(self.data_pointer_mut(offset, bytes).ok()?)?;
            ptr.cast_mut().as_mut()
        }
    }

    /// Returns the `len` values of `T` at `offset` as a mutable slice, or `None` if they do not
    /// fit in the memory or are not aligned for `T`.
    ///
    /// `T` has the same bounds as for [get_ref_mut](Self::get_ref_mut).
    pub fn mut_slice<T: AnyBitPattern + NoUninit>(
        &mut self,
        offset: usize,
        len: usize,
    ) -> Option<&mut [T]> {
        let (offset, bytes) = view_range::<T>(offset, len)?;
        unsafe {
            let ptr = aligned::<T>(self.data_pointer_mut(offset, bytes).ok()?)?;
            Some(std::slice::from_raw_parts_mut(ptr.cast_mut(), len))
        }
    }

    /// Writes `data` to the `T` at `offset`, or returns `None` if it does not fit in the memory or
    /// is not aligned for `T`.
    ///
    /// The guest can read every byte of `data`, so a `T` must not have uninitialized bytes, such
    /// as padding, as [NoUninit] promises.
    pub fn write<T: NoUninit>(&mut self, offset: usize, data: T) -> Option<()> {
        let (offset, bytes) = view_range::<T>(offset, 1)?;
        unsafe {
            let ptr = aligned::<T>(self.data_pointer_mut(offset, bytes).ok()?)?;
            ptr.cast_mut().write(data);
        }
        Some(())
    }
}

#[derive(Debug)]
pub(crate) struct InnerMemory(pub(crate) *mut ffi::WasmEdge_MemoryInstanceContext);
unsafe impl Send for InnerMemory {}
unsafe impl Sync for InnerMemory {}

/// Defines the type of a wasm memory instance
#[derive(Debug)]
pub(crate) struct MemType {
    pub(crate) inner: InnerMemType,
}
impl MemType {
    /// Create a new [MemType] to be associated with the given limit range for the capacity.
    ///
    /// # Arguments
    ///
    /// * 'min' - The initial size of the linear memory.
    ///
    /// * 'max' - The upper bound of the linear memory size allowed to grow. If 'max' is set 'None', then the memory has no maximum size.
    ///
    /// * `shared` - Whether the memory is shared or not. Reference [Threading proposal for WebAssembly](https://github.com/WebAssembly/threads/blob/main/proposals/threads/Overview.md#shared-linear-memory) for details about shared memory. If `shared` is set `true`, then `max` MUST not be `None`.
    ///
    /// * `is_64bit` - Whether the memory is addressed by `i64`.
    ///
    /// # Errors
    ///
    /// If fail to create a [MemType], then an error is returned.
    ///
    /// # Example
    ///
    /// ```ignore
    /// let ty = MemType::create(0, Some(u32::MAX.into()), false, false);
    /// ```
    ///
    pub(crate) fn create(
        min: u64,
        max: Option<u64>,
        shared: bool,
        is_64bit: bool,
    ) -> WasmEdgeResult<Self> {
        if shared && max.is_none() {
            return Err(Box::new(WasmEdgeError::Mem(MemError::CreateSharedType)));
        }
        // WasmEdge_MemoryTypeCreate borrows the limit (declared `const` in
        // the 0.17.0 C API), so the caller owns and must delete the context.
        let limit_ctx = WasmEdgeLimit::new(min, max, shared, is_64bit).to_context();
        let ctx = unsafe { ffi::WasmEdge_MemoryTypeCreate(limit_ctx) };
        unsafe { ffi::WasmEdge_LimitDelete(limit_ctx) };
        match ctx.is_null() {
            true => Err(Box::new(WasmEdgeError::MemTypeCreate)),
            false => Ok(Self {
                inner: InnerMemType(ctx),
            }),
        }
    }

    fn limit(&self) -> WasmEdgeLimit {
        let limit = unsafe { ffi::WasmEdge_MemoryTypeGetLimit(self.inner.0) };
        WasmEdgeLimit::from_context(limit)
    }

    /// Returns the initial size of a [Memory].
    #[cfg(test)]
    pub(crate) fn min(&self) -> u64 {
        self.limit().min()
    }

    /// Returns the maximum size of a [Memory] allowed to grow.
    #[cfg(test)]
    pub(crate) fn max(&self) -> Option<u64> {
        self.limit().max()
    }

    /// Returns whether the memory is addressed by `i64`.
    #[cfg(test)]
    pub(crate) fn is_64bit(&self) -> bool {
        self.limit().is_64bit()
    }
}
impl Drop for MemType {
    fn drop(&mut self) {
        unsafe { ffi::WasmEdge_MemoryTypeDelete(self.inner.0) }
    }
}
impl From<&wasmedge_types::MemoryType> for MemType {
    fn from(ty: &wasmedge_types::MemoryType) -> Self {
        MemType::create(ty.minimum(), ty.maximum(), ty.shared(), ty.is_64bit()).expect(
            "[wasmedge-sys] Failed to convert wasmedge_types::MemoryType into wasmedge_sys::MemType.",
        )
    }
}
impl From<wasmedge_types::MemoryType> for MemType {
    fn from(ty: wasmedge_types::MemoryType) -> Self {
        (&ty).into()
    }
}
impl From<&MemType> for wasmedge_types::MemoryType {
    fn from(ty: &MemType) -> Self {
        ty.limit().memory_type().expect(
            "[wasmedge-sys] Failed to convert wasmedge_sys::MemType into wasmedge_types::MemoryType."
        )
    }
}

#[derive(Debug)]
pub(crate) struct InnerMemType(pub(crate) *mut ffi::WasmEdge_MemoryTypeContext);
unsafe impl Send for InnerMemType {}
unsafe impl Sync for InnerMemType {}

#[cfg(test)]
mod tests {
    use super::*;
    use std::thread;
    use wasmedge_types::error::{CoreError, CoreExecutionError, WasmEdgeError};

    #[cfg(target_pointer_width = "64")]
    #[test]
    fn test_memory_views_check_the_full_range() {
        let ty = wasmedge_types::MemoryType::new(1, None, false).unwrap();
        let mut mem = Memory::create(&ty).unwrap();

        // The byte length of these views wraps around to 8 bytes in u32, and in usize too for
        // the second one, so only a check of the full length keeps them inside the page.
        for len in [(1usize << 29) + 1, (1usize << 61) + 1] {
            assert!(mem.slice::<u64>(0, len).is_none(), "{len}");
            assert!(mem.mut_slice::<u64>(0, len).is_none(), "{len}");
        }
        // These offsets wrap around to the start of the page in u32.
        assert!(mem.get_ref::<u8>(1 << 32).is_none());
        assert!(mem.get_ref_mut::<u8>(1 << 32).is_none());
        assert!(mem.write(1 << 32, 1u8).is_none());

        assert_eq!(mem.slice::<u64>(8, 2).map(<[u64]>::len), Some(2));
        assert!(mem.get_ref::<u8>(65535).is_some());
        assert!(mem.get_ref::<u8>(65536).is_none());
    }

    #[test]
    fn test_memory_views_need_an_aligned_offset() {
        let ty = wasmedge_types::MemoryType::new(1, None, false).unwrap();
        let mut mem = Memory::create(&ty).unwrap();

        // A memory starts at an address aligned for u64, so a view at offset 4 is not, and a
        // reference to a u64 has to be.
        assert!(mem.get_ref::<u64>(4).is_none());
        assert!(mem.slice::<u64>(4, 2).is_none());
        assert!(mem.get_ref_mut::<u64>(4).is_none());
        assert!(mem.mut_slice::<u64>(4, 2).is_none());
        assert!(mem.write(4, 1u64).is_none());

        assert!(mem.write(8, 1u64).is_some());
        assert_eq!(mem.get_ref::<u64>(8), Some(&1));
        assert_eq!(mem.get_ref::<u32>(4), Some(&0));
    }

    #[test]
    fn test_memory_write_takes_a_type_without_uninit_bytes() {
        let ty = wasmedge_types::MemoryType::new(1, None, false).unwrap();
        let mut mem = Memory::create(&ty).unwrap();

        // A bool has no uninitialized bytes, so it can be written, though not viewed: a guest
        // can store a byte that is not a bool.
        assert!(mem.write(3, true).is_some());
        assert_eq!(mem.get_ref::<u8>(3), Some(&1));
    }

    #[test]
    fn test_memory_type() {
        // case 1
        let result = MemType::create(0, Some(u32::MAX.into()), false, false);
        assert!(result.is_ok());
        let ty = result.unwrap();
        assert!(!ty.inner.0.is_null());
        assert_eq!(ty.min(), 0);
        assert_eq!(ty.max(), Some(u32::MAX.into()));
        assert!(!ty.is_64bit());

        // case 2
        let result = MemType::create(10, Some(101), false, false);
        assert!(result.is_ok());
        let ty = result.unwrap();
        assert!(!ty.inner.0.is_null());
        assert_eq!(ty.min(), 10);
        assert_eq!(ty.max(), Some(101));

        // case 3: a 64-bit memory, whose limits go past u32
        let max = u64::from(u32::MAX) + 1;
        let ty = MemType::create(1, Some(max), false, true).unwrap();
        assert_eq!(ty.max(), Some(max));
        assert!(ty.is_64bit());
        let ty = wasmedge_types::MemoryType::from(&ty);
        assert_eq!(
            ty,
            wasmedge_types::MemoryType::new_64bit(1, Some(max), false).unwrap()
        );
    }

    #[test]
    fn test_memory_create_with_page_limit() {
        let ty = wasmedge_types::MemoryType::new(1, Some(10), false).unwrap();
        let mut mem = Memory::create_with_page_limit(&ty, 2).unwrap();
        assert_eq!(mem.size(), 1);
        mem.grow(1).unwrap();
        assert_eq!(
            mem.grow(1).unwrap_err(),
            Box::new(WasmEdgeError::Core(CoreError::Execution(
                CoreExecutionError::MemoryOutOfBounds
            )))
        );
        assert_eq!(mem.size(), 2);

        // a minimum larger than the limit is cut to the limit
        let ty = wasmedge_types::MemoryType::new(5, Some(10), false).unwrap();
        let mem = Memory::create_with_page_limit(&ty, 2).unwrap();
        assert_eq!(mem.size(), 2);

        // a larger limit does not lift the maximum of the type
        let ty = wasmedge_types::MemoryType::new(1, Some(2), false).unwrap();
        let mut mem = Memory::create_with_page_limit(&ty, 5).unwrap();
        mem.grow(1).unwrap();
        mem.grow(1).unwrap_err();
        assert_eq!(mem.size(), 2);
    }

    #[test]
    #[allow(clippy::assertions_on_result_states)]
    fn test_memory_grow() {
        // create a Memory with a limit range [10, 20]
        let result = wasmedge_types::MemoryType::new(10, Some(20), false);
        assert!(result.is_ok());
        let ty = result.unwrap();
        let result = Memory::create(&ty);
        assert!(result.is_ok());
        let mut mem = result.unwrap();
        assert!(!mem.inner.0.is_null());

        // get type
        let result = mem.ty();
        assert!(result.is_ok());
        let ty = result.unwrap();
        // check limit
        assert_eq!(ty.minimum(), 10);
        assert_eq!(ty.maximum(), Some(20));

        // check page count
        let count = mem.size();
        assert_eq!(count, 10);

        // grow 5 pages
        let result = mem.grow(10);
        assert!(result.is_ok());
        assert_eq!(mem.size(), 20);

        // grow additional  pages, which causes a failure
        let result = mem.grow(1);
        assert!(result.is_err());
    }

    #[test]
    #[allow(clippy::assertions_on_result_states)]
    fn test_memory_data() {
        // create a Memory: the min size 1 and the max size 2
        let result = wasmedge_types::MemoryType::new(1, Some(2), false);
        assert!(result.is_ok());
        let ty = result.unwrap();
        let result = Memory::create(&ty);
        assert!(result.is_ok());
        let mut mem = result.unwrap();
        assert!(!mem.inner.0.is_null());

        // check page count
        let count = mem.size();
        assert_eq!(count, 1);

        // get data before set data
        let result = mem.get_data(0, 10);
        assert!(result.is_ok());
        let data = result.unwrap();
        assert_eq!(data, vec![0; 10]);

        // set data
        let result = mem.set_data(vec![1; 10], 10);
        assert!(result.is_ok());
        // get data after set data
        let result = mem.get_data(10, 10);
        assert!(result.is_ok());
        let data = result.unwrap();
        assert_eq!(data, vec![1; 10]);

        // set data and the data length is larger than the data size in the memory
        let result = mem.set_data(vec![1; 10], u64::pow(2, 16) - 9);
        assert!(result.is_err());
        assert_eq!(
            result.unwrap_err(),
            Box::new(WasmEdgeError::Core(CoreError::Execution(
                CoreExecutionError::MemoryOutOfBounds
            )))
        );

        // grow the memory size
        let result = mem.grow(1);
        assert!(result.is_ok());
        assert_eq!(mem.size(), 2);
        let result = mem.set_data(vec![1; 10], u64::pow(2, 16) - 9);
        assert!(result.is_ok());

        // ranges past the memory, or past u64, fail without allocating a buffer for them
        let out_of_bounds = Box::new(WasmEdgeError::Core(CoreError::Execution(
            CoreExecutionError::MemoryOutOfBounds,
        )));
        for (offset, len) in [(0, u64::MAX), (u64::MAX, 1), (1, u64::MAX), (2 << 16, 1)] {
            let result = mem.get_data(offset, len);
            assert_eq!(result, Err(out_of_bounds.clone()), "{offset} {len}");
        }
        for offset in [u64::MAX, 2 << 16] {
            let result = mem.set_data([1], offset);
            assert_eq!(result, Err(out_of_bounds.clone()), "{offset}");
        }
        assert_eq!(mem.get_data((2 << 16) - 1, 1), Ok(vec![0]));
    }

    #[test]
    fn test_memory_send() {
        {
            let result = wasmedge_types::MemoryType::new(10, Some(101), false);
            assert!(result.is_ok());
            let ty = result.unwrap();

            let handle = thread::spawn(move || {
                assert_eq!(ty.minimum(), 10);
                assert_eq!(ty.maximum(), Some(101));
            });

            handle.join().unwrap()
        }

        {
            // create a Memory with a limit range [10, 20]
            let result = wasmedge_types::MemoryType::new(10, Some(20), false);
            assert!(result.is_ok());
            let ty = result.unwrap();
            let result = Memory::create(&ty);
            assert!(result.is_ok());
            let mem = result.unwrap();
            assert!(!mem.inner.0.is_null());

            let handle = thread::spawn(move || {
                // get type
                let result = mem.ty();
                assert!(result.is_ok());
                let ty = result.unwrap();
                // check limit
                assert_eq!(ty.minimum(), 10);
                assert_eq!(ty.maximum(), Some(20));

                // check page count
                let count = mem.size();
                assert_eq!(count, 10);
            });

            handle.join().unwrap()
        }
    }

    #[test]
    fn test_memory_sync() {
        // create a Memory with a limit range [10, 20]
        let result = wasmedge_types::MemoryType::new(10, Some(20), false);
        assert!(result.is_ok());
        let ty = result.unwrap();
        let result = Memory::create(&ty);
        assert!(result.is_ok());
        let mem = result.unwrap();
        assert!(!mem.inner.0.is_null());
        let mem = &mem;

        std::thread::scope(|s| {
            let _ = s
                .spawn(|| {
                    // get type
                    let result = mem.ty();
                    assert!(result.is_ok());
                    let ty = result.unwrap();
                    // check limit
                    assert_eq!(ty.minimum(), 10);
                    assert_eq!(ty.maximum(), Some(20));

                    // check page count
                    let count = mem.size();
                    assert_eq!(count, 10);
                })
                .join();
        })
    }
}
