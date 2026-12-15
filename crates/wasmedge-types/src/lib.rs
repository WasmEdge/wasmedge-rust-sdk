#![doc(
    html_logo_url = "https://github.com/cncf/artwork/blob/master/projects/wasm-edge-runtime/icon/color/wasm-edge-runtime-icon-color.png?raw=true",
    html_favicon_url = "https://raw.githubusercontent.com/cncf/artwork/49169bdbc88a7ce3c4a722c641cc2d548bd5c340/projects/wasm-edge-runtime/icon/color/wasm-edge-runtime-icon-color.svg"
)]

//! The [wasmedge-types](https://crates.io/crates/wasmedge-types) crate defines a group of common data structures used by both [wasmedge-sdk](https://crates.io/crates/wasmedge-sdk) and [wasmedge-sys](https://crates.io/crates/wasmedge-sys) crates.
//!
//! See also
//!
//! * [WasmEdge Runtime](https://wasmedge.org/)

pub mod error;

/// Defines WasmEdge reference types.
#[derive(Debug, Copy, Clone, Eq, PartialEq)]
pub enum RefType {
    /// Refers to the infinite union of all references to host functions, regardless of their function types.
    FuncRef,

    /// Refers to the infinite union of all references to objects and that can be passed into WebAssembly under this type.
    ExternRef,
}

impl From<ValType> for RefType {
    fn from(value: ValType) -> Self {
        match value {
            ValType::FuncRef => RefType::FuncRef,
            ValType::ExternRef => RefType::ExternRef,
            _ => panic!("[wasmedge-types] Invalid WasmEdge_RefType: {value:#X?}"),
        }
    }
}

impl From<RefType> for ValType {
    fn from(value: RefType) -> Self {
        match value {
            RefType::FuncRef => ValType::FuncRef,
            RefType::ExternRef => ValType::ExternRef,
        }
    }
}

/// Defines WasmEdge value types.
#[derive(Debug, Copy, Clone, Eq, PartialEq)]
pub enum ValType {
    /// 32-bit integer.
    ///
    /// Integers are not inherently signed or unsigned, their interpretation is determined by individual operations.
    I32,
    /// 64-bit integer.
    ///
    /// Integers are not inherently signed or unsigned, their interpretation is determined by individual operations.
    I64,
    /// 32-bit floating-point data as defined by the [IEEE 754-2019](https://ieeexplore.ieee.org/document/8766229).
    F32,
    /// 64-bit floating-point data as defined by the [IEEE 754-2019](https://ieeexplore.ieee.org/document/8766229).
    F64,
    /// 128-bit vector of packed integer or floating-point data.
    ///
    /// The packed data can be interpreted as signed or unsigned integers, single or double precision floating-point
    /// values, or a single 128 bit type. The interpretation is determined by individual operations.
    V128,
    /// A reference to a host function.
    FuncRef,
    /// A reference to object.
    ExternRef,
    /// A reference that unsupported by c-api.
    UnsupportedRef,
}

/// Defines the mutability property of WasmEdge Global variables.
///
/// `Mutability` determines the mutability property of a WasmEdge Global variable is either mutable or immutable.
#[derive(Debug, Copy, Clone, Eq, PartialEq)]
pub enum Mutability {
    /// Identifies an immutable global variable.
    Const,
    /// Identifies a mutable global variable.
    Var,
}
impl From<u32> for Mutability {
    fn from(value: u32) -> Self {
        match value {
            0 => Mutability::Const,
            1 => Mutability::Var,
            _ => panic!("[wasmedge-types] Invalid WasmEdge_Mutability: {value:#X}"),
        }
    }
}
impl From<Mutability> for u32 {
    fn from(value: Mutability) -> Self {
        match value {
            Mutability::Const => 0,
            Mutability::Var => 1,
        }
    }
}
impl From<i32> for Mutability {
    fn from(value: i32) -> Self {
        match value {
            0 => Mutability::Const,
            1 => Mutability::Var,
            _ => panic!("[wasmedge-types] Invalid WasmEdge_Mutability: {value:#X}"),
        }
    }
}
impl From<Mutability> for i32 {
    fn from(value: Mutability) -> Self {
        match value {
            Mutability::Const => 0,
            Mutability::Var => 1,
        }
    }
}

/// Defines WasmEdge AOT compiler optimization level.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CompilerOptimizationLevel {
    /// Disable as many optimizations as possible.
    O0,

    /// Optimize quickly without destroying debuggability.
    O1,

    /// Optimize for fast execution as much as possible without triggering significant incremental compile time or code size growth.
    O2,

    ///  Optimize for fast execution as much as possible.
    O3,

    ///  Optimize for small code size as much as possible without triggering
    ///  significant incremental compile time or execution time slowdowns.
    Os,

    /// Optimize for small code size as much as possible.
    Oz,
}
impl From<u32> for CompilerOptimizationLevel {
    fn from(val: u32) -> CompilerOptimizationLevel {
        match val {
            0 => CompilerOptimizationLevel::O0,
            1 => CompilerOptimizationLevel::O1,
            2 => CompilerOptimizationLevel::O2,
            3 => CompilerOptimizationLevel::O3,
            4 => CompilerOptimizationLevel::Os,
            5 => CompilerOptimizationLevel::Oz,
            _ => panic!("Unknown CompilerOptimizationLevel value: {val}"),
        }
    }
}
impl From<CompilerOptimizationLevel> for u32 {
    fn from(val: CompilerOptimizationLevel) -> u32 {
        match val {
            CompilerOptimizationLevel::O0 => 0,
            CompilerOptimizationLevel::O1 => 1,
            CompilerOptimizationLevel::O2 => 2,
            CompilerOptimizationLevel::O3 => 3,
            CompilerOptimizationLevel::Os => 4,
            CompilerOptimizationLevel::Oz => 5,
        }
    }
}
impl From<i32> for CompilerOptimizationLevel {
    fn from(val: i32) -> CompilerOptimizationLevel {
        match val {
            0 => CompilerOptimizationLevel::O0,
            1 => CompilerOptimizationLevel::O1,
            2 => CompilerOptimizationLevel::O2,
            3 => CompilerOptimizationLevel::O3,
            4 => CompilerOptimizationLevel::Os,
            5 => CompilerOptimizationLevel::Oz,
            _ => panic!("Unknown CompilerOptimizationLevel value: {val}"),
        }
    }
}
impl From<CompilerOptimizationLevel> for i32 {
    fn from(val: CompilerOptimizationLevel) -> i32 {
        match val {
            CompilerOptimizationLevel::O0 => 0,
            CompilerOptimizationLevel::O1 => 1,
            CompilerOptimizationLevel::O2 => 2,
            CompilerOptimizationLevel::O3 => 3,
            CompilerOptimizationLevel::Os => 4,
            CompilerOptimizationLevel::Oz => 5,
        }
    }
}

/// Defines WasmEdge AOT compiler output binary format.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CompilerOutputFormat {
    /// Native dynamic library format.
    Native,

    /// WebAssembly with AOT compiled codes in custom sections.
    Wasm,
}
impl From<u32> for CompilerOutputFormat {
    fn from(val: u32) -> CompilerOutputFormat {
        match val {
            0 => CompilerOutputFormat::Native,
            1 => CompilerOutputFormat::Wasm,
            _ => panic!("Unknown CompilerOutputFormat value: {val}"),
        }
    }
}
impl From<CompilerOutputFormat> for u32 {
    fn from(val: CompilerOutputFormat) -> u32 {
        match val {
            CompilerOutputFormat::Native => 0,
            CompilerOutputFormat::Wasm => 1,
        }
    }
}
impl From<i32> for CompilerOutputFormat {
    fn from(val: i32) -> CompilerOutputFormat {
        match val {
            0 => CompilerOutputFormat::Native,
            1 => CompilerOutputFormat::Wasm,
            _ => panic!("Unknown CompilerOutputFormat value: {val}"),
        }
    }
}
impl From<CompilerOutputFormat> for i32 {
    fn from(val: CompilerOutputFormat) -> i32 {
        match val {
            CompilerOutputFormat::Native => 0,
            CompilerOutputFormat::Wasm => 1,
        }
    }
}

/// Defines the execution mode of the WasmEdge runtime.
///
/// Since WasmEdge 0.17.0, the runtime no longer executes the AOT-compiled
/// code embedded in a WASM file by default for safety reasons. The execution
/// mode must be set explicitly to enable the AOT execution.
///
/// JIT support is not designed yet in `wasmedge-sys` and `wasmedge-sdk`:
/// WasmEdge compiles in the JIT mode only through its VM API (`WasmEdge_VM*`),
/// which neither crate uses, so their executor interprets the WASM in that
/// mode. [RunMode::Jit] exists, but is deprecated because it cannot be used
/// until that support is designed.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum RunMode {
    /// Executes WASM in the interpreter. AOT-compiled code embedded in a WASM
    /// file is ignored. This is the default mode.
    #[default]
    Interpreter,

    /// Executes WASM with the just-in-time compiler, once JIT support is
    /// designed. Until then, only the WasmEdge VM API compiles in this mode,
    /// and an executor interprets the WASM.
    #[deprecated(
        since = "0.7.0",
        note = "JIT support is not designed yet, so this mode cannot be used: WasmEdge compiles in the JIT mode only through its VM API, which wasmedge-sys and wasmedge-sdk do not wrap, and the WASM is interpreted"
    )]
    Jit,

    /// Executes the AOT-compiled code. This is the only mode that loads AOT
    /// custom sections from a universal WASM file or `dlopen`s a
    /// shared-library WASM artifact.
    Aot,
}
#[allow(deprecated)]
impl From<u32> for RunMode {
    fn from(val: u32) -> RunMode {
        match val {
            0 => RunMode::Interpreter,
            1 => RunMode::Jit,
            2 => RunMode::Aot,
            _ => panic!("Unknown RunMode value: {val}"),
        }
    }
}
#[allow(deprecated)]
impl From<RunMode> for u32 {
    fn from(val: RunMode) -> u32 {
        match val {
            RunMode::Interpreter => 0,
            RunMode::Jit => 1,
            RunMode::Aot => 2,
        }
    }
}
#[allow(deprecated)]
impl From<i32> for RunMode {
    fn from(val: i32) -> RunMode {
        match val {
            0 => RunMode::Interpreter,
            1 => RunMode::Jit,
            2 => RunMode::Aot,
            _ => panic!("Unknown RunMode value: {val}"),
        }
    }
}
#[allow(deprecated)]
impl From<RunMode> for i32 {
    fn from(val: RunMode) -> i32 {
        match val {
            RunMode::Interpreter => 0,
            RunMode::Jit => 1,
            RunMode::Aot => 2,
        }
    }
}

/// Defines the WebAssembly standard versions.
///
/// A standard selects the preset of WebAssembly proposals that belong to that
/// version of the specification. Applying a standard to a configuration resets
/// the enabled proposals to exactly that preset.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WasmStandard {
    /// WebAssembly 1.0: the MVP plus the `ImportExportMutGlobals` proposal.
    Wasm1,

    /// WebAssembly 2.0: WASM 1.0 plus the `NonTrapFloatToIntConversions`,
    /// `SignExtensionOperators`, `MultiValue`, `BulkMemoryOperations`,
    /// `ReferenceTypes`, and `SIMD` proposals.
    Wasm2,

    /// WebAssembly 3.0: WASM 2.0 plus the `TailCall`, `ExtendedConst`,
    /// `FunctionReferences`, `GC`, `MultiMemories`, `RelaxSIMD`,
    /// `ExceptionHandling`, and `Memory64` proposals.
    Wasm3,
}
impl From<u32> for WasmStandard {
    fn from(val: u32) -> WasmStandard {
        match val {
            0 => WasmStandard::Wasm1,
            1 => WasmStandard::Wasm2,
            2 => WasmStandard::Wasm3,
            _ => panic!("Unknown WasmStandard value: {val}"),
        }
    }
}
impl From<WasmStandard> for u32 {
    fn from(val: WasmStandard) -> u32 {
        match val {
            WasmStandard::Wasm1 => 0,
            WasmStandard::Wasm2 => 1,
            WasmStandard::Wasm3 => 2,
        }
    }
}
impl From<i32> for WasmStandard {
    fn from(val: i32) -> WasmStandard {
        match val {
            0 => WasmStandard::Wasm1,
            1 => WasmStandard::Wasm2,
            2 => WasmStandard::Wasm3,
            _ => panic!("Unknown WasmStandard value: {val}"),
        }
    }
}
impl From<WasmStandard> for i32 {
    fn from(val: WasmStandard) -> i32 {
        match val {
            WasmStandard::Wasm1 => 0,
            WasmStandard::Wasm2 => 1,
            WasmStandard::Wasm3 => 2,
        }
    }
}

/// Defines WasmEdge host module registration enum.
///
/// No API takes it: since WasmEdge 0.12, `Wasi` is the only host registration of the C API,
/// WASI is created with `WasiModule::create`, and plug-ins are loaded with `PluginManager`.
#[deprecated(
    since = "0.7.0",
    note = "no API takes it: WASI is created with WasiModule::create, and plug-ins are loaded with PluginManager"
)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum HostRegistration {
    Wasi,
    #[deprecated(
        since = "0.7.0",
        note = "WasmEdge has no wasmedge_process host registration, and WasmEdge 0.18 removed the wasmedge_process plug-in"
    )]
    WasmEdgeProcess,
    WasiNn,
    WasiCryptoCommon,
    WasiCryptoAsymmetricCommon,
    WasiCryptoKx,
    WasiCryptoSignatures,
    WasiCryptoSymmetric,
}
#[allow(deprecated)]
impl From<u32> for HostRegistration {
    fn from(val: u32) -> Self {
        match val {
            0 => HostRegistration::Wasi,
            1 => HostRegistration::WasmEdgeProcess,
            2 => HostRegistration::WasiNn,
            3 => HostRegistration::WasiCryptoCommon,
            4 => HostRegistration::WasiCryptoAsymmetricCommon,
            5 => HostRegistration::WasiCryptoKx,
            6 => HostRegistration::WasiCryptoSignatures,
            7 => HostRegistration::WasiCryptoSymmetric,
            _ => panic!("Unknown WasmEdge_HostRegistration value: {val}"),
        }
    }
}
#[allow(deprecated)]
impl From<HostRegistration> for u32 {
    fn from(val: HostRegistration) -> u32 {
        match val {
            HostRegistration::Wasi => 0,
            HostRegistration::WasmEdgeProcess => 1,
            HostRegistration::WasiNn => 2,
            HostRegistration::WasiCryptoCommon => 3,
            HostRegistration::WasiCryptoAsymmetricCommon => 4,
            HostRegistration::WasiCryptoKx => 5,
            HostRegistration::WasiCryptoSignatures => 6,
            HostRegistration::WasiCryptoSymmetric => 7,
        }
    }
}

/// Defines the type of external WasmEdge instances.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ExternalInstanceType {
    /// A WasmEdge instance that is a WasmEdge Func.
    Func(FuncType),
    /// A WasmEdge instance that is a WasmEdge Table.
    Table(TableType),
    /// A WasmEdge instance that is a WasmEdge Memory.
    Memory(MemoryType),
    /// A WasmEdge instance that is a WasmEdge Global.
    Global(GlobalType),
}
impl From<u32> for ExternalInstanceType {
    fn from(value: u32) -> Self {
        match value {
            0 => ExternalInstanceType::Func(FuncType::default()),
            1 => ExternalInstanceType::Table(TableType::default()),
            2 => ExternalInstanceType::Memory(MemoryType::default()),
            3 => ExternalInstanceType::Global(GlobalType::default()),
            _ => panic!("[wasmedge-types] Invalid WasmEdge_ExternalType: {value:#X}",),
        }
    }
}
impl From<i32> for ExternalInstanceType {
    fn from(value: i32) -> Self {
        match value {
            0 => ExternalInstanceType::Func(FuncType::default()),
            1 => ExternalInstanceType::Table(TableType::default()),
            2 => ExternalInstanceType::Memory(MemoryType::default()),
            3 => ExternalInstanceType::Global(GlobalType::default()),
            _ => panic!("[wasmedge-types] Invalid WasmEdge_ExternalType: {value:#X}",),
        }
    }
}
impl std::fmt::Display for ExternalInstanceType {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let message = match self {
            ExternalInstanceType::Func(_) => "function",
            ExternalInstanceType::Table(_) => "table",
            ExternalInstanceType::Memory(_) => "memory",
            ExternalInstanceType::Global(_) => "global",
        };
        write!(f, "{message}")
    }
}

/// Struct of WasmEdge FuncType.
///
/// A [FuncType] is used to declare the types of the parameters and return values of a WasmEdge Func to be created.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct FuncType {
    args: Vec<ValType>,
    returns: Vec<ValType>,
}
impl FuncType {
    /// Creates a new [FuncType] with the given types of arguments and returns.
    ///
    /// # Arguments
    ///
    /// * `args` - A vector of [ValType]s that represent the types of the arguments.
    ///
    /// * `returns` - A vector of [ValType]s that represent the types of the returns.
    pub fn new(args: Vec<ValType>, returns: Vec<ValType>) -> Self {
        Self { args, returns }
    }

    /// Returns the types of the arguments of a host function.
    pub fn args(&self) -> &[ValType] {
        &self.args
    }

    /// Returns the number of the arguments of a host function.
    pub fn args_len(&self) -> usize {
        self.args.len()
    }

    /// Returns the types of the returns of a host function.
    pub fn returns(&self) -> &[ValType] {
        &self.returns
    }

    /// Returns the number of the returns of a host function.
    pub fn returns_len(&self) -> usize {
        self.returns.len()
    }
}

/// Struct of WasmEdge TableType.
///
/// A [TableType] is used to declare the element type and the size range of a WasmEdge Table to be created.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TableType {
    elem_ty: RefType,
    min: u64,
    max: Option<u64>,
    is_64bit: bool,
}
impl TableType {
    /// Creates a new [TableType] of a table indexed by `i32`, with the given element type and the
    /// size range.
    ///
    /// # Arguments
    ///
    /// * `elem_ty` - The element type of the table to be created.
    ///
    /// * `min` - The minimum size of the table to be created.
    ///
    /// * `max` - The maximum size of the table to be created.
    pub fn new(elem_ty: RefType, min: u64, max: Option<u64>) -> Self {
        Self {
            elem_ty,
            min,
            max,
            is_64bit: false,
        }
    }

    /// Creates a new [TableType] of a table indexed by `i64`, which the memory64 proposal adds,
    /// with the given element type and the size range.
    ///
    /// # Arguments
    ///
    /// * `elem_ty` - The element type of the table to be created.
    ///
    /// * `min` - The minimum size of the table to be created.
    ///
    /// * `max` - The maximum size of the table to be created.
    pub fn new_64bit(elem_ty: RefType, min: u64, max: Option<u64>) -> Self {
        Self {
            elem_ty,
            min,
            max,
            is_64bit: true,
        }
    }

    /// Returns the element type defined in the [TableType].
    pub fn elem_ty(&self) -> RefType {
        self.elem_ty
    }

    /// Returns the minimum size defined in the [TableType].
    pub fn minimum(&self) -> u64 {
        self.min
    }

    /// Returns the maximum size defined in the [TableType].
    pub fn maximum(&self) -> Option<u64> {
        self.max
    }

    /// Returns whether the table is indexed by `i64`.
    pub fn is_64bit(&self) -> bool {
        self.is_64bit
    }
}
impl Default for TableType {
    fn default() -> Self {
        Self::new(RefType::FuncRef, 0, None)
    }
}

/// Struct of WasmEdge MemoryType.
///
/// A [MemoryType] is used to declare the size range of a WasmEdge Memory to be created.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct MemoryType {
    min: u64,
    max: Option<u64>,
    shared: bool,
    is_64bit: bool,
}
impl MemoryType {
    /// Creates a new [MemoryType] of a memory addressed by `i32`, with the given size range in
    /// pages.
    ///
    /// # Arguments
    ///
    /// * `min` - The minimum size of the memory to be created.
    ///
    /// * `max` - The maximum size of the memory to be created. If `shared` is set to true, `max` must be set.
    ///
    /// * `shared` - Enables shared memory if true.
    pub fn new(min: u64, max: Option<u64>, shared: bool) -> WasmEdgeResult<Self> {
        Self::create(min, max, shared, false)
    }

    /// Creates a new [MemoryType] of a memory addressed by `i64`, which the memory64 proposal
    /// adds, with the given size range in pages.
    ///
    /// # Arguments
    ///
    /// * `min` - The minimum size of the memory to be created.
    ///
    /// * `max` - The maximum size of the memory to be created. If `shared` is set to true, `max` must be set.
    ///
    /// * `shared` - Enables shared memory if true.
    pub fn new_64bit(min: u64, max: Option<u64>, shared: bool) -> WasmEdgeResult<Self> {
        Self::create(min, max, shared, true)
    }

    fn create(min: u64, max: Option<u64>, shared: bool, is_64bit: bool) -> WasmEdgeResult<Self> {
        if shared && max.is_none() {
            return Err(Box::new(error::WasmEdgeError::Mem(
                error::MemError::CreateSharedType,
            )));
        }
        Ok(Self {
            min,
            max,
            shared,
            is_64bit,
        })
    }

    /// Returns the minimum size defined in the [MemoryType].
    pub fn minimum(&self) -> u64 {
        self.min
    }

    /// Returns the maximum size defined in the [MemoryType].
    pub fn maximum(&self) -> Option<u64> {
        self.max
    }

    /// Returns whether the memory is shared.
    pub fn shared(&self) -> bool {
        self.shared
    }

    /// Returns whether the memory is addressed by `i64`.
    pub fn is_64bit(&self) -> bool {
        self.is_64bit
    }
}

/// Struct of WasmEdge GlobalType.
///
/// A [GlobalType] is used to declare the type of a WasmEdge Global to be created.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GlobalType {
    ty: ValType,
    mutability: Mutability,
}
impl GlobalType {
    /// Creates a new [GlobalType] with the given value type and mutability.
    ///
    /// # Arguments
    ///
    /// * `ty` - The value type of the global to be created.
    ///
    /// * `mutability` - The value mutability property of the global to be created.
    pub fn new(ty: ValType, mutability: Mutability) -> Self {
        Self { ty, mutability }
    }

    /// Returns the value type defined in the [GlobalType].
    pub fn value_ty(&self) -> ValType {
        self.ty
    }

    /// Returns the value mutability property defined in the [GlobalType].
    pub fn mutability(&self) -> Mutability {
        self.mutability
    }
}
impl Default for GlobalType {
    fn default() -> Self {
        Self {
            ty: ValType::I32,
            mutability: Mutability::Var,
        }
    }
}

/// Parses in-memory bytes as either the [WebAssembly Text format](http://webassembly.github.io/spec/core/text/index.html), or a binary WebAssembly module.
pub use wat::parse_bytes as wat2wasm;

/// The WasmEdge result type.
pub type WasmEdgeResult<T> = Result<T, Box<error::WasmEdgeError>>;

/// This is a workaround solution to the [`never`](https://doc.rust-lang.org/std/primitive.never.html) type in Rust. It will be replaced by `!` once it is stable.
#[derive(Debug, Clone)]
pub enum NeverType {}
unsafe impl Send for NeverType {}
unsafe impl Sync for NeverType {}
