//! Defines the versioning and logging functions.

use crate::{
    ffi::{self, WasmEdge_Result, WasmEdge_ResultGetCode, WasmEdge_ResultOK},
    WasmEdgeResult,
};
use std::{
    ffi::{CStr, CString},
    path::Path,
};
use wasmedge_types::error::{
    CoreCommonError, CoreComponentError, CoreError, CoreExecutionError, CoreInstantiationError,
    CoreLoadError, CoreValidationError, WasmEdgeError,
};

#[cfg(unix)]
pub(crate) fn path_to_cstring(path: &Path) -> WasmEdgeResult<CString> {
    use std::os::unix::ffi::OsStrExt;
    CString::new(path.as_os_str().as_bytes())
        .map_err(|err| Box::new(WasmEdgeError::FoundNulByte(err)))
}

#[cfg(windows)]
pub(crate) fn path_to_cstring(path: &Path) -> WasmEdgeResult<CString> {
    match path.to_str() {
        Some(s) => CString::new(s).map_err(|err| Box::new(WasmEdgeError::FoundNulByte(err))),
        None => Err(Box::new(WasmEdgeError::WindowsPathConversion(
            path.to_string_lossy().to_string(),
        ))),
    }
}

/// Logs the debug information.
pub fn log_debug_info() {
    unsafe { ffi::WasmEdge_LogSetDebugLevel() }
}

/// Logs the error information.
pub fn log_error_info() {
    unsafe { ffi::WasmEdge_LogSetErrorLevel() }
}

/// Sets the logging system off.
pub fn log_off() {
    unsafe { ffi::WasmEdge_LogOff() }
}

// Checks the result of a `FFI` function.
pub(crate) fn check(result: WasmEdge_Result) -> WasmEdgeResult<()> {
    let category = unsafe { ffi::WasmEdge_ResultGetCategory(result) };
    let code = unsafe {
        if !WasmEdge_ResultOK(result) {
            WasmEdge_ResultGetCode(result)
        } else {
            0u32
        }
    } as ffi::WasmEdge_ErrCode;

    match category {
        ffi::WasmEdge_ErrCategory_UserLevelError => Err(Box::new(WasmEdgeError::User(code as _))),
        ffi::WasmEdge_ErrCategory_WASM => gen_runtime_error(code),
        _ => panic!("Invalid category value: {category}"),
    }
}

/// Returns the items that a C list function `fill` writes into room for `len` of them.
///
/// Such a function returns how many items there are, which can differ from `len`, and writes
/// only the first of them that fit, so the list holds no more than both.
///
/// # Safety
///
/// `fill` must write no more than `len` items at the pointer it is given, and initialize the
/// first `len.min(n)` of them, where `n` is what it returns.
pub(crate) unsafe fn list<T>(len: u32, fill: impl FnOnce(*mut T, u32) -> u32) -> Vec<T> {
    let mut items = Vec::with_capacity(len as usize);
    let count = fill(items.as_mut_ptr(), len).min(len);
    items.set_len(count as usize);
    items
}

fn gen_runtime_error(code: ffi::WasmEdge_ErrCode) -> WasmEdgeResult<()> {
    match code {
        // Success or terminated (exit and return success)
        ffi::WasmEdge_ErrCode_Success => Ok(()),
        ffi::WasmEdge_ErrCode_Terminated => Err(Box::new(WasmEdgeError::Core(CoreError::Common(
            CoreCommonError::Terminated,
        )))),
        // Common errors
        ffi::WasmEdge_ErrCode_RuntimeError => Err(Box::new(WasmEdgeError::Core(
            CoreError::Common(CoreCommonError::RuntimeError),
        ))),
        ffi::WasmEdge_ErrCode_CostLimitExceeded => Err(Box::new(WasmEdgeError::Core(
            CoreError::Common(CoreCommonError::CostLimitExceeded),
        ))),
        ffi::WasmEdge_ErrCode_WrongVMWorkflow => Err(Box::new(WasmEdgeError::Core(
            CoreError::Common(CoreCommonError::WrongVMWorkflow),
        ))),
        ffi::WasmEdge_ErrCode_FuncNotFound => Err(Box::new(WasmEdgeError::Core(
            CoreError::Common(CoreCommonError::FuncNotFound),
        ))),
        ffi::WasmEdge_ErrCode_AOTDisabled => Err(Box::new(WasmEdgeError::Core(CoreError::Common(
            CoreCommonError::AOTDisabled,
        )))),
        ffi::WasmEdge_ErrCode_Interrupted => Err(Box::new(WasmEdgeError::Core(CoreError::Common(
            CoreCommonError::Interrupted,
        )))),
        ffi::WasmEdge_ErrCode_NotValidated => Err(Box::new(WasmEdgeError::Core(
            CoreError::Common(CoreCommonError::NotValidated),
        ))),
        ffi::WasmEdge_ErrCode_NonNullRequired => Err(Box::new(WasmEdgeError::Core(
            CoreError::Common(CoreCommonError::NonNullRequired),
        ))),
        ffi::WasmEdge_ErrCode_SetValueToConst => Err(Box::new(WasmEdgeError::Core(
            CoreError::Common(CoreCommonError::SetValueToConst),
        ))),
        ffi::WasmEdge_ErrCode_SetValueTypeMismatch => Err(Box::new(WasmEdgeError::Core(
            CoreError::Common(CoreCommonError::SetValueTypeMismatch),
        ))),
        ffi::WasmEdge_ErrCode_UserDefinedError => Err(Box::new(WasmEdgeError::Core(
            CoreError::Common(CoreCommonError::UserDefinedError),
        ))),
        ffi::WasmEdge_ErrCode_InvalidAOTConfigure => Err(Box::new(WasmEdgeError::Core(
            CoreError::Common(CoreCommonError::InvalidAOTConfigure),
        ))),
        ffi::WasmEdge_ErrCode_AOTNotImpl => Err(Box::new(WasmEdgeError::Core(CoreError::Common(
            CoreCommonError::AOTNotImpl,
        )))),
        ffi::WasmEdge_ErrCode_LazyCompilationError => Err(Box::new(WasmEdgeError::Core(
            CoreError::Common(CoreCommonError::LazyCompilationError),
        ))),
        ffi::WasmEdge_ErrCode_CoredumpMalformed => Err(Box::new(WasmEdgeError::Core(
            CoreError::Common(CoreCommonError::CoredumpMalformed),
        ))),
        ffi::WasmEdge_ErrCode_CoredumpMismatch => Err(Box::new(WasmEdgeError::Core(
            CoreError::Common(CoreCommonError::CoredumpMismatch),
        ))),
        ffi::WasmEdge_ErrCode_CoredumpUnsupported => Err(Box::new(WasmEdgeError::Core(
            CoreError::Common(CoreCommonError::CoredumpUnsupported),
        ))),
        ffi::WasmEdge_ErrCode_CoredumpAllocationFailed => Err(Box::new(WasmEdgeError::Core(
            CoreError::Common(CoreCommonError::CoredumpAllocationFailed),
        ))),

        // Load phase
        ffi::WasmEdge_ErrCode_IllegalPath => Err(Box::new(WasmEdgeError::Core(CoreError::Load(
            CoreLoadError::IllegalPath,
        )))),
        ffi::WasmEdge_ErrCode_ReadError => Err(Box::new(WasmEdgeError::Core(CoreError::Load(
            CoreLoadError::ReadError,
        )))),
        ffi::WasmEdge_ErrCode_UnexpectedEnd => Err(Box::new(WasmEdgeError::Core(CoreError::Load(
            CoreLoadError::UnexpectedEnd,
        )))),
        ffi::WasmEdge_ErrCode_MalformedMagic => Err(Box::new(WasmEdgeError::Core(
            CoreError::Load(CoreLoadError::MalformedMagic),
        ))),
        ffi::WasmEdge_ErrCode_MalformedVersion => Err(Box::new(WasmEdgeError::Core(
            CoreError::Load(CoreLoadError::MalformedVersion),
        ))),
        ffi::WasmEdge_ErrCode_MalformedSection => Err(Box::new(WasmEdgeError::Core(
            CoreError::Load(CoreLoadError::MalformedSection),
        ))),
        ffi::WasmEdge_ErrCode_SectionSizeMismatch => Err(Box::new(WasmEdgeError::Core(
            CoreError::Load(CoreLoadError::SectionSizeMismatch),
        ))),
        ffi::WasmEdge_ErrCode_LengthOutOfBounds => Err(Box::new(WasmEdgeError::Core(
            CoreError::Load(CoreLoadError::LengthOutOfBounds),
        ))),
        ffi::WasmEdge_ErrCode_JunkSection => Err(Box::new(WasmEdgeError::Core(CoreError::Load(
            CoreLoadError::JunkSection,
        )))),
        ffi::WasmEdge_ErrCode_IncompatibleFuncCode => Err(Box::new(WasmEdgeError::Core(
            CoreError::Load(CoreLoadError::IncompatibleFuncCode),
        ))),
        ffi::WasmEdge_ErrCode_IncompatibleDataCount => Err(Box::new(WasmEdgeError::Core(
            CoreError::Load(CoreLoadError::IncompatibleDataCount),
        ))),
        ffi::WasmEdge_ErrCode_DataCountRequired => Err(Box::new(WasmEdgeError::Core(
            CoreError::Load(CoreLoadError::DataCountRequired),
        ))),
        ffi::WasmEdge_ErrCode_MalformedImportKind => Err(Box::new(WasmEdgeError::Core(
            CoreError::Load(CoreLoadError::MalformedImportKind),
        ))),
        ffi::WasmEdge_ErrCode_MalformedExportKind => Err(Box::new(WasmEdgeError::Core(
            CoreError::Load(CoreLoadError::MalformedExportKind),
        ))),
        ffi::WasmEdge_ErrCode_ZeroByteExpected => Err(Box::new(WasmEdgeError::Core(
            CoreError::Load(CoreLoadError::ZeroByteExpected),
        ))),
        ffi::WasmEdge_ErrCode_MalformedMutability => Err(Box::new(WasmEdgeError::Core(
            CoreError::Load(CoreLoadError::MalformedMutability),
        ))),
        ffi::WasmEdge_ErrCode_TooManyLocals => Err(Box::new(WasmEdgeError::Core(CoreError::Load(
            CoreLoadError::TooManyLocals,
        )))),
        ffi::WasmEdge_ErrCode_MalformedValType => Err(Box::new(WasmEdgeError::Core(
            CoreError::Load(CoreLoadError::MalformedValType),
        ))),
        ffi::WasmEdge_ErrCode_MalformedElemType => Err(Box::new(WasmEdgeError::Core(
            CoreError::Load(CoreLoadError::MalformedElemType),
        ))),
        ffi::WasmEdge_ErrCode_MalformedRefType => Err(Box::new(WasmEdgeError::Core(
            CoreError::Load(CoreLoadError::MalformedRefType),
        ))),
        ffi::WasmEdge_ErrCode_MalformedUTF8 => Err(Box::new(WasmEdgeError::Core(CoreError::Load(
            CoreLoadError::MalformedUTF8,
        )))),
        ffi::WasmEdge_ErrCode_IntegerTooLarge => Err(Box::new(WasmEdgeError::Core(
            CoreError::Load(CoreLoadError::IntegerTooLarge),
        ))),
        ffi::WasmEdge_ErrCode_IntegerTooLong => Err(Box::new(WasmEdgeError::Core(
            CoreError::Load(CoreLoadError::IntegerTooLong),
        ))),
        ffi::WasmEdge_ErrCode_IllegalOpCode => Err(Box::new(WasmEdgeError::Core(CoreError::Load(
            CoreLoadError::IllegalOpCode,
        )))),
        ffi::WasmEdge_ErrCode_EndOpCodeExpected => Err(Box::new(WasmEdgeError::Core(
            CoreError::Load(CoreLoadError::EndOpCodeExpected),
        ))),
        ffi::WasmEdge_ErrCode_IllegalGrammar => Err(Box::new(WasmEdgeError::Core(
            CoreError::Load(CoreLoadError::IllegalGrammar),
        ))),
        ffi::WasmEdge_ErrCode_MalformedTable => Err(Box::new(WasmEdgeError::Core(
            CoreError::Load(CoreLoadError::MalformedTable),
        ))),
        ffi::WasmEdge_ErrCode_MalformedMemoryOpFlags => Err(Box::new(WasmEdgeError::Core(
            CoreError::Load(CoreLoadError::MalformedMemoryOpFlags),
        ))),
        ffi::WasmEdge_ErrCode_MalformedLimitFlags => Err(Box::new(WasmEdgeError::Core(
            CoreError::Load(CoreLoadError::MalformedLimitFlags),
        ))),
        ffi::WasmEdge_ErrCode_MalformedCatchFlags => Err(Box::new(WasmEdgeError::Core(
            CoreError::Load(CoreLoadError::MalformedCatchFlags),
        ))),
        ffi::WasmEdge_ErrCode_MalformedCastFlags => Err(Box::new(WasmEdgeError::Core(
            CoreError::Load(CoreLoadError::MalformedCastFlags),
        ))),
        ffi::WasmEdge_ErrCode_WatIllegalCharacter => Err(Box::new(WasmEdgeError::Core(
            CoreError::Load(CoreLoadError::WatIllegalCharacter),
        ))),
        ffi::WasmEdge_ErrCode_WatIllegalControlChar => Err(Box::new(WasmEdgeError::Core(
            CoreError::Load(CoreLoadError::WatIllegalControlChar),
        ))),
        ffi::WasmEdge_ErrCode_WatIllegalEscape => Err(Box::new(WasmEdgeError::Core(
            CoreError::Load(CoreLoadError::WatIllegalEscape),
        ))),
        ffi::WasmEdge_ErrCode_WatMalformedCodepoint => Err(Box::new(WasmEdgeError::Core(
            CoreError::Load(CoreLoadError::WatMalformedCodepoint),
        ))),
        ffi::WasmEdge_ErrCode_WatUnexpectedToken => Err(Box::new(WasmEdgeError::Core(
            CoreError::Load(CoreLoadError::WatUnexpectedToken),
        ))),
        ffi::WasmEdge_ErrCode_WatUnknownOperator => Err(Box::new(WasmEdgeError::Core(
            CoreError::Load(CoreLoadError::WatUnknownOperator),
        ))),
        ffi::WasmEdge_ErrCode_WatUnexpectedEnd => Err(Box::new(WasmEdgeError::Core(
            CoreError::Load(CoreLoadError::WatUnexpectedEnd),
        ))),
        ffi::WasmEdge_ErrCode_WatUnclosedString => Err(Box::new(WasmEdgeError::Core(
            CoreError::Load(CoreLoadError::WatUnclosedString),
        ))),
        ffi::WasmEdge_ErrCode_WatUnclosedComment => Err(Box::new(WasmEdgeError::Core(
            CoreError::Load(CoreLoadError::WatUnclosedComment),
        ))),
        ffi::WasmEdge_ErrCode_WatUnclosedAnnotation => Err(Box::new(WasmEdgeError::Core(
            CoreError::Load(CoreLoadError::WatUnclosedAnnotation),
        ))),
        ffi::WasmEdge_ErrCode_WatEmptyAnnotationId => Err(Box::new(WasmEdgeError::Core(
            CoreError::Load(CoreLoadError::WatEmptyAnnotationId),
        ))),
        ffi::WasmEdge_ErrCode_WatEmptyIdentifier => Err(Box::new(WasmEdgeError::Core(
            CoreError::Load(CoreLoadError::WatEmptyIdentifier),
        ))),
        ffi::WasmEdge_ErrCode_WatMalformedNumber => Err(Box::new(WasmEdgeError::Core(
            CoreError::Load(CoreLoadError::WatMalformedNumber),
        ))),
        ffi::WasmEdge_ErrCode_WatConstantOutOfRange => Err(Box::new(WasmEdgeError::Core(
            CoreError::Load(CoreLoadError::WatConstantOutOfRange),
        ))),
        ffi::WasmEdge_ErrCode_WatI32ConstOutOfRange => Err(Box::new(WasmEdgeError::Core(
            CoreError::Load(CoreLoadError::WatI32ConstOutOfRange),
        ))),
        ffi::WasmEdge_ErrCode_WatI32Constant => Err(Box::new(WasmEdgeError::Core(
            CoreError::Load(CoreLoadError::WatI32Constant),
        ))),
        ffi::WasmEdge_ErrCode_WatI8ConstOutOfRange => Err(Box::new(WasmEdgeError::Core(
            CoreError::Load(CoreLoadError::WatI8ConstOutOfRange),
        ))),
        ffi::WasmEdge_ErrCode_WatAlignmentPow2 => Err(Box::new(WasmEdgeError::Core(
            CoreError::Load(CoreLoadError::WatAlignmentPow2),
        ))),
        ffi::WasmEdge_ErrCode_WatWrongLaneIndexCount => Err(Box::new(WasmEdgeError::Core(
            CoreError::Load(CoreLoadError::WatWrongLaneIndexCount),
        ))),
        ffi::WasmEdge_ErrCode_WatWrongLaneCount => Err(Box::new(WasmEdgeError::Core(
            CoreError::Load(CoreLoadError::WatWrongLaneCount),
        ))),
        ffi::WasmEdge_ErrCode_WatDuplicateId => Err(Box::new(WasmEdgeError::Core(
            CoreError::Load(CoreLoadError::WatDuplicateId),
        ))),
        ffi::WasmEdge_ErrCode_WatDuplicateFunc => Err(Box::new(WasmEdgeError::Core(
            CoreError::Load(CoreLoadError::WatDuplicateFunc),
        ))),
        ffi::WasmEdge_ErrCode_WatDuplicateTable => Err(Box::new(WasmEdgeError::Core(
            CoreError::Load(CoreLoadError::WatDuplicateTable),
        ))),
        ffi::WasmEdge_ErrCode_WatDuplicateMemory => Err(Box::new(WasmEdgeError::Core(
            CoreError::Load(CoreLoadError::WatDuplicateMemory),
        ))),
        ffi::WasmEdge_ErrCode_WatDuplicateGlobal => Err(Box::new(WasmEdgeError::Core(
            CoreError::Load(CoreLoadError::WatDuplicateGlobal),
        ))),
        ffi::WasmEdge_ErrCode_WatDuplicateElem => Err(Box::new(WasmEdgeError::Core(
            CoreError::Load(CoreLoadError::WatDuplicateElem),
        ))),
        ffi::WasmEdge_ErrCode_WatDuplicateData => Err(Box::new(WasmEdgeError::Core(
            CoreError::Load(CoreLoadError::WatDuplicateData),
        ))),
        ffi::WasmEdge_ErrCode_WatDuplicateLocal => Err(Box::new(WasmEdgeError::Core(
            CoreError::Load(CoreLoadError::WatDuplicateLocal),
        ))),
        ffi::WasmEdge_ErrCode_WatDuplicateField => Err(Box::new(WasmEdgeError::Core(
            CoreError::Load(CoreLoadError::WatDuplicateField),
        ))),
        ffi::WasmEdge_ErrCode_WatUnknownId => Err(Box::new(WasmEdgeError::Core(CoreError::Load(
            CoreLoadError::WatUnknownId,
        )))),
        ffi::WasmEdge_ErrCode_WatUnknownLabel => Err(Box::new(WasmEdgeError::Core(
            CoreError::Load(CoreLoadError::WatUnknownLabel),
        ))),
        ffi::WasmEdge_ErrCode_WatUnknownType => Err(Box::new(WasmEdgeError::Core(
            CoreError::Load(CoreLoadError::WatUnknownType),
        ))),
        ffi::WasmEdge_ErrCode_WatImportAfterFunc => Err(Box::new(WasmEdgeError::Core(
            CoreError::Load(CoreLoadError::WatImportAfterFunc),
        ))),
        ffi::WasmEdge_ErrCode_WatImportAfterTable => Err(Box::new(WasmEdgeError::Core(
            CoreError::Load(CoreLoadError::WatImportAfterTable),
        ))),
        ffi::WasmEdge_ErrCode_WatImportAfterMemory => Err(Box::new(WasmEdgeError::Core(
            CoreError::Load(CoreLoadError::WatImportAfterMemory),
        ))),
        ffi::WasmEdge_ErrCode_WatImportAfterGlobal => Err(Box::new(WasmEdgeError::Core(
            CoreError::Load(CoreLoadError::WatImportAfterGlobal),
        ))),
        ffi::WasmEdge_ErrCode_WatImportAfterTag => Err(Box::new(WasmEdgeError::Core(
            CoreError::Load(CoreLoadError::WatImportAfterTag),
        ))),
        ffi::WasmEdge_ErrCode_WatMultipleStart => Err(Box::new(WasmEdgeError::Core(
            CoreError::Load(CoreLoadError::WatMultipleStart),
        ))),
        ffi::WasmEdge_ErrCode_WatResultBeforeParam => Err(Box::new(WasmEdgeError::Core(
            CoreError::Load(CoreLoadError::WatResultBeforeParam),
        ))),
        ffi::WasmEdge_ErrCode_WatMismatchingLabel => Err(Box::new(WasmEdgeError::Core(
            CoreError::Load(CoreLoadError::WatMismatchingLabel),
        ))),
        ffi::WasmEdge_ErrCode_WatInlineFuncType => Err(Box::new(WasmEdgeError::Core(
            CoreError::Load(CoreLoadError::WatInlineFuncType),
        ))),

        // Validation phase
        ffi::WasmEdge_ErrCode_InvalidAlignment => Err(Box::new(WasmEdgeError::Core(
            CoreError::Validation(CoreValidationError::InvalidAlignment),
        ))),
        ffi::WasmEdge_ErrCode_AlignmentTooLarge => Err(Box::new(WasmEdgeError::Core(
            CoreError::Validation(CoreValidationError::AlignmentTooLarge),
        ))),
        ffi::WasmEdge_ErrCode_TypeMismatch => Err(Box::new(WasmEdgeError::Core(
            CoreError::Validation(CoreValidationError::TypeMismatch),
        ))),
        ffi::WasmEdge_ErrCode_InvalidLabelIdx => Err(Box::new(WasmEdgeError::Core(
            CoreError::Validation(CoreValidationError::InvalidLabelIdx),
        ))),
        ffi::WasmEdge_ErrCode_InvalidLocalIdx => Err(Box::new(WasmEdgeError::Core(
            CoreError::Validation(CoreValidationError::InvalidLocalIdx),
        ))),
        ffi::WasmEdge_ErrCode_InvalidFieldIdx => Err(Box::new(WasmEdgeError::Core(
            CoreError::Validation(CoreValidationError::InvalidFieldIdx),
        ))),
        ffi::WasmEdge_ErrCode_InvalidTypeIdx => Err(Box::new(WasmEdgeError::Core(
            CoreError::Validation(CoreValidationError::InvalidTypeIdx),
        ))),
        ffi::WasmEdge_ErrCode_InvalidFuncIdx => Err(Box::new(WasmEdgeError::Core(
            CoreError::Validation(CoreValidationError::InvalidFuncIdx),
        ))),
        ffi::WasmEdge_ErrCode_InvalidTableIdx => Err(Box::new(WasmEdgeError::Core(
            CoreError::Validation(CoreValidationError::InvalidTableIdx),
        ))),
        ffi::WasmEdge_ErrCode_InvalidMemoryIdx => Err(Box::new(WasmEdgeError::Core(
            CoreError::Validation(CoreValidationError::InvalidMemoryIdx),
        ))),
        ffi::WasmEdge_ErrCode_InvalidGlobalIdx => Err(Box::new(WasmEdgeError::Core(
            CoreError::Validation(CoreValidationError::InvalidGlobalIdx),
        ))),
        ffi::WasmEdge_ErrCode_InvalidTagIdx => Err(Box::new(WasmEdgeError::Core(
            CoreError::Validation(CoreValidationError::InvalidTagIdx),
        ))),
        ffi::WasmEdge_ErrCode_InvalidElemIdx => Err(Box::new(WasmEdgeError::Core(
            CoreError::Validation(CoreValidationError::InvalidElemIdx),
        ))),
        ffi::WasmEdge_ErrCode_InvalidDataIdx => Err(Box::new(WasmEdgeError::Core(
            CoreError::Validation(CoreValidationError::InvalidDataIdx),
        ))),
        ffi::WasmEdge_ErrCode_InvalidRefIdx => Err(Box::new(WasmEdgeError::Core(
            CoreError::Validation(CoreValidationError::InvalidRefIdx),
        ))),
        ffi::WasmEdge_ErrCode_ConstExprRequired => Err(Box::new(WasmEdgeError::Core(
            CoreError::Validation(CoreValidationError::ConstExprRequired),
        ))),
        ffi::WasmEdge_ErrCode_DuplicateExportName => Err(Box::new(WasmEdgeError::Core(
            CoreError::Validation(CoreValidationError::DuplicateExportName),
        ))),
        ffi::WasmEdge_ErrCode_ImmutableGlobal => Err(Box::new(WasmEdgeError::Core(
            CoreError::Validation(CoreValidationError::ImmutableGlobal),
        ))),
        ffi::WasmEdge_ErrCode_ImmutableField => Err(Box::new(WasmEdgeError::Core(
            CoreError::Validation(CoreValidationError::ImmutableField),
        ))),
        ffi::WasmEdge_ErrCode_ImmutableArray => Err(Box::new(WasmEdgeError::Core(
            CoreError::Validation(CoreValidationError::ImmutableArray),
        ))),
        ffi::WasmEdge_ErrCode_InvalidResultArity => Err(Box::new(WasmEdgeError::Core(
            CoreError::Validation(CoreValidationError::InvalidResultArity),
        ))),
        ffi::WasmEdge_ErrCode_MultiTables => Err(Box::new(WasmEdgeError::Core(
            CoreError::Validation(CoreValidationError::MultiTables),
        ))),
        ffi::WasmEdge_ErrCode_MultiMemories => Err(Box::new(WasmEdgeError::Core(
            CoreError::Validation(CoreValidationError::MultiMemories),
        ))),
        ffi::WasmEdge_ErrCode_InvalidLimit => Err(Box::new(WasmEdgeError::Core(
            CoreError::Validation(CoreValidationError::InvalidLimit),
        ))),
        ffi::WasmEdge_ErrCode_InvalidMemPages => Err(Box::new(WasmEdgeError::Core(
            CoreError::Validation(CoreValidationError::InvalidMemPages),
        ))),
        ffi::WasmEdge_ErrCode_SharedMemoryNoMax => Err(Box::new(WasmEdgeError::Core(
            CoreError::Validation(CoreValidationError::SharedMemoryNoMax),
        ))),
        ffi::WasmEdge_ErrCode_InvalidStartFunc => Err(Box::new(WasmEdgeError::Core(
            CoreError::Validation(CoreValidationError::InvalidStartFunc),
        ))),
        ffi::WasmEdge_ErrCode_InvalidLaneIdx => Err(Box::new(WasmEdgeError::Core(
            CoreError::Validation(CoreValidationError::InvalidLaneIdx),
        ))),
        ffi::WasmEdge_ErrCode_InvalidUninitLocal => Err(Box::new(WasmEdgeError::Core(
            CoreError::Validation(CoreValidationError::InvalidUninitLocal),
        ))),
        ffi::WasmEdge_ErrCode_InvalidNotDefaultableField => Err(Box::new(WasmEdgeError::Core(
            CoreError::Validation(CoreValidationError::InvalidNotDefaultableField),
        ))),
        ffi::WasmEdge_ErrCode_InvalidNotDefaultableArray => Err(Box::new(WasmEdgeError::Core(
            CoreError::Validation(CoreValidationError::InvalidNotDefaultableArray),
        ))),
        ffi::WasmEdge_ErrCode_InvalidPackedField => Err(Box::new(WasmEdgeError::Core(
            CoreError::Validation(CoreValidationError::InvalidPackedField),
        ))),
        ffi::WasmEdge_ErrCode_InvalidPackedArray => Err(Box::new(WasmEdgeError::Core(
            CoreError::Validation(CoreValidationError::InvalidPackedArray),
        ))),
        ffi::WasmEdge_ErrCode_InvalidUnpackedField => Err(Box::new(WasmEdgeError::Core(
            CoreError::Validation(CoreValidationError::InvalidUnpackedField),
        ))),
        ffi::WasmEdge_ErrCode_InvalidUnpackedArray => Err(Box::new(WasmEdgeError::Core(
            CoreError::Validation(CoreValidationError::InvalidUnpackedArray),
        ))),
        ffi::WasmEdge_ErrCode_InvalidBrRefType => Err(Box::new(WasmEdgeError::Core(
            CoreError::Validation(CoreValidationError::InvalidBrRefType),
        ))),
        ffi::WasmEdge_ErrCode_ArrayTypesMismatch => Err(Box::new(WasmEdgeError::Core(
            CoreError::Validation(CoreValidationError::ArrayTypesMismatch),
        ))),
        ffi::WasmEdge_ErrCode_ArrayTypesNumtypeRequired => Err(Box::new(WasmEdgeError::Core(
            CoreError::Validation(CoreValidationError::ArrayTypesNumtypeRequired),
        ))),
        ffi::WasmEdge_ErrCode_InvalidSubType => Err(Box::new(WasmEdgeError::Core(
            CoreError::Validation(CoreValidationError::InvalidSubType),
        ))),
        ffi::WasmEdge_ErrCode_MultipleSuperTypes => Err(Box::new(WasmEdgeError::Core(
            CoreError::Validation(CoreValidationError::MultipleSuperTypes),
        ))),
        ffi::WasmEdge_ErrCode_InvalidTagResultType => Err(Box::new(WasmEdgeError::Core(
            CoreError::Validation(CoreValidationError::InvalidTagResultType),
        ))),
        ffi::WasmEdge_ErrCode_InvalidMemPages64 => Err(Box::new(WasmEdgeError::Core(
            CoreError::Validation(CoreValidationError::InvalidMemPages64),
        ))),
        ffi::WasmEdge_ErrCode_InvalidTableSize64 => Err(Box::new(WasmEdgeError::Core(
            CoreError::Validation(CoreValidationError::InvalidTableSize64),
        ))),
        ffi::WasmEdge_ErrCode_InvalidOffset => Err(Box::new(WasmEdgeError::Core(
            CoreError::Validation(CoreValidationError::InvalidOffset),
        ))),
        ffi::WasmEdge_ErrCode_InvalidForwardTypeUse => Err(Box::new(WasmEdgeError::Core(
            CoreError::Validation(CoreValidationError::InvalidForwardTypeUse),
        ))),
        ffi::WasmEdge_ErrCode_TooManyTables => Err(Box::new(WasmEdgeError::Core(
            CoreError::Validation(CoreValidationError::TooManyTables),
        ))),
        ffi::WasmEdge_ErrCode_TooManyMemories => Err(Box::new(WasmEdgeError::Core(
            CoreError::Validation(CoreValidationError::TooManyMemories),
        ))),

        // Instantiation phase
        ffi::WasmEdge_ErrCode_ModuleNameConflict => Err(Box::new(WasmEdgeError::Core(
            CoreError::Instantiation(CoreInstantiationError::ModuleNameConflict),
        ))),
        ffi::WasmEdge_ErrCode_IncompatibleImportType => Err(Box::new(WasmEdgeError::Core(
            CoreError::Instantiation(CoreInstantiationError::IncompatibleImportType),
        ))),
        ffi::WasmEdge_ErrCode_UnknownImport => Err(Box::new(WasmEdgeError::Core(
            CoreError::Instantiation(CoreInstantiationError::UnknownImport),
        ))),
        ffi::WasmEdge_ErrCode_DataSegDoesNotFit => Err(Box::new(WasmEdgeError::Core(
            CoreError::Instantiation(CoreInstantiationError::DataSegDoesNotFit),
        ))),
        ffi::WasmEdge_ErrCode_ElemSegDoesNotFit => Err(Box::new(WasmEdgeError::Core(
            CoreError::Instantiation(CoreInstantiationError::ElemSegDoesNotFit),
        ))),

        // Execution phase
        ffi::WasmEdge_ErrCode_WrongInstanceAddress => Err(Box::new(WasmEdgeError::Core(
            CoreError::Execution(CoreExecutionError::WrongInstanceAddress),
        ))),
        ffi::WasmEdge_ErrCode_WrongInstanceIndex => Err(Box::new(WasmEdgeError::Core(
            CoreError::Execution(CoreExecutionError::WrongInstanceIndex),
        ))),
        ffi::WasmEdge_ErrCode_FuncSigMismatch => Err(Box::new(WasmEdgeError::Core(
            CoreError::Execution(CoreExecutionError::FuncSigMismatch),
        ))),
        ffi::WasmEdge_ErrCode_DivideByZero => Err(Box::new(WasmEdgeError::Core(
            CoreError::Execution(CoreExecutionError::DivideByZero),
        ))),
        ffi::WasmEdge_ErrCode_IntegerOverflow => Err(Box::new(WasmEdgeError::Core(
            CoreError::Execution(CoreExecutionError::IntegerOverflow),
        ))),
        ffi::WasmEdge_ErrCode_InvalidConvToInt => Err(Box::new(WasmEdgeError::Core(
            CoreError::Execution(CoreExecutionError::InvalidConvToInt),
        ))),
        ffi::WasmEdge_ErrCode_TableOutOfBounds => Err(Box::new(WasmEdgeError::Core(
            CoreError::Execution(CoreExecutionError::TableOutOfBounds),
        ))),
        ffi::WasmEdge_ErrCode_MemoryOutOfBounds => Err(Box::new(WasmEdgeError::Core(
            CoreError::Execution(CoreExecutionError::MemoryOutOfBounds),
        ))),
        ffi::WasmEdge_ErrCode_ArrayOutOfBounds => Err(Box::new(WasmEdgeError::Core(
            CoreError::Execution(CoreExecutionError::ArrayOutOfBounds),
        ))),
        ffi::WasmEdge_ErrCode_Unreachable => Err(Box::new(WasmEdgeError::Core(
            CoreError::Execution(CoreExecutionError::Unreachable),
        ))),
        ffi::WasmEdge_ErrCode_UninitializedElement => Err(Box::new(WasmEdgeError::Core(
            CoreError::Execution(CoreExecutionError::UninitializedElement),
        ))),
        ffi::WasmEdge_ErrCode_UndefinedElement => Err(Box::new(WasmEdgeError::Core(
            CoreError::Execution(CoreExecutionError::UndefinedElement),
        ))),
        ffi::WasmEdge_ErrCode_IndirectCallTypeMismatch => Err(Box::new(WasmEdgeError::Core(
            CoreError::Execution(CoreExecutionError::IndirectCallTypeMismatch),
        ))),
        ffi::WasmEdge_ErrCode_HostFuncError => Err(Box::new(WasmEdgeError::Core(
            CoreError::Execution(CoreExecutionError::HostFuncFailed),
        ))),
        ffi::WasmEdge_ErrCode_RefTypeMismatch => Err(Box::new(WasmEdgeError::Core(
            CoreError::Execution(CoreExecutionError::RefTypeMismatch),
        ))),
        ffi::WasmEdge_ErrCode_UnalignedAtomicAccess => Err(Box::new(WasmEdgeError::Core(
            CoreError::Execution(CoreExecutionError::UnalignedAtomicAccess),
        ))),
        ffi::WasmEdge_ErrCode_SharedMemoryExpected => Err(Box::new(WasmEdgeError::Core(
            CoreError::Execution(CoreExecutionError::SharedMemoryExpected),
        ))),
        ffi::WasmEdge_ErrCode_CastNullToNonNull => Err(Box::new(WasmEdgeError::Core(
            CoreError::Execution(CoreExecutionError::CastNullToNonNull),
        ))),
        ffi::WasmEdge_ErrCode_AccessNullFunc => Err(Box::new(WasmEdgeError::Core(
            CoreError::Execution(CoreExecutionError::AccessNullFunc),
        ))),
        ffi::WasmEdge_ErrCode_AccessNullStruct => Err(Box::new(WasmEdgeError::Core(
            CoreError::Execution(CoreExecutionError::AccessNullStruct),
        ))),
        ffi::WasmEdge_ErrCode_AccessNullArray => Err(Box::new(WasmEdgeError::Core(
            CoreError::Execution(CoreExecutionError::AccessNullArray),
        ))),
        ffi::WasmEdge_ErrCode_AccessNullI31 => Err(Box::new(WasmEdgeError::Core(
            CoreError::Execution(CoreExecutionError::AccessNullI31),
        ))),
        ffi::WasmEdge_ErrCode_AccessNullException => Err(Box::new(WasmEdgeError::Core(
            CoreError::Execution(CoreExecutionError::AccessNullException),
        ))),
        ffi::WasmEdge_ErrCode_CastFailed => Err(Box::new(WasmEdgeError::Core(
            CoreError::Execution(CoreExecutionError::CastFailed),
        ))),
        ffi::WasmEdge_ErrCode_UncaughtException => Err(Box::new(WasmEdgeError::Core(
            CoreError::Execution(CoreExecutionError::UncaughtException),
        ))),
        ffi::WasmEdge_ErrCode_PendingException => Err(Box::new(WasmEdgeError::Core(
            CoreError::Execution(CoreExecutionError::PendingException),
        ))),
        ffi::WasmEdge_ErrCode_CallStackExhausted => Err(Box::new(WasmEdgeError::Core(
            CoreError::Execution(CoreExecutionError::CallStackExhausted),
        ))),
        ffi::WasmEdge_ErrCode_AllocationFailed => Err(Box::new(WasmEdgeError::Core(
            CoreError::Execution(CoreExecutionError::AllocationFailed),
        ))),

        // Component model phase
        ffi::WasmEdge_ErrCode_ComponentMalformedSort => Err(Box::new(WasmEdgeError::Core(
            CoreError::Component(CoreComponentError::ComponentMalformedSort),
        ))),
        ffi::WasmEdge_ErrCode_ComponentMalformedAliasTarget => Err(Box::new(WasmEdgeError::Core(
            CoreError::Component(CoreComponentError::ComponentMalformedAliasTarget),
        ))),
        ffi::WasmEdge_ErrCode_ComponentMalformedCoreInstance => Err(Box::new(WasmEdgeError::Core(
            CoreError::Component(CoreComponentError::ComponentMalformedCoreInstance),
        ))),
        ffi::WasmEdge_ErrCode_ComponentMalformedInstance => Err(Box::new(WasmEdgeError::Core(
            CoreError::Component(CoreComponentError::ComponentMalformedInstance),
        ))),
        ffi::WasmEdge_ErrCode_ComponentMalformedDefinedType => Err(Box::new(WasmEdgeError::Core(
            CoreError::Component(CoreComponentError::ComponentMalformedDefinedType),
        ))),
        ffi::WasmEdge_ErrCode_ComponentMalformedVariantType => Err(Box::new(WasmEdgeError::Core(
            CoreError::Component(CoreComponentError::ComponentMalformedVariantType),
        ))),
        ffi::WasmEdge_ErrCode_ComponentMalformedCanonical => Err(Box::new(WasmEdgeError::Core(
            CoreError::Component(CoreComponentError::ComponentMalformedCanonical),
        ))),
        ffi::WasmEdge_ErrCode_ComponentUnknownCanonOption => Err(Box::new(WasmEdgeError::Core(
            CoreError::Component(CoreComponentError::ComponentUnknownCanonOption),
        ))),
        ffi::WasmEdge_ErrCode_ComponentMalformedName => Err(Box::new(WasmEdgeError::Core(
            CoreError::Component(CoreComponentError::ComponentMalformedName),
        ))),
        ffi::WasmEdge_ErrCode_ComponentNotImplLoader => Err(Box::new(WasmEdgeError::Core(
            CoreError::Component(CoreComponentError::ComponentNotImplLoader),
        ))),
        ffi::WasmEdge_ErrCode_ComponentNestLevelExceeded => Err(Box::new(WasmEdgeError::Core(
            CoreError::Component(CoreComponentError::ComponentNestLevelExceeded),
        ))),
        ffi::WasmEdge_ErrCode_ComponentNonZeroReservedByte => Err(Box::new(WasmEdgeError::Core(
            CoreError::Component(CoreComponentError::ComponentNonZeroReservedByte),
        ))),
        ffi::WasmEdge_ErrCode_ComponentDuplicateImplements => Err(Box::new(WasmEdgeError::Core(
            CoreError::Component(CoreComponentError::ComponentDuplicateImplements),
        ))),
        ffi::WasmEdge_ErrCode_ComponentDuplicateVersionSuffix => {
            Err(Box::new(WasmEdgeError::Core(CoreError::Component(
                CoreComponentError::ComponentDuplicateVersionSuffix,
            ))))
        }
        ffi::WasmEdge_ErrCode_ComponentDuplicateExternalId => Err(Box::new(WasmEdgeError::Core(
            CoreError::Component(CoreComponentError::ComponentDuplicateExternalId),
        ))),
        c => Err(Box::new(WasmEdgeError::Core(CoreError::UnknownError(
            c as _,
        )))),
    }
}

impl From<CoreError> for WasmEdge_Result {
    fn from(val: CoreError) -> WasmEdge_Result {
        let code = match val {
            // Common errors
            CoreError::Common(e) => match e {
                CoreCommonError::Terminated => ffi::WasmEdge_ErrCode_Terminated,
                CoreCommonError::RuntimeError => ffi::WasmEdge_ErrCode_RuntimeError,
                CoreCommonError::CostLimitExceeded => ffi::WasmEdge_ErrCode_CostLimitExceeded,
                CoreCommonError::WrongVMWorkflow => ffi::WasmEdge_ErrCode_WrongVMWorkflow,
                CoreCommonError::FuncNotFound => ffi::WasmEdge_ErrCode_FuncNotFound,
                CoreCommonError::AOTDisabled => ffi::WasmEdge_ErrCode_AOTDisabled,
                CoreCommonError::Interrupted => ffi::WasmEdge_ErrCode_Interrupted,
                CoreCommonError::UserDefinedError => ffi::WasmEdge_ErrCode_UserDefinedError,
                CoreCommonError::NotValidated => ffi::WasmEdge_ErrCode_NotValidated,
                CoreCommonError::NonNullRequired => ffi::WasmEdge_ErrCode_NonNullRequired,
                CoreCommonError::SetValueToConst => ffi::WasmEdge_ErrCode_SetValueToConst,
                CoreCommonError::SetValueTypeMismatch => ffi::WasmEdge_ErrCode_SetValueTypeMismatch,
                CoreCommonError::InvalidAOTConfigure => ffi::WasmEdge_ErrCode_InvalidAOTConfigure,
                CoreCommonError::AOTNotImpl => ffi::WasmEdge_ErrCode_AOTNotImpl,
                CoreCommonError::LazyCompilationError => ffi::WasmEdge_ErrCode_LazyCompilationError,
                CoreCommonError::CoredumpMalformed => ffi::WasmEdge_ErrCode_CoredumpMalformed,
                CoreCommonError::CoredumpMismatch => ffi::WasmEdge_ErrCode_CoredumpMismatch,
                CoreCommonError::CoredumpUnsupported => ffi::WasmEdge_ErrCode_CoredumpUnsupported,
                CoreCommonError::CoredumpAllocationFailed => {
                    ffi::WasmEdge_ErrCode_CoredumpAllocationFailed
                }
            },

            // Load phase
            CoreError::Load(e) => match e {
                CoreLoadError::IllegalPath => ffi::WasmEdge_ErrCode_IllegalPath,
                CoreLoadError::ReadError => ffi::WasmEdge_ErrCode_ReadError,
                CoreLoadError::UnexpectedEnd => ffi::WasmEdge_ErrCode_UnexpectedEnd,
                CoreLoadError::MalformedMagic => ffi::WasmEdge_ErrCode_MalformedMagic,
                CoreLoadError::MalformedVersion => ffi::WasmEdge_ErrCode_MalformedVersion,
                CoreLoadError::MalformedSection => ffi::WasmEdge_ErrCode_MalformedSection,
                CoreLoadError::SectionSizeMismatch => ffi::WasmEdge_ErrCode_SectionSizeMismatch,
                CoreLoadError::LengthOutOfBounds => ffi::WasmEdge_ErrCode_LengthOutOfBounds,
                CoreLoadError::JunkSection => ffi::WasmEdge_ErrCode_JunkSection,
                CoreLoadError::IncompatibleFuncCode => ffi::WasmEdge_ErrCode_IncompatibleFuncCode,
                CoreLoadError::IncompatibleDataCount => ffi::WasmEdge_ErrCode_IncompatibleDataCount,
                CoreLoadError::DataCountRequired => ffi::WasmEdge_ErrCode_DataCountRequired,
                CoreLoadError::MalformedImportKind => ffi::WasmEdge_ErrCode_MalformedImportKind,
                CoreLoadError::MalformedExportKind => ffi::WasmEdge_ErrCode_MalformedExportKind,
                CoreLoadError::ZeroByteExpected => ffi::WasmEdge_ErrCode_ZeroByteExpected,
                CoreLoadError::MalformedMutability => ffi::WasmEdge_ErrCode_MalformedMutability,
                CoreLoadError::TooManyLocals => ffi::WasmEdge_ErrCode_TooManyLocals,
                CoreLoadError::MalformedValType => ffi::WasmEdge_ErrCode_MalformedValType,
                CoreLoadError::MalformedElemType => ffi::WasmEdge_ErrCode_MalformedElemType,
                CoreLoadError::MalformedRefType => ffi::WasmEdge_ErrCode_MalformedRefType,
                CoreLoadError::MalformedUTF8 => ffi::WasmEdge_ErrCode_MalformedUTF8,
                CoreLoadError::IntegerTooLarge => ffi::WasmEdge_ErrCode_IntegerTooLarge,
                CoreLoadError::IntegerTooLong => ffi::WasmEdge_ErrCode_IntegerTooLong,
                CoreLoadError::IllegalOpCode => ffi::WasmEdge_ErrCode_IllegalOpCode,
                CoreLoadError::EndOpCodeExpected => ffi::WasmEdge_ErrCode_EndOpCodeExpected,
                CoreLoadError::IllegalGrammar => ffi::WasmEdge_ErrCode_IllegalGrammar,
                CoreLoadError::MalformedTable => ffi::WasmEdge_ErrCode_MalformedTable,
                CoreLoadError::MalformedMemoryOpFlags => {
                    ffi::WasmEdge_ErrCode_MalformedMemoryOpFlags
                }
                CoreLoadError::MalformedLimitFlags => ffi::WasmEdge_ErrCode_MalformedLimitFlags,
                CoreLoadError::MalformedCatchFlags => ffi::WasmEdge_ErrCode_MalformedCatchFlags,
                CoreLoadError::MalformedCastFlags => ffi::WasmEdge_ErrCode_MalformedCastFlags,
                CoreLoadError::WatIllegalCharacter => ffi::WasmEdge_ErrCode_WatIllegalCharacter,
                CoreLoadError::WatIllegalControlChar => ffi::WasmEdge_ErrCode_WatIllegalControlChar,
                CoreLoadError::WatIllegalEscape => ffi::WasmEdge_ErrCode_WatIllegalEscape,
                CoreLoadError::WatMalformedCodepoint => ffi::WasmEdge_ErrCode_WatMalformedCodepoint,
                CoreLoadError::WatUnexpectedToken => ffi::WasmEdge_ErrCode_WatUnexpectedToken,
                CoreLoadError::WatUnknownOperator => ffi::WasmEdge_ErrCode_WatUnknownOperator,
                CoreLoadError::WatUnexpectedEnd => ffi::WasmEdge_ErrCode_WatUnexpectedEnd,
                CoreLoadError::WatUnclosedString => ffi::WasmEdge_ErrCode_WatUnclosedString,
                CoreLoadError::WatUnclosedComment => ffi::WasmEdge_ErrCode_WatUnclosedComment,
                CoreLoadError::WatUnclosedAnnotation => ffi::WasmEdge_ErrCode_WatUnclosedAnnotation,
                CoreLoadError::WatEmptyAnnotationId => ffi::WasmEdge_ErrCode_WatEmptyAnnotationId,
                CoreLoadError::WatEmptyIdentifier => ffi::WasmEdge_ErrCode_WatEmptyIdentifier,
                CoreLoadError::WatMalformedNumber => ffi::WasmEdge_ErrCode_WatMalformedNumber,
                CoreLoadError::WatConstantOutOfRange => ffi::WasmEdge_ErrCode_WatConstantOutOfRange,
                CoreLoadError::WatI32ConstOutOfRange => ffi::WasmEdge_ErrCode_WatI32ConstOutOfRange,
                CoreLoadError::WatI32Constant => ffi::WasmEdge_ErrCode_WatI32Constant,
                CoreLoadError::WatI8ConstOutOfRange => ffi::WasmEdge_ErrCode_WatI8ConstOutOfRange,
                CoreLoadError::WatAlignmentPow2 => ffi::WasmEdge_ErrCode_WatAlignmentPow2,
                CoreLoadError::WatWrongLaneIndexCount => {
                    ffi::WasmEdge_ErrCode_WatWrongLaneIndexCount
                }
                CoreLoadError::WatWrongLaneCount => ffi::WasmEdge_ErrCode_WatWrongLaneCount,
                CoreLoadError::WatDuplicateId => ffi::WasmEdge_ErrCode_WatDuplicateId,
                CoreLoadError::WatDuplicateFunc => ffi::WasmEdge_ErrCode_WatDuplicateFunc,
                CoreLoadError::WatDuplicateTable => ffi::WasmEdge_ErrCode_WatDuplicateTable,
                CoreLoadError::WatDuplicateMemory => ffi::WasmEdge_ErrCode_WatDuplicateMemory,
                CoreLoadError::WatDuplicateGlobal => ffi::WasmEdge_ErrCode_WatDuplicateGlobal,
                CoreLoadError::WatDuplicateElem => ffi::WasmEdge_ErrCode_WatDuplicateElem,
                CoreLoadError::WatDuplicateData => ffi::WasmEdge_ErrCode_WatDuplicateData,
                CoreLoadError::WatDuplicateLocal => ffi::WasmEdge_ErrCode_WatDuplicateLocal,
                CoreLoadError::WatDuplicateField => ffi::WasmEdge_ErrCode_WatDuplicateField,
                CoreLoadError::WatUnknownId => ffi::WasmEdge_ErrCode_WatUnknownId,
                CoreLoadError::WatUnknownLabel => ffi::WasmEdge_ErrCode_WatUnknownLabel,
                CoreLoadError::WatUnknownType => ffi::WasmEdge_ErrCode_WatUnknownType,
                CoreLoadError::WatImportAfterFunc => ffi::WasmEdge_ErrCode_WatImportAfterFunc,
                CoreLoadError::WatImportAfterTable => ffi::WasmEdge_ErrCode_WatImportAfterTable,
                CoreLoadError::WatImportAfterMemory => ffi::WasmEdge_ErrCode_WatImportAfterMemory,
                CoreLoadError::WatImportAfterGlobal => ffi::WasmEdge_ErrCode_WatImportAfterGlobal,
                CoreLoadError::WatImportAfterTag => ffi::WasmEdge_ErrCode_WatImportAfterTag,
                CoreLoadError::WatMultipleStart => ffi::WasmEdge_ErrCode_WatMultipleStart,
                CoreLoadError::WatResultBeforeParam => ffi::WasmEdge_ErrCode_WatResultBeforeParam,
                CoreLoadError::WatMismatchingLabel => ffi::WasmEdge_ErrCode_WatMismatchingLabel,
                CoreLoadError::WatInlineFuncType => ffi::WasmEdge_ErrCode_WatInlineFuncType,
            },

            // Validation phase
            CoreError::Validation(e) => match e {
                CoreValidationError::InvalidAlignment => ffi::WasmEdge_ErrCode_InvalidAlignment,
                CoreValidationError::AlignmentTooLarge => ffi::WasmEdge_ErrCode_AlignmentTooLarge,
                CoreValidationError::TypeMismatch => ffi::WasmEdge_ErrCode_TypeMismatch,
                CoreValidationError::InvalidLabelIdx => ffi::WasmEdge_ErrCode_InvalidLabelIdx,
                CoreValidationError::InvalidLocalIdx => ffi::WasmEdge_ErrCode_InvalidLocalIdx,
                CoreValidationError::InvalidFieldIdx => ffi::WasmEdge_ErrCode_InvalidFieldIdx,
                CoreValidationError::InvalidTypeIdx => ffi::WasmEdge_ErrCode_InvalidTypeIdx,
                CoreValidationError::InvalidFuncIdx => ffi::WasmEdge_ErrCode_InvalidFuncIdx,
                CoreValidationError::InvalidTableIdx => ffi::WasmEdge_ErrCode_InvalidTableIdx,
                CoreValidationError::InvalidMemoryIdx => ffi::WasmEdge_ErrCode_InvalidMemoryIdx,
                CoreValidationError::InvalidGlobalIdx => ffi::WasmEdge_ErrCode_InvalidGlobalIdx,
                CoreValidationError::InvalidTagIdx => ffi::WasmEdge_ErrCode_InvalidTagIdx,
                CoreValidationError::InvalidElemIdx => ffi::WasmEdge_ErrCode_InvalidElemIdx,
                CoreValidationError::InvalidDataIdx => ffi::WasmEdge_ErrCode_InvalidDataIdx,
                CoreValidationError::InvalidRefIdx => ffi::WasmEdge_ErrCode_InvalidRefIdx,
                CoreValidationError::ConstExprRequired => ffi::WasmEdge_ErrCode_ConstExprRequired,
                CoreValidationError::DuplicateExportName => {
                    ffi::WasmEdge_ErrCode_DuplicateExportName
                }
                CoreValidationError::ImmutableGlobal => ffi::WasmEdge_ErrCode_ImmutableGlobal,
                CoreValidationError::ImmutableField => ffi::WasmEdge_ErrCode_ImmutableField,
                CoreValidationError::ImmutableArray => ffi::WasmEdge_ErrCode_ImmutableArray,
                CoreValidationError::InvalidResultArity => ffi::WasmEdge_ErrCode_InvalidResultArity,
                CoreValidationError::MultiTables => ffi::WasmEdge_ErrCode_MultiTables,
                CoreValidationError::MultiMemories => ffi::WasmEdge_ErrCode_MultiMemories,
                CoreValidationError::InvalidLimit => ffi::WasmEdge_ErrCode_InvalidLimit,
                CoreValidationError::InvalidMemPages => ffi::WasmEdge_ErrCode_InvalidMemPages,
                CoreValidationError::SharedMemoryNoMax => ffi::WasmEdge_ErrCode_SharedMemoryNoMax,
                CoreValidationError::InvalidStartFunc => ffi::WasmEdge_ErrCode_InvalidStartFunc,
                CoreValidationError::InvalidLaneIdx => ffi::WasmEdge_ErrCode_InvalidLaneIdx,
                CoreValidationError::InvalidUninitLocal => ffi::WasmEdge_ErrCode_InvalidUninitLocal,
                CoreValidationError::InvalidNotDefaultableField => {
                    ffi::WasmEdge_ErrCode_InvalidNotDefaultableField
                }
                CoreValidationError::InvalidNotDefaultableArray => {
                    ffi::WasmEdge_ErrCode_InvalidNotDefaultableArray
                }
                CoreValidationError::InvalidPackedField => ffi::WasmEdge_ErrCode_InvalidPackedField,
                CoreValidationError::InvalidPackedArray => ffi::WasmEdge_ErrCode_InvalidPackedArray,
                CoreValidationError::InvalidUnpackedField => {
                    ffi::WasmEdge_ErrCode_InvalidUnpackedField
                }
                CoreValidationError::InvalidUnpackedArray => {
                    ffi::WasmEdge_ErrCode_InvalidUnpackedArray
                }
                CoreValidationError::InvalidBrRefType => ffi::WasmEdge_ErrCode_InvalidBrRefType,
                CoreValidationError::ArrayTypesMismatch => ffi::WasmEdge_ErrCode_ArrayTypesMismatch,
                CoreValidationError::ArrayTypesNumtypeRequired => {
                    ffi::WasmEdge_ErrCode_ArrayTypesNumtypeRequired
                }
                CoreValidationError::InvalidSubType => ffi::WasmEdge_ErrCode_InvalidSubType,
                CoreValidationError::MultipleSuperTypes => ffi::WasmEdge_ErrCode_MultipleSuperTypes,
                CoreValidationError::InvalidTagResultType => {
                    ffi::WasmEdge_ErrCode_InvalidTagResultType
                }
                CoreValidationError::InvalidMemPages64 => ffi::WasmEdge_ErrCode_InvalidMemPages64,
                CoreValidationError::InvalidTableSize64 => ffi::WasmEdge_ErrCode_InvalidTableSize64,
                CoreValidationError::InvalidOffset => ffi::WasmEdge_ErrCode_InvalidOffset,
                CoreValidationError::InvalidForwardTypeUse => {
                    ffi::WasmEdge_ErrCode_InvalidForwardTypeUse
                }
                CoreValidationError::TooManyTables => ffi::WasmEdge_ErrCode_TooManyTables,
                CoreValidationError::TooManyMemories => ffi::WasmEdge_ErrCode_TooManyMemories,
            },

            // Instantiation phase
            CoreError::Instantiation(e) => match e {
                CoreInstantiationError::ModuleNameConflict => {
                    ffi::WasmEdge_ErrCode_ModuleNameConflict
                }
                CoreInstantiationError::IncompatibleImportType => {
                    ffi::WasmEdge_ErrCode_IncompatibleImportType
                }
                CoreInstantiationError::UnknownImport => ffi::WasmEdge_ErrCode_UnknownImport,
                CoreInstantiationError::DataSegDoesNotFit => {
                    ffi::WasmEdge_ErrCode_DataSegDoesNotFit
                }
                CoreInstantiationError::ElemSegDoesNotFit => {
                    ffi::WasmEdge_ErrCode_ElemSegDoesNotFit
                }
            },

            // Execution phase
            CoreError::Execution(e) => match e {
                CoreExecutionError::WrongInstanceAddress => {
                    ffi::WasmEdge_ErrCode_WrongInstanceAddress
                }
                CoreExecutionError::WrongInstanceIndex => ffi::WasmEdge_ErrCode_WrongInstanceIndex,
                CoreExecutionError::FuncSigMismatch => ffi::WasmEdge_ErrCode_FuncSigMismatch,
                CoreExecutionError::DivideByZero => ffi::WasmEdge_ErrCode_DivideByZero,
                CoreExecutionError::IntegerOverflow => ffi::WasmEdge_ErrCode_IntegerOverflow,
                CoreExecutionError::InvalidConvToInt => ffi::WasmEdge_ErrCode_InvalidConvToInt,
                CoreExecutionError::TableOutOfBounds => ffi::WasmEdge_ErrCode_TableOutOfBounds,
                CoreExecutionError::MemoryOutOfBounds => ffi::WasmEdge_ErrCode_MemoryOutOfBounds,
                CoreExecutionError::ArrayOutOfBounds => ffi::WasmEdge_ErrCode_ArrayOutOfBounds,
                CoreExecutionError::Unreachable => ffi::WasmEdge_ErrCode_Unreachable,
                CoreExecutionError::UninitializedElement => {
                    ffi::WasmEdge_ErrCode_UninitializedElement
                }
                CoreExecutionError::UndefinedElement => ffi::WasmEdge_ErrCode_UndefinedElement,
                CoreExecutionError::IndirectCallTypeMismatch => {
                    ffi::WasmEdge_ErrCode_IndirectCallTypeMismatch
                }
                CoreExecutionError::HostFuncFailed => ffi::WasmEdge_ErrCode_HostFuncError,
                CoreExecutionError::RefTypeMismatch => ffi::WasmEdge_ErrCode_RefTypeMismatch,
                CoreExecutionError::UnalignedAtomicAccess => {
                    ffi::WasmEdge_ErrCode_UnalignedAtomicAccess
                }
                CoreExecutionError::SharedMemoryExpected => {
                    ffi::WasmEdge_ErrCode_SharedMemoryExpected
                }
                CoreExecutionError::CastNullToNonNull => ffi::WasmEdge_ErrCode_CastNullToNonNull,
                CoreExecutionError::AccessNullFunc => ffi::WasmEdge_ErrCode_AccessNullFunc,
                CoreExecutionError::AccessNullStruct => ffi::WasmEdge_ErrCode_AccessNullStruct,
                CoreExecutionError::AccessNullArray => ffi::WasmEdge_ErrCode_AccessNullArray,
                CoreExecutionError::AccessNullI31 => ffi::WasmEdge_ErrCode_AccessNullI31,
                CoreExecutionError::AccessNullException => {
                    ffi::WasmEdge_ErrCode_AccessNullException
                }
                CoreExecutionError::CastFailed => ffi::WasmEdge_ErrCode_CastFailed,
                CoreExecutionError::UncaughtException => ffi::WasmEdge_ErrCode_UncaughtException,
                CoreExecutionError::PendingException => ffi::WasmEdge_ErrCode_PendingException,
                CoreExecutionError::CallStackExhausted => ffi::WasmEdge_ErrCode_CallStackExhausted,
                CoreExecutionError::AllocationFailed => ffi::WasmEdge_ErrCode_AllocationFailed,
            },

            CoreError::Component(e) => match e {
                CoreComponentError::ComponentMalformedSort => {
                    ffi::WasmEdge_ErrCode_ComponentMalformedSort
                }
                CoreComponentError::ComponentMalformedAliasTarget => {
                    ffi::WasmEdge_ErrCode_ComponentMalformedAliasTarget
                }
                CoreComponentError::ComponentMalformedCoreInstance => {
                    ffi::WasmEdge_ErrCode_ComponentMalformedCoreInstance
                }
                CoreComponentError::ComponentMalformedInstance => {
                    ffi::WasmEdge_ErrCode_ComponentMalformedInstance
                }
                CoreComponentError::ComponentMalformedDefinedType => {
                    ffi::WasmEdge_ErrCode_ComponentMalformedDefinedType
                }
                CoreComponentError::ComponentMalformedVariantType => {
                    ffi::WasmEdge_ErrCode_ComponentMalformedVariantType
                }
                CoreComponentError::ComponentMalformedCanonical => {
                    ffi::WasmEdge_ErrCode_ComponentMalformedCanonical
                }
                CoreComponentError::ComponentUnknownCanonOption => {
                    ffi::WasmEdge_ErrCode_ComponentUnknownCanonOption
                }
                CoreComponentError::ComponentMalformedName => {
                    ffi::WasmEdge_ErrCode_ComponentMalformedName
                }
                CoreComponentError::ComponentNotImplLoader => {
                    ffi::WasmEdge_ErrCode_ComponentNotImplLoader
                }
                CoreComponentError::ComponentNestLevelExceeded => {
                    ffi::WasmEdge_ErrCode_ComponentNestLevelExceeded
                }
                CoreComponentError::ComponentNonZeroReservedByte => {
                    ffi::WasmEdge_ErrCode_ComponentNonZeroReservedByte
                }
                CoreComponentError::ComponentDuplicateImplements => {
                    ffi::WasmEdge_ErrCode_ComponentDuplicateImplements
                }
                CoreComponentError::ComponentDuplicateVersionSuffix => {
                    ffi::WasmEdge_ErrCode_ComponentDuplicateVersionSuffix
                }
                CoreComponentError::ComponentDuplicateExternalId => {
                    ffi::WasmEdge_ErrCode_ComponentDuplicateExternalId
                }
            },
            CoreError::UnknownError(c) => c as ffi::WasmEdge_ErrCode,
        };
        unsafe { ffi::WasmEdge_ResultGen(ffi::WasmEdge_ErrCategory_WASM, code as _) }
    }
}

/// Returns the major version value.
pub fn version_major_value() -> u32 {
    unsafe { ffi::WasmEdge_VersionGetMajor() }
}

/// Returns the minor version value.
pub fn version_minor_value() -> u32 {
    unsafe { ffi::WasmEdge_VersionGetMinor() }
}

/// Returns the patch version value.
pub fn version_patch_value() -> u32 {
    unsafe { ffi::WasmEdge_VersionGetPatch() }
}

/// Returns the version string.
pub fn version_string() -> String {
    unsafe {
        CStr::from_ptr(ffi::WasmEdge_VersionGet())
            .to_string_lossy()
            .into_owned()
    }
}

/// Returns the count of `args` as the `argc` of the C API.
fn argc(args: &[*const std::os::raw::c_char]) -> std::os::raw::c_int {
    std::os::raw::c_int::try_from(args.len()).expect("too many arguments for the C API")
}

/// Triggers the WasmEdge AOT compiler tool
pub fn driver_aot_compiler<I, V>(args: I) -> i32
where
    I: IntoIterator<Item = V>,
    V: AsRef<str>,
{
    // create a vector of zero terminated strings
    let args = args
        .into_iter()
        .map(|arg| CString::new(arg.as_ref()).unwrap())
        .collect::<Vec<CString>>();

    // convert the strings to raw pointers
    let mut c_args = args
        .iter()
        .map(|arg| arg.as_ptr())
        .collect::<Vec<*const std::os::raw::c_char>>();

    unsafe { ffi::WasmEdge_Driver_Compiler(argc(&c_args), c_args.as_mut_ptr()) }
}

/// Triggers the WasmEdge runtime tool
pub fn driver_runtime_tool<I, V>(args: I) -> i32
where
    I: IntoIterator<Item = V>,
    V: AsRef<str>,
{
    // create a vector of zero terminated strings
    let args = args
        .into_iter()
        .map(|arg| CString::new(arg.as_ref()).unwrap())
        .collect::<Vec<CString>>();

    // convert the strings to raw pointers
    let mut c_args = args
        .iter()
        .map(|arg| arg.as_ptr())
        .collect::<Vec<*const std::os::raw::c_char>>();

    unsafe { ffi::WasmEdge_Driver_Tool(argc(&c_args), c_args.as_mut_ptr()) }
}

/// Triggers the WasmEdge unified tool
pub fn driver_unified_tool<I, V>(args: I) -> i32
where
    I: IntoIterator<Item = V>,
    V: AsRef<str>,
{
    // create a vector of zero terminated strings
    let args = args
        .into_iter()
        .map(|arg| CString::new(arg.as_ref()).unwrap())
        .collect::<Vec<CString>>();

    // convert the strings to raw pointers
    let mut c_args = args
        .iter()
        .map(|arg| arg.as_ptr())
        .collect::<Vec<*const std::os::raw::c_char>>();

    unsafe { ffi::WasmEdge_Driver_UniTool(argc(&c_args), c_args.as_mut_ptr()) }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The error codes of the linked runtime, read from the bindings generated for it.
    ///
    /// The codes are `u32`, which `WasmEdge_ResultGen` takes and `WasmEdge_ResultGetCode` returns.
    /// `ffi::WasmEdge_ErrCode` is a C enum, which bindgen makes `u32` here but `i32` on MSVC.
    fn runtime_error_codes() -> Vec<(String, u32)> {
        // Dropping the whitespace keeps the parse independent of how the bindings are formatted.
        let bindings: String = include_str!(concat!(env!("OUT_DIR"), "/wasmedge.rs"))
            .split_whitespace()
            .collect();
        let codes: Vec<_> = bindings
            .split("pubconstWasmEdge_ErrCode_")
            .skip(1)
            .filter_map(|item| {
                let (name, rest) = item.split_once(":WasmEdge_ErrCode=")?;
                let (value, _) = rest.split_once(';')?;
                Some((name.to_owned(), value.parse().ok()?))
            })
            .collect();
        assert!(!codes.is_empty(), "found no error codes in the bindings");
        codes
    }

    fn wasm_result(code: u32) -> WasmEdge_Result {
        unsafe { ffi::WasmEdge_ResultGen(ffi::WasmEdge_ErrCategory_WASM, code) }
    }

    /// The variant `check` turns the code into, or `None` for success and unmapped codes.
    fn core_error(code: u32) -> Option<CoreError> {
        match *check(wasm_result(code)).err()? {
            WasmEdgeError::Core(CoreError::UnknownError(_)) => None,
            WasmEdgeError::Core(err) => Some(err),
            err => panic!("error code {code:#06x} became {err:?}"),
        }
    }

    #[test]
    fn test_core_error_messages_match_the_runtime() {
        // The SDK has always worded these its own way.
        let own_wording = ["IllegalPath", "ReadError"];
        let mismatches: Vec<_> = runtime_error_codes()
            .into_iter()
            .filter(|(name, _)| !own_wording.contains(&name.as_str()))
            .filter_map(|(name, code)| {
                let message = core_error(code)?.to_string();
                let expected =
                    unsafe { CStr::from_ptr(ffi::WasmEdge_ResultGetMessage(wasm_result(code))) };
                let expected = expected.to_str().unwrap();
                (message != expected).then(|| format!("{name}: {message:?}, not {expected:?}"))
            })
            .collect();
        assert!(mismatches.is_empty(), "{mismatches:#?}");
    }

    #[test]
    fn test_core_error_codes_have_variants() {
        // The C API loads a component only to reject it, so of the component codes only the load
        // ones (0x11xx) can reach the SDK; the rest stay `UnknownError`.
        let unmapped: Vec<_> = runtime_error_codes()
            .into_iter()
            .filter(|&(_, code)| {
                code < 0x1200
                    && check(wasm_result(code)).is_err_and(|err| {
                        matches!(*err, WasmEdgeError::Core(CoreError::UnknownError(_)))
                    })
            })
            .map(|(name, code)| format!("{code:#06x} {name}"))
            .collect();
        assert!(unmapped.is_empty(), "{unmapped:#?}");
    }

    #[test]
    fn test_core_errors_convert_back_to_their_codes() {
        for (name, code) in runtime_error_codes() {
            let Err(err) = check(wasm_result(code)) else {
                continue;
            };
            let WasmEdgeError::Core(err) = *err else {
                panic!("error code {code:#06x} became {err:?}");
            };
            let result = WasmEdge_Result::from(err);
            assert_eq!(unsafe { WasmEdge_ResultGetCode(result) }, code, "{name}");
        }
    }

    #[test]
    fn test_core_errors_have_the_phase_of_the_runtime() {
        // the second byte of a code is its phase, and 0x10 marks the component model
        let misplaced: Vec<_> = runtime_error_codes()
            .into_iter()
            .filter_map(|(name, code)| {
                let err = core_error(code)?;
                let phase = match err {
                    CoreError::Common(_) => 0x00,
                    CoreError::Load(_) => 0x01,
                    CoreError::Validation(_) => 0x02,
                    CoreError::Instantiation(_) => 0x03,
                    CoreError::Execution(_) => 0x04,
                    CoreError::Component(_) => 0x11,
                    CoreError::UnknownError(_) => unreachable!(),
                };
                (phase != code >> 8).then(|| format!("{name} ({code:#06x}): {err:?}"))
            })
            .collect();
        assert!(misplaced.is_empty(), "{misplaced:#?}");
    }

    #[test]
    fn test_list_keeps_the_items_written() {
        // a C list function returns how many items there are, which can be fewer than the room
        let items: Vec<u32> = unsafe {
            list(4, |ptr: *mut u32, len| {
                assert_eq!(len, 4);
                ptr.write(7);
                1
            })
        };
        assert_eq!(items, [7]);

        // or more, of which it writes only as many as fit
        let items: Vec<u32> = unsafe {
            list(2, |ptr: *mut u32, len| {
                for i in 0..len {
                    ptr.add(i as usize).write(i);
                }
                5
            })
        };
        assert_eq!(items, [0, 1]);
    }
}
