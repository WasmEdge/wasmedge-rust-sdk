//! Defines the WebAssembly primitive types.

use crate::{ffi, instance::function::AsFunc, FuncRef, Function, WasmEdgeResult};
use core::ffi::c_void;
use wasmedge_types::{MemoryType, RefType, TableType, ValType};

#[derive(Debug, Clone)]
pub(crate) struct WasmEdgeLimit {
    min: u64,
    max: Option<u64>,
    shared: bool,
    is_64bit: bool,
}
impl WasmEdgeLimit {
    pub(crate) fn new(min: u64, max: Option<u64>, shared: bool, is_64bit: bool) -> Self {
        Self {
            min,
            max,
            shared,
            is_64bit,
        }
    }

    #[cfg(test)]
    pub(crate) fn min(&self) -> u64 {
        self.min
    }

    #[cfg(test)]
    pub(crate) fn max(&self) -> Option<u64> {
        self.max
    }

    #[cfg(test)]
    pub(crate) fn is_64bit(&self) -> bool {
        self.is_64bit
    }

    /// Returns the type of a memory with this limit.
    pub(crate) fn memory_type(&self) -> WasmEdgeResult<MemoryType> {
        match self.is_64bit {
            true => MemoryType::new_64bit(self.min, self.max, self.shared),
            false => MemoryType::new(self.min, self.max, self.shared),
        }
    }

    /// Returns the type of a table of `elem_ty` elements with this limit.
    pub(crate) fn table_type(&self, elem_ty: RefType) -> TableType {
        match self.is_64bit {
            true => TableType::new_64bit(elem_ty, self.min, self.max),
            false => TableType::new(elem_ty, self.min, self.max),
        }
    }
}
impl WasmEdgeLimit {
    /// Build an owned `WasmEdge_LimitContext`. Caller must release the
    /// returned pointer with `WasmEdge_LimitDelete` once any downstream API
    /// that needs it has been called — all current consumers (`MemoryTypeCreate`,
    /// `TableTypeCreate`) borrow the limit (declared `const` in the C API),
    /// so ownership stays with the caller.
    pub(crate) fn to_context(&self) -> *mut ffi::WasmEdge_LimitContext {
        unsafe {
            match self.max {
                Some(max) => {
                    ffi::WasmEdge_LimitCreateWithMax(self.min, max, self.is_64bit, self.shared)
                }
                None => ffi::WasmEdge_LimitCreate(self.min, self.is_64bit),
            }
        }
    }

    /// Construct from a borrowed `WasmEdge_LimitContext` (does NOT delete).
    pub(crate) fn from_context(ctx: *const ffi::WasmEdge_LimitContext) -> Self {
        unsafe {
            let min = ffi::WasmEdge_LimitGetMin(ctx);
            let max = if ffi::WasmEdge_LimitHasMax(ctx) {
                Some(ffi::WasmEdge_LimitGetMax(ctx))
            } else {
                None
            };
            let shared = ffi::WasmEdge_LimitIsShared(ctx);
            let is_64bit = ffi::WasmEdge_LimitIs64Bit(ctx);
            Self::new(min, max, shared, is_64bit)
        }
    }
}

/// Struct of WasmEdge String.
#[derive(Debug)]
pub struct WasmEdgeString {
    inner: InnerWasmEdgeString,
}
impl Drop for WasmEdgeString {
    fn drop(&mut self) {
        unsafe { ffi::WasmEdge_StringDelete(self.inner.0) }
    }
}
impl WasmEdgeString {
    pub(crate) fn as_raw(&self) -> ffi::WasmEdge_String {
        self.inner.0
    }

    /// # Safety
    ///
    /// After calling this function, the caller is responsible for managing the lifetime of `ffi::WasmEdge_String`` and should call `ffi::WasmEdge_StringDelete`` at the appropriate time.
    pub unsafe fn into_raw(self) -> ffi::WasmEdge_String {
        let s = self.inner.0;
        std::mem::forget(self);
        s
    }

    /// # Safety
    ///
    /// This function takes ownership of `s`, so do not call `ffi::WasmEdge_StringDelete` on `s` after this.
    pub unsafe fn from_raw(s: ffi::WasmEdge_String) -> Self {
        Self {
            inner: InnerWasmEdgeString(s),
        }
    }
}
impl<T: AsRef<str>> From<T> for WasmEdgeString {
    fn from(s: T) -> Self {
        // The C API takes the length as u32. Its C-string constructor truncates the length too,
        // so pass the buffer with its length checked here.
        let bytes = s.as_ref().as_bytes();
        let len = u32::try_from(bytes.len()).expect("a WasmEdge string is at most u32::MAX bytes");
        let ctx = unsafe { ffi::WasmEdge_StringCreateByBuffer(bytes.as_ptr() as *const _, len) };

        Self {
            inner: InnerWasmEdgeString(ctx),
        }
    }
}
impl PartialEq for WasmEdgeString {
    fn eq(&self, other: &Self) -> bool {
        unsafe { ffi::WasmEdge_StringIsEqual(self.inner.0, other.inner.0) }
    }
}
impl Eq for WasmEdgeString {}

impl AsRef<ffi::WasmEdge_String> for WasmEdgeString {
    fn as_ref(&self) -> &ffi::WasmEdge_String {
        &self.inner.0
    }
}
impl AsMut<ffi::WasmEdge_String> for WasmEdgeString {
    fn as_mut(&mut self) -> &mut ffi::WasmEdge_String {
        &mut self.inner.0
    }
}

impl From<&WasmEdgeString> for String {
    fn from(s: &WasmEdgeString) -> Self {
        s.as_ref().into()
    }
}
impl From<&WasmEdgeString> for &std::ffi::CStr {
    fn from(s: &WasmEdgeString) -> Self {
        s.as_ref().into()
    }
}
impl From<WasmEdgeString> for String {
    fn from(s: WasmEdgeString) -> Self {
        s.as_ref().into()
    }
}
impl From<WasmEdgeString> for &std::ffi::CStr {
    fn from(s: WasmEdgeString) -> Self {
        s.as_ref().into()
    }
}

impl From<&ffi::WasmEdge_String> for String {
    fn from(s: &ffi::WasmEdge_String) -> Self {
        let cstr = unsafe { std::slice::from_raw_parts(s.Buf as *mut u8, s.Length as usize) };
        String::from_utf8(cstr.to_vec()).unwrap_or_default()
    }
}
impl From<&ffi::WasmEdge_String> for &std::ffi::CStr {
    fn from(s: &ffi::WasmEdge_String) -> Self {
        unsafe { std::ffi::CStr::from_ptr(s.Buf as *const _) }
    }
}
impl From<ffi::WasmEdge_String> for String {
    fn from(s: ffi::WasmEdge_String) -> Self {
        (&s).into()
    }
}
impl From<ffi::WasmEdge_String> for &std::ffi::CStr {
    fn from(s: ffi::WasmEdge_String) -> Self {
        (&s).into()
    }
}

#[derive(Debug)]
pub(crate) struct InnerWasmEdgeString(pub(crate) ffi::WasmEdge_String);
unsafe impl Send for InnerWasmEdgeString {}
unsafe impl Sync for InnerWasmEdgeString {}

/// Defines a WebAssembly value.
///
/// A value that refers to a function or a GC object does not keep it alive. Use it only while the
/// [instance](crate::Instance) that it comes from exists. Since WasmEdge 0.19.0, the runtime reads
/// the function or the object when the value is passed to a call, a [Table](crate::Table) or a
/// [Global](crate::Global), so a value that outlives the instance can crash the program there.
#[derive(Debug, Clone, Copy)]
pub struct WasmValue {
    ctx: ffi::WasmEdge_Value,
    ty: ValType,
}
impl WasmValue {
    /// Returns the raw `WasmEdge_Value`.
    pub fn as_raw(&self) -> ffi::WasmEdge_Value {
        self.ctx
    }

    /// Returns the type of a [WasmValue].
    pub fn ty(&self) -> ValType {
        self.ty
    }

    /// Creates a [WasmValue] from a `i32` value.
    ///
    /// # Argument
    ///
    /// * `val` - The source `i32` value.
    pub fn from_i32(val: i32) -> Self {
        Self {
            ctx: unsafe { ffi::WasmEdge_ValueGenI32(val) },
            ty: ValType::I32,
        }
    }

    /// Generates a `i32` value from a [WasmValue].
    pub fn to_i32(&self) -> i32 {
        unsafe { ffi::WasmEdge_ValueGetI32(self.ctx) }
    }

    /// Creates a [WasmValue] from a `i64` value.
    ///
    /// # Argument
    ///
    /// * `val` - The source `i64` value.
    pub fn from_i64(val: i64) -> Self {
        Self {
            ctx: unsafe { ffi::WasmEdge_ValueGenI64(val) },
            ty: ValType::I64,
        }
    }

    /// Generates a `i64` value from a [WasmValue].
    pub fn to_i64(&self) -> i64 {
        unsafe { ffi::WasmEdge_ValueGetI64(self.ctx) }
    }

    /// Creates a [WasmValue] from a `f32` value.
    ///
    /// # Argument
    ///
    /// * `val` - The source `f32` value.
    pub fn from_f32(val: f32) -> Self {
        Self {
            ctx: unsafe { ffi::WasmEdge_ValueGenF32(val) },
            ty: ValType::F32,
        }
    }

    /// Generates a `f32` value from a [WasmValue].
    pub fn to_f32(&self) -> f32 {
        unsafe { ffi::WasmEdge_ValueGetF32(self.ctx) }
    }

    /// Creates a [WasmValue] from a `f64` value.
    ///
    /// # Argument
    ///
    /// * `val` - The source `f64` value.
    pub fn from_f64(val: f64) -> Self {
        Self {
            ctx: unsafe { ffi::WasmEdge_ValueGenF64(val) },
            ty: ValType::F64,
        }
    }

    /// Generates a `f64` value from a [WasmValue].
    pub fn to_f64(&self) -> f64 {
        unsafe { ffi::WasmEdge_ValueGetF64(self.ctx) }
    }

    /// Creates a [WasmValue] from a `i128` value.
    ///
    /// # Argument
    ///
    /// * `val` - The source `i128` value.
    pub fn from_v128(val: i128) -> Self {
        Self {
            ctx: unsafe { ffi::WasmEdge_ValueGenV128(to_c_i128(val)) },
            ty: ValType::V128,
        }
    }

    /// Generates a `v128` value from a [WasmValue].
    pub fn to_v128(&self) -> i128 {
        from_c_i128(unsafe { ffi::WasmEdge_ValueGetV128(self.ctx) })
    }

    /// Checks if a [WasmValue] is NullRef or not.
    ///
    /// Since WasmEdge 0.19.0, this is `false` for every value that is not a reference. Before, it could be `true` for a number.
    pub fn is_null_ref(&self) -> bool {
        unsafe { ffi::WasmEdge_ValueIsNullRef(self.ctx) }
    }

    /// Creates a [WasmValue] from a [FuncRef].
    ///
    /// Notice that the [WasmValue]s generated from [FuncRef]s are only meaningful when the `reference_types` option is enabled in the [Config](crate::Config).
    ///
    /// The value must not outlive the function, see [WasmValue].
    ///
    /// # Argument
    ///
    /// * `func_ref` - A [FuncRef] instance.
    pub fn from_func_ref<Func: AsFunc>(func_ref: &Func) -> Self {
        Self {
            ctx: unsafe { ffi::WasmEdge_ValueGenFuncRef(func_ref.get_func_raw()) },
            ty: ValType::FuncRef,
        }
    }

    /// Returns the FuncRef(crate::FuncRef).
    ///
    /// If the [WasmValue] is a `NullRef` or not a function reference, then `None` is returned.
    pub fn func_ref(&self) -> Option<FuncRef<&Self>> {
        // the C API looks at the payload only, and that of a V128 can be any bits
        if self.ty != ValType::FuncRef {
            return None;
        }
        unsafe {
            let ctx = ffi::WasmEdge_ValueGetFuncRef(self.ctx);
            if ctx.is_null() {
                return None;
            }
            let f = Function::from_raw(ctx as _);
            Some(FuncRef::create_from_ref(
                std::mem::ManuallyDrop::new(f),
                self,
            ))
        }
    }

    /// Creates a [WasmValue] from a reference to an external object.
    ///
    /// The [WasmValue]s generated by this function are only meaningful when the `reference_types` option is enabled in
    /// the [Config](crate::Config).
    ///
    /// # Argument
    ///
    /// * `extern_obj` - The reference to an external object.
    pub fn from_extern_ref<T>(extern_obj: &mut T) -> Self {
        let ptr = extern_obj as *mut T as *mut c_void;
        Self {
            ctx: unsafe { ffi::WasmEdge_ValueGenExternRef(ptr) },
            ty: ValType::ExternRef,
        }
    }

    /// Creates a null [WasmValue] with a [ExternRef](wasmedge_types::RefType::ExternRef).
    ///
    /// # Argument
    ///
    /// * `val` - The `[`RefType`] value.
    pub fn null_extern_ref() -> Self {
        Self {
            ctx: unsafe { ffi::WasmEdge_ValueGenExternRef(std::ptr::null_mut()) },
            ty: ValType::ExternRef,
        }
    }

    /// Returns the reference to an external object.
    ///
    /// If the [WasmValue] is a `NullRef` or not an external reference, then `None` is returned. This includes the
    /// objects of the guest, which `extern.convert_any` turns into external references.
    pub fn extern_ref<T>(&self) -> Option<&T> {
        unsafe {
            // The C API looks at the declared type only. The payload starts with the type that the
            // object had before any conversion.
            let own_ty = std::ptr::addr_of!(self.ctx.Value)
                .cast::<ffi::WasmEdge_ValType>()
                .read();
            if !ffi::WasmEdge_ValTypeIsExternRef(own_ty) {
                return None;
            }
            ffi::WasmEdge_ValueGetExternRef(self.ctx)
                .cast::<T>()
                .as_ref()
        }
    }
}
impl From<ffi::WasmEdge_Value> for WasmValue {
    fn from(raw_val: ffi::WasmEdge_Value) -> Self {
        let ty = raw_val.Type.into();
        Self { ctx: raw_val, ty }
    }
}

impl From<ffi::WasmEdge_ValType> for ValType {
    fn from(value: ffi::WasmEdge_ValType) -> Self {
        unsafe {
            if ffi::WasmEdge_ValTypeIsI32(value) {
                ValType::I32
            } else if ffi::WasmEdge_ValTypeIsI64(value) {
                ValType::I64
            } else if ffi::WasmEdge_ValTypeIsF32(value) {
                ValType::F32
            } else if ffi::WasmEdge_ValTypeIsF64(value) {
                ValType::F64
            } else if ffi::WasmEdge_ValTypeIsV128(value) {
                ValType::V128
            } else if ffi::WasmEdge_ValTypeIsRef(value) {
                if ffi::WasmEdge_ValTypeIsFuncRef(value) {
                    ValType::FuncRef
                } else if ffi::WasmEdge_ValTypeIsExternRef(value) {
                    ValType::ExternRef
                } else {
                    log::warn!(
                        "capi unsupport WasmEdge_RefType `{:x}`",
                        u64::from_be_bytes(value.Data)
                    );
                    ValType::UnsupportedRef
                }
            } else {
                log::warn!(
                    "unknown WasmEdge_ValType `{:x}`",
                    u64::from_be_bytes(value.Data)
                );
                ValType::UnsupportedRef
            }
        }
    }
}

/// Returns the element type of a table, or `None` for a reference type that [RefType] does not have.
pub(crate) fn table_elem_ty(ty: ffi::WasmEdge_ValType) -> Option<RefType> {
    match ty.into() {
        ValType::FuncRef => Some(RefType::FuncRef),
        ValType::ExternRef => Some(RefType::ExternRef),
        _ => None,
    }
}

impl From<ValType> for ffi::WasmEdge_ValType {
    fn from(value: ValType) -> Self {
        unsafe {
            match value {
                ValType::I32 => ffi::WasmEdge_ValTypeGenI32(),
                ValType::I64 => ffi::WasmEdge_ValTypeGenI64(),
                ValType::F32 => ffi::WasmEdge_ValTypeGenF32(),
                ValType::F64 => ffi::WasmEdge_ValTypeGenF64(),
                ValType::V128 => ffi::WasmEdge_ValTypeGenV128(),
                ValType::FuncRef => ffi::WasmEdge_ValTypeGenFuncRef(),
                ValType::ExternRef => ffi::WasmEdge_ValTypeGenExternRef(),
                // C API is temporarily unsupported.
                ValType::UnsupportedRef => ffi::WasmEdge_ValTypeGenExternRef(),
            }
        }
    }
}

// The C API's 128-bit integer is the native one or, as on 64-bit Windows, a struct of the two halves
// with the low one first. On a little-endian target, both have the bytes of an `i128`. s390x, the
// big-endian target of WasmEdge, has the native one.
#[allow(clippy::useless_transmute)]
fn to_c_i128(val: i128) -> ffi::int128_t {
    unsafe { std::mem::transmute::<i128, ffi::int128_t>(val) }
}

#[allow(clippy::useless_transmute)]
fn from_c_i128(val: ffi::int128_t) -> i128 {
    unsafe { std::mem::transmute::<ffi::int128_t, i128>(val) }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{CallingFrame, Instance};
    #[cfg(unix)]
    use crate::{Table, TableType};
    use std::{
        sync::{Arc, Mutex},
        thread,
    };
    use wasmedge_types::error::CoreError;
    #[cfg(unix)]
    use wasmedge_types::RefType;

    #[test]
    #[cfg(unix)]
    fn test_types_value() {
        // I32
        let val = WasmValue::from_i32(1314);
        assert_eq!(val.ty(), ValType::I32);

        // I64
        let val = WasmValue::from_i64(1314);
        assert_eq!(val.ty(), ValType::I64);

        // F32
        let val = WasmValue::from_f32(13.14);
        assert_eq!(val.ty(), ValType::F32);

        // F64
        let val = WasmValue::from_f64(13.14);
        assert_eq!(val.ty(), ValType::F64);

        // V128
        let val = WasmValue::from_v128(1314);
        assert_eq!(val.ty(), ValType::V128);

        // ExternRef
        let ty = TableType::new(RefType::FuncRef, 10, Some(20));
        let result = Table::create(ty);
        assert!(result.is_ok());
        let mut table = result.unwrap();
        let value = WasmValue::from_extern_ref(&mut table);
        assert_eq!(value.ty(), ValType::ExternRef);
        assert!(value.extern_ref::<Table>().is_some());

        let val1 = WasmValue::from_i32(1314);
        let val2 = WasmValue::from_i32(1314);
        assert_eq!(val1.to_i32(), val2.to_i32());
    }

    #[test]
    fn test_types_value_references() {
        fn noop(
            _: &mut (),
            _: &mut Instance,
            _: &mut CallingFrame,
            _: Vec<WasmValue>,
        ) -> Result<Vec<WasmValue>, CoreError> {
            Ok(vec![])
        }
        let ty = wasmedge_types::FuncType::new(vec![], vec![]);
        let mut data = ();
        let func = unsafe { Function::create_sync_func(&ty, noop, &mut data, 0) }.unwrap();
        let mut obj = 7;

        let val = WasmValue::from_func_ref(&func);
        assert!(val.func_ref().is_some());
        assert_eq!(val.extern_ref::<i32>(), None);
        let val = WasmValue::from_extern_ref(&mut obj);
        assert!(val.func_ref().is_none());
        assert_eq!(val.extern_ref::<i32>(), Some(&7));

        // the bits of a reference in a number do not make it one
        let func_bits = WasmValue::from_func_ref(&func).to_v128();
        let extern_bits = WasmValue::from_extern_ref(&mut obj).to_v128();
        for val in [
            WasmValue::null_extern_ref(),
            WasmValue::from_i32(5),
            WasmValue::from_i64(-1),
            WasmValue::from_f32(1.5),
            WasmValue::from_f64(1.5),
            WasmValue::from_v128(i128::MIN),
            WasmValue::from_v128(func_bits),
            WasmValue::from_v128(extern_bits),
        ] {
            assert!(val.func_ref().is_none(), "{val:?}");
            assert_eq!(val.extern_ref::<i32>(), None, "{val:?}");
            // only the first value is a reference
            assert_eq!(val.is_null_ref(), val.ty() == ValType::ExternRef, "{val:?}");
        }
    }

    #[test]
    fn test_types_value_converted_references() -> Result<(), Box<dyn std::error::Error>> {
        use crate::{AsInstance, Executor, Loader, Store, Validator};

        let wasm = wasmedge_types::wat2wasm(
            br#"(module
                (type $struct (struct (field i64)))
                (type $array (array i64))
                (func (export "i31") (result externref)
                  (extern.convert_any (ref.i31 (i32.const 8))))
                (func (export "struct") (result externref)
                  (extern.convert_any (struct.new $struct (i64.const 8))))
                (func (export "array") (result externref)
                  (extern.convert_any (array.new $array (i64.const 8) (i32.const 1))))
                (func (export "host") (param externref) (result externref)
                  (extern.convert_any (any.convert_extern (local.get 0)))))"#,
        )?;
        let module = Loader::create(None)?.from_bytes(wasm)?;
        Validator::create(None)?.validate(&module)?;
        let mut executor = Executor::create(None, None)?;
        let mut store = Store::create()?;
        let mut instance = executor.register_active_module(&mut store, &module)?;

        // objects of the guest
        for name in ["i31", "struct", "array"] {
            let mut func = instance.get_func_mut(name)?;
            let returns = executor.call_func(&mut func, [])?;
            assert_eq!(returns[0].ty(), ValType::ExternRef, "{name}");
            assert!(!returns[0].is_null_ref(), "{name}");
            assert!(returns[0].extern_ref::<u64>().is_none(), "{name}");
        }
        // an object of the host that was at the guest
        let mut object = 7_u64;
        let value = WasmValue::from_extern_ref(&mut object);
        let mut func = instance.get_func_mut("host")?;
        let returns = executor.call_func(&mut func, [value])?;
        assert_eq!(returns[0].extern_ref(), Some(&7_u64));
        Ok(())
    }

    #[test]
    #[cfg(unix)]
    fn test_types_value_send() {
        // I32
        let val_i32 = WasmValue::from_i32(1314);
        // I64
        let val_i64 = WasmValue::from_i64(1314);
        // F32
        let val_f32 = WasmValue::from_f32(13.14);
        // F64
        let val_f64 = WasmValue::from_f64(13.14);
        // V128
        let val_v128 = WasmValue::from_v128(1314);

        // ExternRef
        let ty = TableType::new(RefType::FuncRef, 10, Some(20));
        let result = Table::create(ty);
        assert!(result.is_ok());
        let mut table = result.unwrap();
        let val_extern_ref = WasmValue::from_extern_ref(&mut table);

        let handle = thread::spawn(move || {
            let val_i32_c = val_i32;
            assert_eq!(val_i32_c.ty(), ValType::I32);

            let val_i64_c = val_i64;
            assert_eq!(val_i64_c.ty(), ValType::I64);

            let val_f32_c = val_f32;
            assert_eq!(val_f32_c.ty(), ValType::F32);

            let val_f64_c = val_f64;
            assert_eq!(val_f64_c.ty(), ValType::F64);

            let val_v128_c = val_v128;
            assert_eq!(val_v128_c.ty(), ValType::V128);

            let val_extern_ref_c = val_extern_ref;
            assert_eq!(val_extern_ref_c.ty(), ValType::ExternRef);
            assert!(val_extern_ref_c.extern_ref::<Table>().is_some());
        });

        handle.join().unwrap();
    }

    #[test]
    #[cfg(unix)]
    fn test_types_value_sync() {
        // I32
        let val_i32 = Arc::new(Mutex::new(WasmValue::from_i32(1314)));
        let val_i32_cloned = Arc::clone(&val_i32);

        // I64
        let val_i64 = Arc::new(Mutex::new(WasmValue::from_i64(1314)));
        let val_i64_cloned = Arc::clone(&val_i64);

        // F32
        let val_f32 = Arc::new(Mutex::new(WasmValue::from_f32(13.14)));
        let val_f32_cloned = Arc::clone(&val_f32);

        // F64
        let val_f64 = Arc::new(Mutex::new(WasmValue::from_f64(13.14)));
        let val_f64_cloned = Arc::clone(&val_f64);

        // V128
        let val_v128 = Arc::new(Mutex::new(WasmValue::from_v128(1314)));
        let val_v128_cloned = Arc::clone(&val_v128);

        // ExternRef
        let ty = TableType::new(RefType::FuncRef, 10, Some(20));
        let result = Table::create(ty);
        assert!(result.is_ok());
        let mut table = result.unwrap();
        let val_extern_ref = Arc::new(Mutex::new(WasmValue::from_extern_ref(&mut table)));
        let val_extern_ref_cloned = Arc::clone(&val_extern_ref);

        let handle = thread::spawn(move || {
            let result = val_i32_cloned.lock();
            assert!(result.is_ok());
            let val_i32_c = result.unwrap();
            assert_eq!(val_i32_c.ty(), ValType::I32);

            let result = val_i64_cloned.lock();
            assert!(result.is_ok());
            let val_i64_c = result.unwrap();
            assert_eq!(val_i64_c.ty(), ValType::I64);

            let result = val_f32_cloned.lock();
            assert!(result.is_ok());
            let val_f32_c = result.unwrap();
            assert_eq!(val_f32_c.ty(), ValType::F32);

            let result = val_f64_cloned.lock();
            assert!(result.is_ok());
            let val_f64_c = result.unwrap();
            assert_eq!(val_f64_c.ty(), ValType::F64);

            let result = val_v128_cloned.lock();
            assert!(result.is_ok());
            let val_v128_c = result.unwrap();
            assert_eq!(val_v128_c.ty(), ValType::V128);

            let result = val_extern_ref_cloned.lock();
            assert!(result.is_ok());
            let val_extern_ref_c = result.unwrap();
            assert_eq!(val_extern_ref_c.ty(), ValType::ExternRef);
            assert!(val_extern_ref_c.extern_ref::<Table>().is_some());
        });

        handle.join().unwrap();
    }

    #[test]
    #[cfg(all(unix, target_pointer_width = "64"))]
    #[should_panic(expected = "at most u32::MAX bytes")]
    fn test_types_string_past_u32() {
        // SAFETY: zero bytes are valid UTF-8, and their pages are never touched
        let s = unsafe { String::from_utf8_unchecked(vec![0u8; (1 << 32) + 1]) };
        // the C API takes the length as u32, which must not wrap around to 1 byte
        let _ = WasmEdgeString::from(&s);
    }

    #[test]
    fn test_types_string() {
        let s: WasmEdgeString = "hello".into();
        let t: WasmEdgeString = "hello".into();
        assert_eq!(s, t);

        let s: WasmEdgeString = "hello".into();
        let t = String::from(s);
        assert_eq!(t, "hello");

        let s: WasmEdgeString = "hello".into();
        let t: WasmEdgeString = "hello\0".into();
        assert_ne!(s, t);

        let s: WasmEdgeString = "hello\0".into();
        let t = String::from(s);
        assert_eq!(t, "hello\0");

        let s: WasmEdgeString = "he\0llo\0".into();
        let t = String::from(s);
        assert_eq!(t, "he\0llo\0");
    }

    #[test]
    fn test_types_string_send() {
        let s: WasmEdgeString = "hello".into();

        let handle = thread::spawn(move || {
            let t: WasmEdgeString = "hello".into();
            assert_eq!(s, t);
        });

        handle.join().unwrap();
    }

    #[test]
    fn test_types_string_sync() {
        let s: WasmEdgeString = "hello".into();
        let p = Arc::new(Mutex::new(s));

        let s_cloned = Arc::clone(&p);
        let handle = thread::spawn(move || {
            let result = s_cloned.lock();
            assert!(result.is_ok());
            let s = result.unwrap();

            let t: WasmEdgeString = "hello".into();
            assert_eq!(*s, t);
        });

        handle.join().unwrap();
    }
}
