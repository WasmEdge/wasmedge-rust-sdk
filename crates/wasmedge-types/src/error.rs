//! Defines WasmEdge error types.
//!
//! The deprecated names, such as [CoreCommonError::UserDefError], are constants and not variants, so
//! write them with the enum. `use CoreCommonError::*` does not import them, and `UserDefError` alone
//! in a pattern is then a new variable that matches every error.

use crate::ExternalInstanceType;
use thiserror::Error;

/// The error types used by both wasmedge-sys and wasmedge crates.
#[derive(Error, Clone, Debug, PartialEq, Eq)]
pub enum WasmEdgeError {
    // For general operation error
    #[error("{0}")]
    Operation(String),

    // For user-defined error
    #[error("{0}")]
    User(u32),

    /// Errors raised by WasmEdge Core.
    #[error("{0}")]
    Core(#[from] CoreError),

    #[error("Fail to create ImportObj module")]
    ImportObjCreate,
    #[error("Fail to create Executor context")]
    ExecutorCreate,
    #[error("{0}")]
    Store(#[from] StoreError),
    #[error("Fail to create Statistics context")]
    StatisticsCreate,
    #[error("Fail to create Module")]
    ModuleCreate,
    #[error("Fail to create Loader")]
    LoaderCreate,
    #[error("Fail to create Config")]
    ConfigCreate,
    #[error("Fail to create AOT Compiler")]
    CompilerCreate,
    #[error("Fail to create Validator")]
    ValidatorCreate,
    #[error("{0}")]
    Vm(#[from] VmError),

    // instances
    #[error("{0}")]
    Func(#[from] FuncError),
    #[error("Fail to create FuncType")]
    FuncTypeCreate,
    #[error("Execution Timed Out")]
    ExecuteTimeout,
    #[error("{0}")]
    Mem(#[from] MemError),
    #[error("Fail to create MemType")]
    MemTypeCreate,
    #[error("{0}")]
    Global(#[from] GlobalError),
    #[error("Fail to create GlobalType")]
    GlobalTypeCreate,
    #[error("{0}")]
    Table(#[from] TableError),
    #[error("Fail to create TableType")]
    TableTypeCreate,
    #[error("{0}")]
    Import(#[from] ImportError),
    #[error("{0}")]
    Export(#[from] ExportError),
    #[error("{0}")]
    Instance(#[from] InstanceError),
    #[error("{0}")]
    Plugin(#[from] PluginError),

    // std
    #[error("Found an internal 0 byte")]
    FoundNulByte(#[from] std::ffi::NulError),
    #[error("Fail to find a nul byte in the expected position")]
    NotFoundNulByte(#[from] std::ffi::FromBytesWithNulError),
    #[error("Fail to interpret a sequence of u8 as a string")]
    Utf8(#[from] std::str::Utf8Error),
    #[error("Fail to convert a vector of bytes to a string")]
    FromUtf8(#[from] std::string::FromUtf8Error),

    // Windows platform
    #[error("Fail to convert path on Windows: {0}")]
    WindowsPathConversion(String),
}

/// The error types for WasmEdge Function.
#[derive(Error, Clone, Debug, PartialEq, Eq)]
pub enum FuncError {
    #[error("Fail to create Function instance")]
    Create,
    #[error("{0}")]
    CreateBinding(String),
    #[error("Fail to get the function type")]
    Type,
}

/// The error types for WasmEdge Memory.
#[derive(Error, Clone, Debug, PartialEq, Eq)]
pub enum MemError {
    #[error("Fail to create Memory instance")]
    Create,
    #[error("Fail to create shared memory type. The 'max' field must not be None.")]
    CreateSharedType,
    #[error("Fail to get the memory type")]
    Type,
    #[error("Fail to get the const pointer to data")]
    ConstPtr,
    #[error("Fail to get the pointer to data")]
    MutPtr,
    #[error("Fail to convert a raw pointer to a reference")]
    Ptr2Ref,
}

/// The error types for WasmEdge Global.
#[derive(Error, Clone, Debug, PartialEq, Eq)]
pub enum GlobalError {
    #[error("Fail to create Global instance")]
    Create,
    #[error("Fail to get the global type")]
    Type,
    #[error("Trying to set value to a const global variable")]
    ModifyConst,
    #[error("")]
    UnmatchedValType,
}

/// The error types for WasmEdge Table.
#[derive(Error, Clone, Debug, PartialEq, Eq)]
pub enum TableError {
    #[error("Fail to create Table instance")]
    Create,
    #[error("Fail to get the table type")]
    Type,
}

/// The error types for WasmEdge ImportType.
#[derive(Error, Clone, Debug, PartialEq, Eq)]
pub enum ImportError {
    #[error("The expected Import type is {expected:?}, but found {actual:?}")]
    Type {
        expected: ExternalInstanceType,
        actual: ExternalInstanceType,
    },
    #[error("{0}")]
    FuncType(String),
    #[error("{0}")]
    TableType(String),
    #[error("{0}")]
    MemType(String),
    #[error("{0}")]
    GlobalType(String),
}

/// The error types for WasmEdge ExportType.
#[derive(Error, Clone, Debug, PartialEq, Eq)]
pub enum ExportError {
    #[error("The expected Export type is {expected:?}, but found {actual:?}")]
    Type {
        expected: ExternalInstanceType,
        actual: ExternalInstanceType,
    },
    #[error("{0}")]
    FuncType(String),
    #[error("{0}")]
    TableType(String),
    #[error("{0}")]
    MemType(String),
    #[error("{0}")]
    GlobalType(String),
}

/// The error types for WasmEdge Instance.
#[derive(Error, Clone, Debug, PartialEq, Eq)]
pub enum InstanceError {
    #[error("Fail to create Instance context")]
    Create,
    #[error("Fail to create WasiModule context")]
    CreateWasi,
    #[error("Fail to create WasmEdgeProcessModule context")]
    #[deprecated(
        since = "0.7.0",
        note = "WasmEdge 0.18 removed the wasmedge_process plug-in"
    )]
    CreateWasmEdgeProcess,
    #[error("Fail to create ImportModule context")]
    CreateImportModule,
    #[error("Not found the target function ({0})")]
    NotFoundFunc(String),
    #[error("Not found the target table ({0})")]
    NotFoundTable(String),
    #[error("Not found the target memory ({0})")]
    NotFoundMem(String),
    #[error("Not found the target global ({0})")]
    NotFoundGlobal(String),
    #[error("Not found the given mapped Fd/handler")]
    NotFoundMappedFdHandler,
}

/// The error types for WasmEdge plugin.
#[derive(Error, Clone, Debug, PartialEq, Eq)]
pub enum PluginError {
    #[error("Failed to create a plugin instance named '{0}'. Make sure that the plugin instance name is correct.")]
    Create(String),
    #[error("Not found the plugin named '{0}'. Make sure that the plugin name is correct.")]
    NotFound(String),
}

/// The error types for WasmEdge Store.
#[derive(Error, Clone, Debug, PartialEq, Eq)]
pub enum StoreError {
    #[error("Fail to create Store context")]
    Create,
    #[error("Fail to find the target function ({0})")]
    NotFoundFunc(String),
    #[error("Fail to find the target function ({func_name}) in the module ({mod_name})")]
    NotFoundFuncRegistered { func_name: String, mod_name: String },
    #[error("Fail to find the target table ({0})")]
    NotFoundTable(String),
    #[error("Fail to find the target table ({table_name}) in the module ({mod_name})")]
    NotFoundTableRegistered {
        table_name: String,
        mod_name: String,
    },
    #[error("Fail to find the target memory ({0})")]
    NotFoundMem(String),
    #[error("Fail to find the target memory ({mem_name}) in the module ({mod_name})")]
    NotFoundMemRegistered { mem_name: String, mod_name: String },
    #[error("Fail to find the target global ({0})")]
    NotFoundGlobal(String),
    #[error("Fail to find the target global ({global_name}) in the module ({mod_name})")]
    NotFoundGlobalRegistered {
        global_name: String,
        mod_name: String,
    },
    #[error("Not found the target module ({0})")]
    NotFoundModule(String),
    #[error("Not found the active module")]
    NotFoundActiveModule,
}

/// The error types for WasmEdge Vm.
#[derive(Error, Clone, Debug, PartialEq, Eq)]
pub enum VmError {
    #[error("Fail to create Vm context")]
    Create,
    #[error("Fail to create Vm context. It is required to provide a `WasiContext` instance for creating a Vm when the `wasi` config option is enabled.")]
    CreateWithWasiContext,
    #[error("Fail to get the type of the target function ({0})")]
    NotFoundFuncType(String),
    #[error("Fail to get module instance ({0})")]
    NotFoundModule(String),
    #[error("Fail to get Wasi module instance")]
    NotFoundWasiModule,
    #[error("Fail to get WasmEdge_Process module instance")]
    #[deprecated(
        since = "0.7.0",
        note = "WasmEdge 0.18 removed the wasmedge_process plug-in"
    )]
    NotFoundWasmEdgeProcessModule,
    #[error("Fail to get WasiNn module instance")]
    NotFoundWasiNnModule,
    #[error("Fail to get WasiCryptoCommon module instance")]
    NotFoundWasiCryptoCommonModule,
    #[error("Fail to get WasiCryptoAsymmetricCommon module instance")]
    NotFoundWasiCryptoAsymmetricCommonModule,
    #[error("Fail to get WasiCryptoSymmetric module instance")]
    NotFoundWasiCryptoSymmetricModule,
    #[error("Fail to get WasiCryptoKx module instance")]
    NotFoundWasiCryptoKxModule,
    #[error("Fail to get WasiCryptoSignatures module instance")]
    NotFoundWasiCryptoSignaturesModule,
    #[error("Fail to get Store context")]
    NotFoundStore,
    #[error("Fail to get Statistics context")]
    NotFoundStatistics,
    #[error("Fail to get the target ImportModule (name: {0})")]
    NotFoundImportModule(String),
    #[error(
        "Fail to register import module named {0}. Another import module with the same name has already existed."
    )]
    DuplicateImportModule(String),
    #[error(
        "Fail to register module named {0}. Another module instance with the same name has already existed."
    )]
    DuplicateModuleInstance(String),
    #[error("Fail to get Loader context")]
    NotFoundLoader,
    #[error("Fail to get Validator context")]
    NotFoundValidator,
    #[error("Fail to get Executor context")]
    NotFoundExecutor,
    #[error("Try to register an invalid import module")]
    InvalidImportModule,
    #[error("Not found active module instance")]
    NotFoundActiveModule,
}

/// The error types raised by WasmEdge Core.
#[derive(Error, Clone, Debug, PartialEq, Eq)]
pub enum CoreError {
    #[error("{0}")]
    Common(CoreCommonError),
    #[error("{0}")]
    Load(CoreLoadError),
    #[error("{0}")]
    Validation(CoreValidationError),
    #[error("{0}")]
    Instantiation(CoreInstantiationError),
    #[error("{0}")]
    Execution(CoreExecutionError),
    #[error("{0}")]
    Component(CoreComponentError),
    #[error("unknown error code {0}")]
    UnknownError(u32),
}

/// The error type for the common errors from WasmEdge Core.
#[derive(Error, Clone, Debug, PartialEq, Eq)]
pub enum CoreCommonError {
    #[error("process terminated")]
    Terminated,
    #[error("generic runtime error")]
    RuntimeError,
    #[error("cost limit exceeded")]
    CostLimitExceeded,
    #[error("wrong VM workflow")]
    WrongVMWorkflow,
    #[error("wasm function not found")]
    FuncNotFound,
    #[error("AOT runtime is disabled in this build")]
    AOTDisabled,
    #[error("execution interrupted")]
    Interrupted,
    #[error("user defined error code")]
    UserDefinedError,
    #[error("wasm module hasn't passed validation yet")]
    NotValidated,
    #[error("set null value into non-nullable value type")]
    NonNullRequired,
    #[error("set value into const")]
    SetValueToConst,
    #[error("set value type mismatch")]
    SetValueTypeMismatch,
    #[error("invalid AOT/JIT configure")]
    InvalidAOTConfigure,
    #[error("Not implemented instructions in AOT/JIT")]
    AOTNotImpl,
    #[error("Lazy JIT compilation failure")]
    LazyCompilationError,
    #[error("coredump malformed")]
    CoredumpMalformed,
    #[error("coredump mismatch")]
    CoredumpMismatch,
    #[error("coredump state unsupported")]
    CoredumpUnsupported,
    #[error("coredump allocation failed")]
    CoredumpAllocationFailed,
}

#[allow(non_upper_case_globals)]
impl CoreCommonError {
    #[deprecated(since = "0.8.0", note = "renamed to `UserDefinedError`")]
    pub const UserDefError: Self = Self::UserDefinedError;
    #[deprecated(since = "0.8.0", note = "renamed to `SetValueTypeMismatch`")]
    pub const SetValueErrorType: Self = Self::SetValueTypeMismatch;
}

/// The error type for the load phase from WasmEdge Core.
#[derive(Error, Clone, Debug, PartialEq, Eq)]
pub enum CoreLoadError {
    #[error("Invalid file path")]
    IllegalPath,
    #[error("Read error")]
    ReadError,
    #[error("unexpected end")]
    UnexpectedEnd,
    #[error("magic header not detected")]
    MalformedMagic,
    #[error("unknown binary version")]
    MalformedVersion,
    #[error("malformed section id")]
    MalformedSection,
    #[error("section size mismatch")]
    SectionSizeMismatch,
    #[error("length out of bounds")]
    LengthOutOfBounds,
    #[error("unexpected content after last section")]
    JunkSection,
    #[error("function and code section have inconsistent lengths")]
    IncompatibleFuncCode,
    #[error("data count and data section have inconsistent lengths")]
    IncompatibleDataCount,
    #[error("data count section required")]
    DataCountRequired,
    #[error("malformed import kind")]
    MalformedImportKind,
    #[error("malformed export kind")]
    MalformedExportKind,
    #[error("zero byte expected")]
    ZeroByteExpected,
    #[error("malformed mutability")]
    MalformedMutability,
    #[error("too many locals")]
    TooManyLocals,
    #[error("malformed value type")]
    MalformedValType,
    #[error("malformed element type")]
    MalformedElemType,
    #[error("malformed reference type")]
    MalformedRefType,
    #[error("malformed UTF-8 encoding")]
    MalformedUTF8,
    #[error("integer too large")]
    IntegerTooLarge,
    #[error("integer representation too long")]
    IntegerTooLong,
    #[error("illegal opcode")]
    IllegalOpCode,
    #[error("END opcode expected")]
    EndOpCodeExpected,
    #[error("invalid wasm grammar")]
    IllegalGrammar,
    #[error("malformed table")]
    MalformedTable,
    #[error("malformed memop flags")]
    MalformedMemoryOpFlags,
    #[error("malformed limits flags")]
    MalformedLimitFlags,
    #[error("malformed catch flags")]
    MalformedCatchFlags,
    #[error("malformed cast flags")]
    MalformedCastFlags,

    // The WebAssembly text format, which the experimental WAT loader reads
    #[error("illegal character")]
    WatIllegalCharacter,
    #[error("illegal control character")]
    WatIllegalControlChar,
    #[error("illegal escape")]
    WatIllegalEscape,
    #[error("malformed UTF-8 codepoint")]
    WatMalformedCodepoint,
    #[error("unexpected token")]
    WatUnexpectedToken,
    #[error("unknown operator")]
    WatUnknownOperator,
    #[error("unexpected end of input")]
    WatUnexpectedEnd,
    #[error("unclosed string")]
    WatUnclosedString,
    #[error("unclosed comment")]
    WatUnclosedComment,
    #[error("unclosed annotation")]
    WatUnclosedAnnotation,
    #[error("empty annotation id")]
    WatEmptyAnnotationId,
    #[error("empty identifier")]
    WatEmptyIdentifier,
    #[error("malformed number literal")]
    WatMalformedNumber,
    #[error("constant out of range")]
    WatConstantOutOfRange,
    #[error("i32 constant out of range")]
    WatI32ConstOutOfRange,
    #[error("i32 constant")]
    WatI32Constant,
    #[error("i8 constant out of range")]
    WatI8ConstOutOfRange,
    #[error("alignment")]
    WatAlignmentPow2,
    #[error("wrong number of lane indices")]
    WatWrongLaneIndexCount,
    #[error("wrong number of lane literals")]
    WatWrongLaneCount,
    #[error("duplicate identifier")]
    WatDuplicateId,
    #[error("duplicate func")]
    WatDuplicateFunc,
    #[error("duplicate table")]
    WatDuplicateTable,
    #[error("duplicate memory")]
    WatDuplicateMemory,
    #[error("duplicate global")]
    WatDuplicateGlobal,
    #[error("duplicate elem segment")]
    WatDuplicateElem,
    #[error("duplicate data segment")]
    WatDuplicateData,
    #[error("duplicate local")]
    WatDuplicateLocal,
    #[error("duplicate field")]
    WatDuplicateField,
    #[error("unknown identifier")]
    WatUnknownId,
    #[error("unknown label")]
    WatUnknownLabel,
    #[error("unknown type")]
    WatUnknownType,
    #[error("import after function")]
    WatImportAfterFunc,
    #[error("import after table")]
    WatImportAfterTable,
    #[error("import after memory")]
    WatImportAfterMemory,
    #[error("import after global")]
    WatImportAfterGlobal,
    #[error("import after tag")]
    WatImportAfterTag,
    #[error("multiple start sections")]
    WatMultipleStart,
    #[error("result before parameter")]
    WatResultBeforeParam,
    #[error("mismatching label")]
    WatMismatchingLabel,
    #[error("inline function type")]
    WatInlineFuncType,
}

#[allow(non_upper_case_globals)]
impl CoreLoadError {
    #[deprecated(since = "0.8.0", note = "renamed to `ZeroByteExpected`")]
    pub const ExpectedZeroByte: Self = Self::ZeroByteExpected;
    #[deprecated(since = "0.8.0", note = "renamed to `MalformedMutability`")]
    pub const InvalidMut: Self = Self::MalformedMutability;
    #[deprecated(since = "0.8.0", note = "renamed to `EndOpCodeExpected`")]
    pub const ENDCodeExpected: Self = Self::EndOpCodeExpected;
}

/// The error type for the validation phase from WasmEdge Core.
#[derive(Error, Clone, Debug, PartialEq, Eq)]
pub enum CoreValidationError {
    #[error("atomic alignment must be natural")]
    InvalidAlignment,
    #[error("alignment must not be larger than natural")]
    AlignmentTooLarge,
    #[error("type mismatch")]
    TypeMismatch,
    #[error("unknown label")]
    InvalidLabelIdx,
    #[error("unknown local")]
    InvalidLocalIdx,
    #[error("unknown field")]
    InvalidFieldIdx,
    #[error("unknown type")]
    InvalidTypeIdx,
    #[error("unknown function")]
    InvalidFuncIdx,
    #[error("unknown table")]
    InvalidTableIdx,
    #[error("unknown memory")]
    InvalidMemoryIdx,
    #[error("unknown global")]
    InvalidGlobalIdx,
    #[error("unknown tag")]
    InvalidTagIdx,
    #[error("unknown elem segment")]
    InvalidElemIdx,
    #[error("unknown data segment")]
    InvalidDataIdx,
    #[error("undeclared function reference")]
    InvalidRefIdx,
    #[error("constant expression required")]
    ConstExprRequired,
    #[error("duplicate export name")]
    DuplicateExportName,
    #[error("immutable global")]
    ImmutableGlobal,
    #[error("immutable field")]
    ImmutableField,
    #[error("immutable array")]
    ImmutableArray,
    #[error("invalid result arity")]
    InvalidResultArity,
    #[error("multiple tables")]
    MultiTables,
    #[error("multiple memories")]
    MultiMemories,
    #[error("size minimum must not be greater than maximum")]
    InvalidLimit,
    #[error("memory size must be at most 65536 pages (4GiB)")]
    InvalidMemPages,
    #[error("shared memory must have maximum")]
    SharedMemoryNoMax,
    #[error("start function")]
    InvalidStartFunc,
    #[error("invalid lane index")]
    InvalidLaneIdx,
    #[error("uninitialized local")]
    InvalidUninitLocal,
    #[error("field type is not defaultable")]
    InvalidNotDefaultableField,
    #[error("array type is not defaultable")]
    InvalidNotDefaultableArray,
    #[error("field is packed")]
    InvalidPackedField,
    #[error("array is packed")]
    InvalidPackedArray,
    #[error("field is unpacked")]
    InvalidUnpackedField,
    #[error("array is unpacked")]
    InvalidUnpackedArray,
    #[error("invalid br ref type")]
    InvalidBrRefType,
    #[error("array types do not match")]
    ArrayTypesMismatch,
    #[error("array type is not numeric or vector")]
    ArrayTypesNumtypeRequired,
    #[error("sub type")]
    InvalidSubType,
    #[error("multiple supertypes")]
    MultipleSuperTypes,
    #[error("non-empty tag result type")]
    InvalidTagResultType,
    #[error("memory size")]
    InvalidMemPages64,
    #[error("table size")]
    InvalidTableSize64,
    #[error("offset out of range")]
    InvalidOffset,
    #[error("forward use of type")]
    InvalidForwardTypeUse,
    #[error("too many tables")]
    TooManyTables,
    #[error("too many memories")]
    TooManyMemories,
}

#[allow(non_upper_case_globals)]
impl CoreValidationError {
    #[deprecated(since = "0.8.0", note = "renamed to `TypeMismatch`")]
    pub const TypeCheckFailed: Self = Self::TypeMismatch;
    #[deprecated(since = "0.8.0", note = "renamed to `InvalidTypeIdx`")]
    pub const InvalidFuncTypeIdx: Self = Self::InvalidTypeIdx;
    #[deprecated(since = "0.8.0", note = "renamed to `DuplicateExportName`")]
    pub const DupExportName: Self = Self::DuplicateExportName;
}

/// The error type for the instantiation phase from WasmEdge Core.
#[derive(Error, Clone, Debug, PartialEq, Eq)]
pub enum CoreInstantiationError {
    #[error("module name conflict")]
    ModuleNameConflict,
    #[error("incompatible import type")]
    IncompatibleImportType,
    #[error("unknown import")]
    UnknownImport,
    #[error("data segment does not fit")]
    DataSegDoesNotFit,
    #[error("elements segment does not fit")]
    ElemSegDoesNotFit,
}

/// The error type for the execution phase from WasmEdge Core.
#[derive(Error, Clone, Debug, PartialEq, Eq)]
pub enum CoreExecutionError {
    #[error("wrong instance address")]
    WrongInstanceAddress,
    #[error("wrong instance index")]
    WrongInstanceIndex,
    #[error("function signature mismatch")]
    FuncSigMismatch,
    #[error("integer divide by zero")]
    DivideByZero,
    #[error("integer overflow")]
    IntegerOverflow,
    #[error("invalid conversion to integer")]
    InvalidConvToInt,
    #[error("out of bounds table access")]
    TableOutOfBounds,
    #[error("out of bounds memory access")]
    MemoryOutOfBounds,
    #[error("out of bounds array access")]
    ArrayOutOfBounds,
    #[error("unreachable")]
    Unreachable,
    #[error("uninitialized element")]
    UninitializedElement,
    #[error("undefined element")]
    UndefinedElement,
    #[error("indirect call type mismatch")]
    IndirectCallTypeMismatch,
    #[error("host function failed")]
    HostFuncFailed,
    #[error("reference type mismatch")]
    RefTypeMismatch,
    #[error("unaligned atomic")]
    UnalignedAtomicAccess,
    #[error("expected shared memory")]
    SharedMemoryExpected,
    #[error("null reference")]
    CastNullToNonNull,
    #[error("null function reference")]
    AccessNullFunc,
    #[error("null structure reference")]
    AccessNullStruct,
    #[error("null array reference")]
    AccessNullArray,
    #[error("null i31 reference")]
    AccessNullI31,
    #[error("null exception reference")]
    AccessNullException,
    #[error("cast failure")]
    CastFailed,
    #[error("uncaught exception")]
    UncaughtException,
    #[error("pending exception")]
    PendingException,
    #[error("call stack exhausted")]
    CallStackExhausted,
    #[error("allocation failed")]
    AllocationFailed,
}

#[allow(non_upper_case_globals)]
impl CoreExecutionError {
    #[deprecated(since = "0.8.0", note = "renamed to `SharedMemoryExpected`")]
    pub const ExpectSharedMemory: Self = Self::SharedMemoryExpected;
}

/// The error type for the component model phase from WasmEdge Core.
#[derive(Error, Clone, Debug, PartialEq, Eq)]
pub enum CoreComponentError {
    #[error("malformed sort")]
    ComponentMalformedSort,
    #[error("malformed alias target")]
    ComponentMalformedAliasTarget,
    #[error("malformed core instance")]
    ComponentMalformedCoreInstance,
    #[error("malformed instance")]
    ComponentMalformedInstance,
    #[error("malformed defined type")]
    ComponentMalformedDefinedType,
    #[error("malformed variant type")]
    ComponentMalformedVariantType,
    #[error("malformed canonical")]
    ComponentMalformedCanonical,
    #[error("unknown canonical option")]
    ComponentUnknownCanonOption,
    #[error("malformed name")]
    ComponentMalformedName,
    #[error("component model (loader) not implemented")]
    ComponentNotImplLoader,
    #[error("component nesting level exceeded")]
    ComponentNestLevelExceeded,
    #[error("non-zero reserved byte")]
    ComponentNonZeroReservedByte,
    #[error("duplicate 'implements' option in name")]
    ComponentDuplicateImplements,
    #[error("duplicate 'version-suffix' option in name")]
    ComponentDuplicateVersionSuffix,
    #[error("duplicate 'external-id' option in name")]
    ComponentDuplicateExternalId,
}

/// The error type for the host function definition.
#[derive(Error, Clone, Debug, PartialEq, Eq)]
pub enum HostFuncError {
    #[error("User error: {0}")]
    User(u32),
    #[error("Runtime error: {0}")]
    Runtime(u32),
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    #[allow(deprecated)]
    fn test_renamed_errors_keep_their_old_names() {
        assert_eq!(
            CoreCommonError::SetValueErrorType,
            CoreCommonError::SetValueTypeMismatch
        );
        assert_eq!(
            CoreCommonError::UserDefError,
            CoreCommonError::UserDefinedError
        );
        assert_eq!(
            CoreLoadError::ExpectedZeroByte,
            CoreLoadError::ZeroByteExpected
        );
        assert_eq!(
            CoreLoadError::InvalidMut,
            CoreLoadError::MalformedMutability
        );
        assert_eq!(
            CoreLoadError::ENDCodeExpected,
            CoreLoadError::EndOpCodeExpected
        );
        assert_eq!(
            CoreValidationError::TypeCheckFailed,
            CoreValidationError::TypeMismatch
        );
        assert_eq!(
            CoreValidationError::InvalidFuncTypeIdx,
            CoreValidationError::InvalidTypeIdx
        );
        assert_eq!(
            CoreValidationError::DupExportName,
            CoreValidationError::DuplicateExportName
        );
        assert_eq!(
            CoreExecutionError::ExpectSharedMemory,
            CoreExecutionError::SharedMemoryExpected
        );

        // an old name, written with its enum, still works as a pattern, by value and by reference
        let err = WasmEdgeError::Core(CoreError::Common(CoreCommonError::UserDefinedError));
        assert!(matches!(
            &err,
            WasmEdgeError::Core(CoreError::Common(CoreCommonError::UserDefError))
        ));
        assert!(matches!(
            err,
            WasmEdgeError::Core(CoreError::Common(CoreCommonError::UserDefError))
        ));
    }
}
