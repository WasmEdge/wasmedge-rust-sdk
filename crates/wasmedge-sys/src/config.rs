//! Defines WasmEdge Config struct.

use crate::{ffi, WasmEdgeResult};
use wasmedge_types::{error::WasmEdgeError, RunMode, WasmStandard};
#[cfg(feature = "aot")]
use wasmedge_types::{CompilerOptimizationLevel, CompilerOutputFormat};

/// Defines Config struct used to check/set the configuration options.
///
/// [Config] manages the configuration options, which are used to initiate [Loader](crate::Loader), [Validator](crate::Validator), [Executor](crate::Executor), and [Compiler](crate::Compiler).
///
/// The configuration options are categorized into the following groups:
///
/// - **WebAssembly Proposals**
///
///   This group of options are used to turn on/off the WebAssembly proposals. They are effective to any WasmEdge
///   context created with [Config].
///     
///     - `MultiMemories` enables to use multiple memories within a single Wasm module.
///
///       Also see [Multiple Memories for Wasm](https://github.com/WebAssembly/multi-memory/blob/main/proposals/multi-memory/Overview.md)
///     
///     - `ImportExportMutGlobals` supports mutable imported and exported globals.
///
///       Also see [Import/Export Mutable Globals Proposal](https://github.com/WebAssembly/mutable-global/blob/master/proposals/mutable-global/Overview.md#importexport-mutable-globals).
///
///     - `NonTrapFloatToIntConversions` supports the non-trapping float-to-int conversion.
///
///       Also see [Non-trapping Float-to-int Conversions Proposal](https://github.com/WebAssembly/spec/blob/main/proposals/nontrapping-float-to-int-conversion/Overview.md).
///
///     - `SignExtensionOperators` supports new integer instructions for sign-extending 8-bit, 16-bit, and 32-bit values.
///     
///       Also see [Sign-extension Operators Proposal](https://github.com/WebAssembly/spec/blob/main/proposals/sign-extension-ops/Overview.md).
///
///     - `MultiValue` supports functions and instructions with multiple return values, and blocks with inputs.
///     
///       Also see [Multi-value Extension](https://github.com/WebAssembly/spec/blob/main/proposals/multi-value/Overview.md).
///
///     - `BulkMemoryOperations` supports bulk memory operations.
///
///       Also see [Bulk Memory Operations Proposal](https://github.com/WebAssembly/spec/blob/main/proposals/bulk-memory-operations/Overview.md#motivation-for-bulk-memory-operations).
///
///     - `ReferenceTypes` supports reference types.
///
///       Also see [Reference Types Proposal](https://github.com/WebAssembly/spec/blob/main/proposals/reference-types/Overview.md).
///
///     - `SIMD` supports 128-bit packed SIMD extension to WebAssembly.
///
///       Also see [SIMD Proposal](https://github.com/WebAssembly/spec/blob/main/proposals/simd/SIMD.md).
///  
///     - `RelaxSIMD` supports the relaxed SIMD instructions.
///
///       Also see [Relaxed SIMD Proposal](https://github.com/WebAssembly/relaxed-simd/blob/main/proposals/relaxed-simd/Overview.md).
///
///     - `TailCall` supports tail call optimization.
///
///       Also see [Tail Call Proposal](https://github.com/WebAssembly/tail-call/blob/master/proposals/tail-call/Overview.md).
///
///     - `ExtendedConst` supports extended constant expressions.
///
///       Also see [Extended Const Expressions Proposal](https://github.com/WebAssembly/extended-const/blob/main/proposals/extended-const/Overview.md).
///
///     - `Annotations` supports annotations in WASM text format.
///
///       Also see [Annotations Proposal](https://github.com/WebAssembly/annotations/blob/master/proposals/annotations/Overview.md).
///
///     - `WideArithmetic` supports 128-bit addition and subtraction, and 64-bit multiplication with a 128-bit result.
///
///       Also see [Wide Arithmetic Proposal](https://github.com/WebAssembly/wide-arithmetic/blob/main/proposals/wide-arithmetic/Overview.md).
///
///     - `Memory64` supports 64-bit memory indexes.
///
///       Also see [Memory64 Proposal](https://github.com/WebAssembly/memory64/blob/main/proposals/memory64/Overview.md).
///
///     - `Threads` supports threading feature.
///
///       Also see [Threading Proposal](https://github.com/WebAssembly/threads/blob/main/proposals/threads/Overview.md).
///
///     - `ExceptionHandling` supports exception handling.
///     
///       Also see [Exception Handling Proposal](https://github.com/WebAssembly/exception-handling/blob/main/proposals/exception-handling/Exceptions.md).
///
///     - `FunctionReferences` supports typed function references for WebAssembly.
///
///       Also see [Function References Proposal](https://github.com/WebAssembly/function-references/blob/master/proposals/function-references/Overview.md).
///
///     - `Component` supports the WebAssembly component model. The support is experimental, and the C API of WasmEdge loads core modules only: loading a component fails even with the option on.
///
///       Also see [Component Model Proposal](https://github.com/WebAssembly/component-model/blob/main/design/mvp/Explainer.md).
///
/// - **Loading**
///     - `wat` loads the WebAssembly text format besides the binary format. The support is experimental.
///
/// - **Memory Management**
///     - `max_memory_pages` limits the pages, of 64 KiB each, that a [Memory](crate::Memory) may hold.
///
///     - `max_table_size` limits the elements that a [Table](crate::Table) of a WASM module may hold.
///
/// - **Runtime**
///     - `allow_afunix` allows the use of `AF_UNIX` sockets in the WASI socket implementation.
///
///     - `max_stack_size` limits the bytes of stack that one execution may use.
///
/// - **AOT Compilation**
///
///   The AOT compiler options configure the behavior about optimization level, output format, dump IR,
///   and generic binary.
///
///     - Compiler Optimization Levels
///         - `O0` performs as many optimizations as possible.
///         
///         - `O1` optimizes quickly without destroying debuggability.
///
///         - `02` optimizes for fast execution as much as possible without triggering significant incremental
///           compile time or code size growth.
///
///         - `O3` optimizes for fast execution as much as possible.
///
///         - `Os` optimizes for small code size as much as possible without triggering significant incremental
///           compile time or execution time slowdowns.
///
///         - `Oz` optimizes for small code size as much as possible.
///
///     - Compiler Output Formats
///         - `Native` specifies the output format is native dynamic library (`*.wasm.so`).
///
///         - `Wasm` specifies the output format is WebAssembly with AOT compiled codes in custom section (`*.wasm`).
///     
///     - `dump_ir` determines if AOT compiler generates IR or not.
///
///     - `generic_binary` determines if AOT compiler generates the generic binary or not.
///     
///     - `interruptible` determines if AOT compiler generates interruptible binary or not.
///     
///     The configuration options above are only effective to [Compiler](crate::Compiler).
///
/// - **Runtime Statistics**
///     - `instr_counting` determines if measuring the count of instructions when running a compiled or pure WASM.
///
///     - `cost_measuring` determines if measuring the instruction costs when running a compiled or pure WASM.
///
///     - `time_measuring` determines if measuring the running time when running a compiled or pure WASM.
///
/// - **Execution Mode**
///     - `run_mode` selects the engine used to execute a WASM module: interpreter (default), JIT, or AOT.
///
///       Since WasmEdge 0.17.0, only the AOT mode loads the AOT custom sections from a universal WASM
///       file or `dlopen`s a shared-library WASM artifact; in the other modes, the AOT data is ignored.
///       Since WasmEdge 0.17.2, the other modes reject shared-library WASM artifacts.
///
///       JIT support is not designed yet: WasmEdge compiles in the JIT mode only through its VM API
///       (`WasmEdge_VM*`), which this crate does not wrap, so an [Executor](crate::Executor)
///       interprets the WASM in that mode.
///
/// API users can first set the options of interest, such as those related to the WebAssembly proposals,
/// AOT compiler options, and etc., then apply the configuration
/// to create other WasmEdge runtime structs.
#[derive(Debug)]
pub struct Config {
    pub(crate) inner: InnerConfig,
}
impl Drop for Config {
    fn drop(&mut self) {
        unsafe { ffi::WasmEdge_ConfigureDelete(self.inner.0) }
    }
}
impl Config {
    /// Creates a new [Config].
    ///
    /// # Error
    ///
    /// If fail to create, then an error is returned.
    pub fn create() -> WasmEdgeResult<Self> {
        let ctx = unsafe { ffi::WasmEdge_ConfigureCreate() };
        match ctx.is_null() {
            true => Err(Box::new(WasmEdgeError::ConfigCreate)),
            false => Ok(Self {
                inner: InnerConfig(ctx),
            }),
        }
    }

    /// Sets the maximum number of the memory pages available.
    ///
    /// # Argument
    ///
    /// * `count` - The page count (64KB per page).
    pub fn set_max_memory_pages(&mut self, count: u64) {
        unsafe { ffi::WasmEdge_ConfigureSetMaxMemoryPage(self.inner.0, count) }
    }

    /// Returns the number of the memory pages available.
    pub fn get_max_memory_pages(&self) -> u64 {
        unsafe { ffi::WasmEdge_ConfigureGetMaxMemoryPage(self.inner.0) }
    }

    /// Limits the bytes of stack that one execution may use; going past the limit traps with
    /// [CallStackExhausted](wasmedge_types::error::CoreExecutionError::CallStackExhausted). By
    /// default, the limit is 0, which selects the engine default: 8 MiB in the interpreter, which
    /// counts its own value stack and frames, and 512 KiB of native stack for AOT-compiled code.
    /// [u64::MAX] removes the limit, but then async calls fail: they run on a stack of their own
    /// that has to hold the whole limit, since WasmEdge cannot tell where that stack ends.
    ///
    /// # Argument
    ///
    /// * `size` - The stack size limit in bytes, or 0 for the engine default.
    pub fn set_max_stack_size(&mut self, size: u64) {
        unsafe { ffi::WasmEdge_ConfigureSetMaxStackSize(self.inner.0, size) }
    }

    /// Returns the stack size limit in bytes, where 0 selects the engine default.
    pub fn get_max_stack_size(&self) -> u64 {
        unsafe { ffi::WasmEdge_ConfigureGetMaxStackSize(self.inner.0) }
    }

    /// Limits the elements that a table of a WASM module may hold. By default, the limit is
    /// 10,000,000.
    ///
    /// `table.grow` returns -1 instead of growing a table past the limit. A table that the module
    /// declares larger gets the limit as its size. That is not an error by itself, but registering the
    /// module fails with
    /// [TableOutOfBounds](wasmedge_types::error::CoreExecutionError::TableOutOfBounds) if an active
    /// element segment reaches past the limit. Compilers emit such a segment for indirect calls, and
    /// it fills the whole table.
    ///
    /// # Argument
    ///
    /// * `size` - The maximum number of elements.
    pub fn set_max_table_size(&mut self, size: u64) {
        unsafe { ffi::WasmEdge_ConfigureSetMaxTableSize(self.inner.0, size) }
    }

    /// Returns the maximum number of elements that a table of a WASM module may hold.
    pub fn get_max_table_size(&self) -> u64 {
        unsafe { ffi::WasmEdge_ConfigureGetMaxTableSize(self.inner.0) }
    }

    /// Allows or disallows the use of `AF_UNIX` sockets in the WASI socket implementation.
    /// By default, the option is disabled.
    ///
    /// # Argument
    ///
    /// * `enable` - Whether the option turns on or not.
    pub fn allow_afunix(&mut self, enable: bool) {
        unsafe { ffi::WasmEdge_ConfigureSetAllowAFUNIX(self.inner.0, enable) }
    }

    /// Checks if the `AF_UNIX` sockets option turns on or not.
    pub fn allow_afunix_enabled(&self) -> bool {
        unsafe { ffi::WasmEdge_ConfigureIsAllowAFUNIX(self.inner.0) }
    }

    /// Enables or disables the ImportExportMutGlobals option. By default, the option is enabled.
    ///
    /// # Argument
    ///
    /// * `enable` - Whether the option turns on or not.
    pub fn mutable_globals(&mut self, enable: bool) {
        unsafe {
            if enable {
                ffi::WasmEdge_ConfigureAddProposal(
                    self.inner.0,
                    ffi::WasmEdge_Proposal_ImportExportMutGlobals,
                )
            } else {
                ffi::WasmEdge_ConfigureRemoveProposal(
                    self.inner.0,
                    ffi::WasmEdge_Proposal_ImportExportMutGlobals,
                )
            }
        }
    }

    /// Checks if the ImportExportMutGlobals option turns on or not.
    pub fn mutable_globals_enabled(&self) -> bool {
        unsafe {
            ffi::WasmEdge_ConfigureHasProposal(
                self.inner.0,
                ffi::WasmEdge_Proposal_ImportExportMutGlobals,
            )
        }
    }

    /// Enables or disables the NonTrapFloatToIntConversions option. By default, the option is enabled.
    ///
    /// # Argument
    ///
    /// * `enable` - Whether the option turns on or not.
    pub fn non_trap_conversions(&mut self, enable: bool) {
        unsafe {
            if enable {
                ffi::WasmEdge_ConfigureAddProposal(
                    self.inner.0,
                    ffi::WasmEdge_Proposal_NonTrapFloatToIntConversions,
                )
            } else {
                ffi::WasmEdge_ConfigureRemoveProposal(
                    self.inner.0,
                    ffi::WasmEdge_Proposal_NonTrapFloatToIntConversions,
                )
            }
        }
    }

    /// Checks if the NonTrapFloatToIntConversions option turns on or not.
    pub fn non_trap_conversions_enabled(&self) -> bool {
        unsafe {
            ffi::WasmEdge_ConfigureHasProposal(
                self.inner.0,
                ffi::WasmEdge_Proposal_NonTrapFloatToIntConversions,
            )
        }
    }

    /// Enables or disables the SignExtensionOperators option. By default, the option is enabled.
    ///
    /// # Argument
    ///
    /// * `enable` - Whether the option turns on or not.
    pub fn sign_extension_operators(&mut self, enable: bool) {
        unsafe {
            if enable {
                ffi::WasmEdge_ConfigureAddProposal(
                    self.inner.0,
                    ffi::WasmEdge_Proposal_SignExtensionOperators,
                )
            } else {
                ffi::WasmEdge_ConfigureRemoveProposal(
                    self.inner.0,
                    ffi::WasmEdge_Proposal_SignExtensionOperators,
                )
            }
        }
    }

    /// Checks if the SignExtensionOperators option turns on or not.
    pub fn sign_extension_operators_enabled(&self) -> bool {
        unsafe {
            ffi::WasmEdge_ConfigureHasProposal(
                self.inner.0,
                ffi::WasmEdge_Proposal_SignExtensionOperators,
            )
        }
    }

    /// Enables or disables the MultiValue option. By default, the option is enabled.
    ///
    /// # Argument
    ///
    /// * `enable` - Whether the option turns on or not.
    pub fn multi_value(&mut self, enable: bool) {
        unsafe {
            if enable {
                ffi::WasmEdge_ConfigureAddProposal(self.inner.0, ffi::WasmEdge_Proposal_MultiValue)
            } else {
                ffi::WasmEdge_ConfigureRemoveProposal(
                    self.inner.0,
                    ffi::WasmEdge_Proposal_MultiValue,
                )
            }
        }
    }

    /// Checks if the MultiValue option turns on or not.
    pub fn multi_value_enabled(&self) -> bool {
        unsafe {
            ffi::WasmEdge_ConfigureHasProposal(self.inner.0, ffi::WasmEdge_Proposal_MultiValue)
        }
    }

    /// Enables or disables the BulkMemoryOperations option. By default, the option is enabled.
    ///
    /// Disabling it also disables ReferenceTypes, which depends on it.
    ///
    /// # Argument
    ///
    /// * `enable` - Whether the option turns on or not.
    pub fn bulk_memory_operations(&mut self, enable: bool) {
        unsafe {
            if enable {
                ffi::WasmEdge_ConfigureAddProposal(
                    self.inner.0,
                    ffi::WasmEdge_Proposal_BulkMemoryOperations,
                )
            } else {
                ffi::WasmEdge_ConfigureRemoveProposal(
                    self.inner.0,
                    ffi::WasmEdge_Proposal_BulkMemoryOperations,
                )
            }
        }
    }

    /// Checks if the BulkMemoryOperations option turns on or not.
    pub fn bulk_memory_operations_enabled(&self) -> bool {
        unsafe {
            ffi::WasmEdge_ConfigureHasProposal(
                self.inner.0,
                ffi::WasmEdge_Proposal_BulkMemoryOperations,
            )
        }
    }

    /// Enables or disables the ReferenceTypes option. By default, the option is enabled.
    ///
    /// Enabling it also enables BulkMemoryOperations, which it depends on. Disabling it also
    /// disables FunctionReferences and ExceptionHandling, which depend on it.
    ///
    /// # Argument
    ///
    /// * `enable` - Whether the option turns on or not.
    pub fn reference_types(&mut self, enable: bool) {
        unsafe {
            if enable {
                ffi::WasmEdge_ConfigureAddProposal(
                    self.inner.0,
                    ffi::WasmEdge_Proposal_ReferenceTypes,
                )
            } else {
                ffi::WasmEdge_ConfigureRemoveProposal(
                    self.inner.0,
                    ffi::WasmEdge_Proposal_ReferenceTypes,
                )
            }
        }
    }

    /// Checks if the ReferenceTypes option turns on or not.
    pub fn reference_types_enabled(&self) -> bool {
        unsafe {
            ffi::WasmEdge_ConfigureHasProposal(self.inner.0, ffi::WasmEdge_Proposal_ReferenceTypes)
        }
    }

    /// Enables or disables the SIMD option. By default, the option is enabled.
    ///
    /// Disabling it also disables RelaxSIMD, which depends on it.
    ///
    /// # Argument
    ///
    /// * `enable` - Whether the option turns on or not.
    pub fn simd(&mut self, enable: bool) {
        unsafe {
            if enable {
                ffi::WasmEdge_ConfigureAddProposal(self.inner.0, ffi::WasmEdge_Proposal_SIMD)
            } else {
                ffi::WasmEdge_ConfigureRemoveProposal(self.inner.0, ffi::WasmEdge_Proposal_SIMD)
            }
        }
    }

    /// Checks if the SIMD option turns on or not.
    pub fn simd_enabled(&self) -> bool {
        unsafe { ffi::WasmEdge_ConfigureHasProposal(self.inner.0, ffi::WasmEdge_Proposal_SIMD) }
    }

    /// Enables or disables the RelaxSIMD option. By default, the option is enabled.
    ///
    /// Enabling it also enables SIMD, which it depends on.
    ///
    /// # Argument
    ///
    /// * `enable` - Whether the option turns on or not.
    pub fn relax_simd(&mut self, enable: bool) {
        unsafe {
            if enable {
                ffi::WasmEdge_ConfigureAddProposal(self.inner.0, ffi::WasmEdge_Proposal_RelaxSIMD)
            } else {
                ffi::WasmEdge_ConfigureRemoveProposal(
                    self.inner.0,
                    ffi::WasmEdge_Proposal_RelaxSIMD,
                )
            }
        }
    }

    /// Checks if the RelaxSIMD option turns on or not.
    pub fn relax_simd_enabled(&self) -> bool {
        unsafe {
            ffi::WasmEdge_ConfigureHasProposal(self.inner.0, ffi::WasmEdge_Proposal_RelaxSIMD)
        }
    }

    /// Enables or disables the TailCall option. By default, the option is enabled.
    ///
    /// # Argument
    ///
    /// * `enable` - Whether the option turns on or not.
    pub fn tail_call(&mut self, enable: bool) {
        unsafe {
            if enable {
                ffi::WasmEdge_ConfigureAddProposal(self.inner.0, ffi::WasmEdge_Proposal_TailCall)
            } else {
                ffi::WasmEdge_ConfigureRemoveProposal(self.inner.0, ffi::WasmEdge_Proposal_TailCall)
            }
        }
    }

    /// Checks if the TailCall option turns on or not.
    pub fn tail_call_enabled(&self) -> bool {
        unsafe { ffi::WasmEdge_ConfigureHasProposal(self.inner.0, ffi::WasmEdge_Proposal_TailCall) }
    }

    /// Enables or disables the ExtendedConst option. By default, the option is enabled.
    ///
    /// # Argument
    ///
    /// * `enable` - Whether the option turns on or not.
    pub fn extended_const(&mut self, enable: bool) {
        unsafe {
            if enable {
                ffi::WasmEdge_ConfigureAddProposal(
                    self.inner.0,
                    ffi::WasmEdge_Proposal_ExtendedConst,
                )
            } else {
                ffi::WasmEdge_ConfigureRemoveProposal(
                    self.inner.0,
                    ffi::WasmEdge_Proposal_ExtendedConst,
                )
            }
        }
    }

    /// Checks if the ExtendedConst option turns on or not.
    pub fn extended_const_enabled(&self) -> bool {
        unsafe {
            ffi::WasmEdge_ConfigureHasProposal(self.inner.0, ffi::WasmEdge_Proposal_ExtendedConst)
        }
    }

    /// Enables or disables the Annotations option. By default, the option is disabled.
    ///
    /// The AOT compiler does not support this proposal: compiling fails with
    /// [InvalidAOTConfigure](wasmedge_types::error::CoreCommonError::InvalidAOTConfigure) while
    /// the option is on.
    ///
    /// # Argument
    ///
    /// * `enable` - Whether the option turns on or not.
    pub fn annotations(&mut self, enable: bool) {
        unsafe {
            if enable {
                ffi::WasmEdge_ConfigureAddProposal(self.inner.0, ffi::WasmEdge_Proposal_Annotations)
            } else {
                ffi::WasmEdge_ConfigureRemoveProposal(
                    self.inner.0,
                    ffi::WasmEdge_Proposal_Annotations,
                )
            }
        }
    }

    /// Checks if the Annotations option turns on or not.
    pub fn annotations_enabled(&self) -> bool {
        unsafe {
            ffi::WasmEdge_ConfigureHasProposal(self.inner.0, ffi::WasmEdge_Proposal_Annotations)
        }
    }

    /// Enables or disables the WideArithmetic option. By default, the option is disabled.
    ///
    /// # Argument
    ///
    /// * `enable` - Whether the option turns on or not.
    pub fn wide_arithmetic(&mut self, enable: bool) {
        unsafe {
            if enable {
                ffi::WasmEdge_ConfigureAddProposal(
                    self.inner.0,
                    ffi::WasmEdge_Proposal_WideArithmetic,
                )
            } else {
                ffi::WasmEdge_ConfigureRemoveProposal(
                    self.inner.0,
                    ffi::WasmEdge_Proposal_WideArithmetic,
                )
            }
        }
    }

    /// Checks if the WideArithmetic option turns on or not.
    pub fn wide_arithmetic_enabled(&self) -> bool {
        unsafe {
            ffi::WasmEdge_ConfigureHasProposal(self.inner.0, ffi::WasmEdge_Proposal_WideArithmetic)
        }
    }

    /// Enables or disables the Memory64 option. By default, the option is enabled.
    ///
    /// # Argument
    ///
    /// * `enable` - Whether the option turns on or not.
    pub fn memory64(&mut self, enable: bool) {
        unsafe {
            if enable {
                ffi::WasmEdge_ConfigureAddProposal(self.inner.0, ffi::WasmEdge_Proposal_Memory64)
            } else {
                ffi::WasmEdge_ConfigureRemoveProposal(self.inner.0, ffi::WasmEdge_Proposal_Memory64)
            }
        }
    }

    /// Checks if the Memory64 option turns on or not.
    pub fn memory64_enabled(&self) -> bool {
        unsafe { ffi::WasmEdge_ConfigureHasProposal(self.inner.0, ffi::WasmEdge_Proposal_Memory64) }
    }

    /// Enables or disables the Threads option. By default, the option is disabled.
    ///
    /// # Argument
    ///
    /// * `enable` - Whether the option turns on or not.
    pub fn threads(&mut self, enable: bool) {
        unsafe {
            if enable {
                ffi::WasmEdge_ConfigureAddProposal(self.inner.0, ffi::WasmEdge_Proposal_Threads)
            } else {
                ffi::WasmEdge_ConfigureRemoveProposal(self.inner.0, ffi::WasmEdge_Proposal_Threads)
            }
        }
    }

    /// Checks if the Threads option turns on or not.
    pub fn threads_enabled(&self) -> bool {
        unsafe { ffi::WasmEdge_ConfigureHasProposal(self.inner.0, ffi::WasmEdge_Proposal_Threads) }
    }

    /// Enables or disables the GC option. By default, the option is enabled.
    ///
    /// Enabling it also enables FunctionReferences, which it depends on.
    ///
    /// # Argument
    ///
    /// * `enable` - Whether the option turns on or not.
    pub fn gc(&mut self, enable: bool) {
        unsafe {
            if enable {
                ffi::WasmEdge_ConfigureAddProposal(self.inner.0, ffi::WasmEdge_Proposal_GC)
            } else {
                ffi::WasmEdge_ConfigureRemoveProposal(self.inner.0, ffi::WasmEdge_Proposal_GC)
            }
        }
    }

    /// Checks if the GC option turns on or not.
    pub fn gc_enabled(&self) -> bool {
        unsafe { ffi::WasmEdge_ConfigureHasProposal(self.inner.0, ffi::WasmEdge_Proposal_GC) }
    }

    /// Enables or disables the ExceptionHandling option. By default, the option is enabled.
    ///
    /// Enabling it also enables ReferenceTypes, which it depends on.
    ///
    /// # Argument
    ///
    /// * `enable` - Whether the option turns on or not.
    pub fn exception_handling(&mut self, enable: bool) {
        unsafe {
            if enable {
                ffi::WasmEdge_ConfigureAddProposal(
                    self.inner.0,
                    ffi::WasmEdge_Proposal_ExceptionHandling,
                )
            } else {
                ffi::WasmEdge_ConfigureRemoveProposal(
                    self.inner.0,
                    ffi::WasmEdge_Proposal_ExceptionHandling,
                )
            }
        }
    }

    /// Checks if the ExceptionHandling option turns on or not.
    pub fn exception_handling_enabled(&self) -> bool {
        unsafe {
            ffi::WasmEdge_ConfigureHasProposal(
                self.inner.0,
                ffi::WasmEdge_Proposal_ExceptionHandling,
            )
        }
    }

    /// Enables or disables the FunctionReferences option. By default, the option is enabled.
    ///
    /// Enabling it also enables ReferenceTypes, which it depends on. Disabling it also disables
    /// GC, which depends on it.
    ///
    /// # Argument
    ///
    /// * `enable` - Whether the option turns on or not.
    pub fn function_references(&mut self, enable: bool) {
        unsafe {
            if enable {
                ffi::WasmEdge_ConfigureAddProposal(
                    self.inner.0,
                    ffi::WasmEdge_Proposal_FunctionReferences,
                )
            } else {
                ffi::WasmEdge_ConfigureRemoveProposal(
                    self.inner.0,
                    ffi::WasmEdge_Proposal_FunctionReferences,
                )
            }
        }
    }

    /// Checks if the FunctionReferences option turns on or not.
    pub fn function_references_enabled(&self) -> bool {
        unsafe {
            ffi::WasmEdge_ConfigureHasProposal(
                self.inner.0,
                ffi::WasmEdge_Proposal_FunctionReferences,
            )
        }
    }

    /// Enables or disables the MultiMemories option. By default, the option is enabled.
    ///
    /// # Argument
    ///
    /// * `enable` - Whether the option turns on or not.
    pub fn multi_memories(&mut self, enable: bool) {
        unsafe {
            if enable {
                ffi::WasmEdge_ConfigureAddProposal(
                    self.inner.0,
                    ffi::WasmEdge_Proposal_MultiMemories,
                )
            } else {
                ffi::WasmEdge_ConfigureRemoveProposal(
                    self.inner.0,
                    ffi::WasmEdge_Proposal_MultiMemories,
                )
            }
        }
    }

    /// Checks if the MultiMemories option turns on or not.
    pub fn multi_memories_enabled(&self) -> bool {
        unsafe {
            ffi::WasmEdge_ConfigureHasProposal(self.inner.0, ffi::WasmEdge_Proposal_MultiMemories)
        }
    }

    /// Enables or disables the Component option. By default, the option is disabled.
    ///
    /// Notice that the WebAssembly component model support in WasmEdge is experimental, and that its
    /// C API loads core modules only: loading a component fails even with the option on.
    ///
    /// # Argument
    ///
    /// * `enable` - Whether the option turns on or not.
    pub fn component_model(&mut self, enable: bool) {
        unsafe {
            if enable {
                ffi::WasmEdge_ConfigureAddProposal(self.inner.0, ffi::WasmEdge_Proposal_Component)
            } else {
                ffi::WasmEdge_ConfigureRemoveProposal(
                    self.inner.0,
                    ffi::WasmEdge_Proposal_Component,
                )
            }
        }
    }

    /// Checks if the Component option turns on or not.
    pub fn component_model_enabled(&self) -> bool {
        unsafe {
            ffi::WasmEdge_ConfigureHasProposal(self.inner.0, ffi::WasmEdge_Proposal_Component)
        }
    }

    /// Enables or disables loading the WebAssembly text format. By default, the option is disabled.
    ///
    /// When it is on, [Loader::from_bytes](crate::Loader::from_bytes) and
    /// `Compiler::compile_from_bytes` take WAT text as well as WASM binaries.
    /// [Loader::from_file](crate::Loader::from_file) reads `.wat` files without it.
    ///
    /// Notice that the WAT support in WasmEdge is experimental. A WasmEdge library built without
    /// it ignores the option.
    ///
    /// # Argument
    ///
    /// * `enable` - Whether the option turns on or not.
    pub fn wat(&mut self, enable: bool) {
        unsafe { ffi::WasmEdge_ConfigureSetEnableWAT(self.inner.0, enable) }
    }

    /// Checks if loading the WebAssembly text format turns on or not.
    pub fn wat_enabled(&self) -> bool {
        unsafe { ffi::WasmEdge_ConfigureIsEnableWAT(self.inner.0) }
    }

    /// Resets the enabled proposals to the preset of the given WebAssembly standard.
    ///
    /// All proposals set before this call are overwritten; the proposals that do not belong to
    /// the given standard, such as `Annotations`, `Threads`, and `Component`, are disabled.
    ///
    /// # Argument
    ///
    /// * `standard` - The WebAssembly standard whose proposal preset is applied.
    pub fn set_wasm_standard(&mut self, standard: WasmStandard) {
        unsafe {
            ffi::WasmEdge_ConfigureSetWASMStandard(
                self.inner.0,
                u32::from(standard) as ffi::WasmEdge_Standard,
            )
        }
    }

    /// Sets the execution mode: interpreter, JIT, or AOT. By default, the mode is
    /// [RunMode::Interpreter].
    ///
    /// Since WasmEdge 0.17.0, only [RunMode::Aot] loads the AOT custom sections from a universal
    /// WASM file or `dlopen`s a shared-library WASM artifact; in the other modes, the AOT data is
    /// ignored. Since WasmEdge 0.17.2, the other modes reject shared-library WASM artifacts
    /// instead of reloading their embedded WASM.
    ///
    /// JIT support is not designed yet: WasmEdge compiles in [RunMode::Jit] only through its VM
    /// API (`WasmEdge_VM*`), which this crate does not wrap, so an [Executor](crate::Executor)
    /// interprets the WASM in that mode. The mode is deprecated because it cannot be used until
    /// that support is designed.
    ///
    /// # Argument
    ///
    /// * `mode` - The execution mode to set.
    pub fn set_run_mode(&mut self, mode: RunMode) {
        unsafe {
            ffi::WasmEdge_ConfigureSetRunMode(
                self.inner.0,
                u32::from(mode) as ffi::WasmEdge_RunMode,
            )
        }
    }

    /// Returns the execution mode.
    pub fn get_run_mode(&self) -> RunMode {
        let mode = unsafe { ffi::WasmEdge_ConfigureGetRunMode(self.inner.0) };
        (mode as u32).into()
    }

    /// Enables or disables the `ForceInterpreter` option. By default, the option is disabled.
    ///
    /// # Argument
    ///
    /// * `enable` - Whether the option turns on or not.
    #[deprecated(
        note = "use `set_run_mode` instead; since WasmEdge 0.17.0, passing `false` is a no-op"
    )]
    pub fn interpreter_mode(&mut self, enable: bool) {
        unsafe { ffi::WasmEdge_ConfigureSetForceInterpreter(self.inner.0, enable) }
    }

    /// Checks if the `ForceInterpreter` option turns on or not.
    #[deprecated(note = "use `get_run_mode` instead")]
    pub fn interpreter_mode_enabled(&self) -> bool {
        unsafe { ffi::WasmEdge_ConfigureIsForceInterpreter(self.inner.0) }
    }

    // For AOT compiler

    /// Sets the optimization level of AOT compiler. By default, the optimization level is `O3`.
    ///
    /// Notice that this function is only available when the `aot` feature is enabled.
    ///
    /// # Argument
    ///
    /// * `opt_level` - The optimization level of AOT compiler.
    #[cfg(feature = "aot")]
    #[cfg_attr(docsrs, doc(cfg(feature = "aot")))]
    pub fn set_aot_optimization_level(&mut self, opt_level: CompilerOptimizationLevel) {
        unsafe {
            ffi::WasmEdge_ConfigureCompilerSetOptimizationLevel(
                self.inner.0,
                opt_level as ffi::WasmEdge_CompilerOptimizationLevel,
            )
        }
    }

    /// Returns the optimization level of AOT compiler.
    ///
    /// Notice that this function is only available when the `aot` feature is enabled.
    #[cfg(feature = "aot")]
    #[cfg_attr(docsrs, doc(cfg(feature = "aot")))]
    pub fn get_aot_optimization_level(&self) -> CompilerOptimizationLevel {
        let level = unsafe { ffi::WasmEdge_ConfigureCompilerGetOptimizationLevel(self.inner.0) };
        level.into()
    }

    /// Sets the output binary format of AOT compiler. By default, the compiler output format is `Wasm`.
    ///
    /// Notice that this function is only available when the `aot` feature is enabled.
    ///
    /// # Argument
    ///
    /// * `format` - The format of the output binary.
    #[cfg(feature = "aot")]
    #[cfg_attr(docsrs, doc(cfg(feature = "aot")))]
    pub fn set_aot_compiler_output_format(&mut self, format: CompilerOutputFormat) {
        unsafe {
            ffi::WasmEdge_ConfigureCompilerSetOutputFormat(
                self.inner.0,
                format as ffi::WasmEdge_CompilerOutputFormat,
            )
        }
    }

    /// Returns the output binary format of AOT compiler.
    ///
    /// Notice that this function is only available when the `aot` feature is enabled.
    #[cfg(feature = "aot")]
    #[cfg_attr(docsrs, doc(cfg(feature = "aot")))]
    pub fn get_aot_compiler_output_format(&self) -> CompilerOutputFormat {
        let value = unsafe { ffi::WasmEdge_ConfigureCompilerGetOutputFormat(self.inner.0) };
        value.into()
    }

    /// Sets the dump IR option of AOT compiler. By default, the option is disabled.
    ///
    /// Notice that this function is only available when the `aot` feature is enabled.
    ///
    /// # Argument
    ///
    /// * `flag` - Whether dump ir or not.
    #[cfg(feature = "aot")]
    #[cfg_attr(docsrs, doc(cfg(feature = "aot")))]
    pub fn dump_ir(&mut self, flag: bool) {
        unsafe { ffi::WasmEdge_ConfigureCompilerSetDumpIR(self.inner.0, flag) }
    }

    /// Checks if the dump IR option turns on or not.
    ///
    /// Notice that this function is only available when the `aot` feature is enabled.
    #[cfg(feature = "aot")]
    #[cfg_attr(docsrs, doc(cfg(feature = "aot")))]
    pub fn dump_ir_enabled(&self) -> bool {
        unsafe { ffi::WasmEdge_ConfigureCompilerIsDumpIR(self.inner.0) }
    }

    /// Sets the generic binary option of AOT compiler. By default, the option is disabled.
    ///
    /// Notice that this function is only available when the `aot` feature is enabled.
    ///
    /// # Argument
    ///
    /// * `flag` - Whether generate the generic binary or not when perform AOT compilation.
    #[cfg(feature = "aot")]
    #[cfg_attr(docsrs, doc(cfg(feature = "aot")))]
    pub fn generic_binary(&mut self, flag: bool) {
        unsafe { ffi::WasmEdge_ConfigureCompilerSetGenericBinary(self.inner.0, flag) }
    }

    /// Checks if the generic binary option of AOT compiler turns on or not.
    ///
    /// Notice that this function is only available when the `aot` feature is enabled.
    #[cfg(feature = "aot")]
    #[cfg_attr(docsrs, doc(cfg(feature = "aot")))]
    pub fn generic_binary_enabled(&self) -> bool {
        unsafe { ffi::WasmEdge_ConfigureCompilerIsGenericBinary(self.inner.0) }
    }

    /// Enables or Disables the `Interruptible` option of AOT compiler. This option determines to generate interruptible binary or not when compilation in AOT compiler. By default, the option is disabled.
    ///
    /// Notice that this function is only available when the `aot` feature is enabled.
    ///
    /// # Argument
    ///
    /// * `enable` - Whether turn on the `Interruptible` option.
    #[cfg(feature = "aot")]
    #[cfg_attr(docsrs, doc(cfg(feature = "aot")))]
    pub fn interruptible(&mut self, enable: bool) {
        unsafe { ffi::WasmEdge_ConfigureCompilerSetInterruptible(self.inner.0, enable) }
    }

    /// Checks if the `Interruptible` option of AOT Compiler turns on or not.
    ///
    /// Notice that this function is only available when the `aot` feature is enabled.
    #[cfg(feature = "aot")]
    #[cfg_attr(docsrs, doc(cfg(feature = "aot")))]
    pub fn interruptible_enabled(&self) -> bool {
        unsafe { ffi::WasmEdge_ConfigureCompilerIsInterruptible(self.inner.0) }
    }

    // For Statistics

    /// Sets the instruction counting option. By default, the option is disabled.
    ///
    /// # Argument
    ///
    /// * `flag` - Whether support instruction counting or not when execution after AOT compilation.
    pub fn count_instructions(&mut self, flag: bool) {
        unsafe { ffi::WasmEdge_ConfigureStatisticsSetInstructionCounting(self.inner.0, flag) }
    }

    /// Checks if the instruction counting option turns on or not.
    pub fn is_instruction_counting(&self) -> bool {
        unsafe { ffi::WasmEdge_ConfigureStatisticsIsInstructionCounting(self.inner.0) }
    }

    /// Sets the cost measuring option. By default, the option is disabled.
    ///
    /// # Argument
    ///
    /// * `flag` - Whether support cost measuring or not when execution after AOT compilation.
    pub fn measure_cost(&mut self, flag: bool) {
        unsafe { ffi::WasmEdge_ConfigureStatisticsSetCostMeasuring(self.inner.0, flag) }
    }

    /// Checks if the cost measuring option turns on or not.
    pub fn is_cost_measuring(&self) -> bool {
        unsafe { ffi::WasmEdge_ConfigureStatisticsIsCostMeasuring(self.inner.0) }
    }

    /// Sets the time measuring option. By default, the option is disabled.
    ///
    /// # Argument
    ///
    /// * `flag` - Whether support time measuring or not when execution after AOT compilation.
    pub fn measure_time(&mut self, flag: bool) {
        unsafe { ffi::WasmEdge_ConfigureStatisticsSetTimeMeasuring(self.inner.0, flag) }
    }

    /// Checks if the time measuring option turns on or not.
    pub fn is_time_measuring(&self) -> bool {
        unsafe { ffi::WasmEdge_ConfigureStatisticsIsTimeMeasuring(self.inner.0) }
    }

    /// Provides a raw pointer to the inner Configure context.
    #[cfg(feature = "ffi")]
    #[cfg_attr(docsrs, doc(cfg(feature = "ffi")))]
    pub fn as_ptr(&self) -> *const ffi::WasmEdge_ConfigureContext {
        self.inner.0 as *const _
    }
}

#[derive(Debug)]
pub(crate) struct InnerConfig(pub(crate) *mut ffi::WasmEdge_ConfigureContext);
unsafe impl Send for InnerConfig {}
unsafe impl Sync for InnerConfig {}

#[cfg(test)]
mod tests {
    use super::*;
    use std::thread;

    #[test]
    fn test_config_options() {
        // create a Config instance
        let result = Config::create();
        assert!(result.is_ok());
        let mut config = result.unwrap();

        // check default settings
        // Note: multi_memories is enabled by default in WasmEdge 0.16.1+
        assert!(config.multi_memories_enabled());
        assert!(!config.annotations_enabled());
        assert!(!config.wide_arithmetic_enabled());
        assert!(config.bulk_memory_operations_enabled());
        // Note: exception_handling is enabled by default in WasmEdge 0.16.1+
        assert!(config.exception_handling_enabled());
        // Note: function_references is enabled by default in WasmEdge 0.16.1+
        assert!(config.function_references_enabled());
        // Note: memory64 is enabled by default in WasmEdge 0.17.0+
        assert!(config.memory64_enabled());
        assert!(config.multi_value_enabled());
        assert!(config.mutable_globals_enabled());
        assert!(config.non_trap_conversions_enabled());
        assert!(config.sign_extension_operators_enabled());
        assert!(config.reference_types_enabled());
        assert!(config.simd_enabled());
        // Note: relax_simd is enabled by default in WasmEdge 0.17.0+
        assert!(config.relax_simd_enabled());
        // Note: extended_const is enabled by default in WasmEdge 0.17.0+
        assert!(config.extended_const_enabled());
        // Note: tail_call is enabled by default in WasmEdge 0.16.1+
        assert!(config.tail_call_enabled());
        assert!(!config.threads_enabled());
        // Note: gc is enabled by default in WasmEdge 0.16.1+
        assert!(config.gc_enabled());
        assert!(!config.component_model_enabled());
        assert!(!config.wat_enabled());
        assert!(!config.allow_afunix_enabled());
        assert!(!config.is_cost_measuring());
        #[cfg(feature = "aot")]
        assert!(!config.dump_ir_enabled());
        #[cfg(feature = "aot")]
        #[cfg(feature = "aot")]
        assert!(!config.generic_binary_enabled());
        assert!(!config.is_instruction_counting());
        assert!(!config.is_time_measuring());
        assert_eq!(config.get_max_memory_pages(), 65536);
        assert_eq!(config.get_max_stack_size(), 0);
        assert_eq!(config.get_max_table_size(), 10_000_000);
        #[cfg(feature = "aot")]
        assert_eq!(
            config.get_aot_optimization_level(),
            CompilerOptimizationLevel::O3,
        );
        #[cfg(feature = "aot")]
        assert_eq!(
            config.get_aot_compiler_output_format(),
            CompilerOutputFormat::Wasm,
        );
        // Note: the default run mode is interpreter since WasmEdge 0.17.0
        assert_eq!(config.get_run_mode(), RunMode::Interpreter);
        #[cfg(feature = "aot")]
        assert!(!config.interruptible_enabled());

        // set options
        config.multi_memories(true);
        config.annotations(true);
        config.wide_arithmetic(true);
        config.bulk_memory_operations(false);
        config.exception_handling(true);
        config.memory64(true);
        config.multi_value(false);
        config.mutable_globals(false);
        config.non_trap_conversions(false);
        config.sign_extension_operators(false);
        config.reference_types(false);
        config.simd(false);
        config.relax_simd(false);
        config.extended_const(false);
        config.tail_call(true);
        config.threads(true);
        config.component_model(true);
        config.allow_afunix(true);
        config.measure_cost(true);
        config.measure_time(true);
        #[cfg(feature = "aot")]
        config.dump_ir(true);
        #[cfg(feature = "aot")]
        config.generic_binary(true);
        config.count_instructions(true);
        config.set_run_mode(RunMode::Aot);

        // check new settings
        assert!(config.multi_memories_enabled());
        assert!(config.annotations_enabled());
        assert!(config.wide_arithmetic_enabled());
        // exception_handling(true) turned bulk_memory_operations back on, and then
        // reference_types(false) turned off what depends on it
        assert!(config.bulk_memory_operations_enabled());
        assert!(!config.exception_handling_enabled());
        assert!(!config.function_references_enabled());
        assert!(config.memory64_enabled());
        assert!(!config.multi_value_enabled());
        assert!(!config.mutable_globals_enabled());
        assert!(!config.non_trap_conversions_enabled());
        assert!(!config.sign_extension_operators_enabled());
        assert!(!config.reference_types_enabled());
        assert!(!config.simd_enabled());
        assert!(!config.relax_simd_enabled());
        assert!(!config.extended_const_enabled());
        assert!(config.tail_call_enabled());
        assert!(config.threads_enabled());
        assert!(config.component_model_enabled());
        assert!(config.allow_afunix_enabled());
        assert!(config.is_cost_measuring());
        #[cfg(feature = "aot")]
        assert!(config.dump_ir_enabled());
        #[cfg(feature = "aot")]
        assert!(config.generic_binary_enabled());
        assert!(config.is_instruction_counting());
        assert!(config.is_time_measuring());
        assert_eq!(config.get_run_mode(), RunMode::Aot);

        // check the run mode round-trip
        #[allow(deprecated)]
        {
            config.set_run_mode(RunMode::Jit);
            assert_eq!(config.get_run_mode(), RunMode::Jit);
        }
        config.set_run_mode(RunMode::Interpreter);
        assert_eq!(config.get_run_mode(), RunMode::Interpreter);

        // check function_references
        // Enabling function_references also enables reference_types.
        config.function_references(true);
        assert!(config.function_references_enabled());
        assert!(config.reference_types_enabled());

        // Disabling it leaves reference_types enabled.
        config.function_references(false);
        assert!(!config.function_references_enabled());
        assert!(config.reference_types_enabled());

        // check gc
        // Enabling gc also enables reference_types and function_references.
        config.gc(true);
        assert!(config.function_references_enabled());
        assert!(config.reference_types_enabled());
        assert!(config.gc_enabled());

        config.gc(false);
        assert!(config.function_references_enabled());
        assert!(config.reference_types_enabled());
        assert!(!config.gc_enabled());

        // set maximum memory pages, up to the u64 that memory64 needs
        config.set_max_memory_pages(10);
        assert_eq!(config.get_max_memory_pages(), 10);
        config.set_max_memory_pages(1 << 32);
        assert_eq!(config.get_max_memory_pages(), 1 << 32);
        config.set_max_memory_pages(10);

        // set the stack size limit
        config.set_max_stack_size(1 << 20);
        assert_eq!(config.get_max_stack_size(), 1 << 20);
        config.set_max_stack_size(u64::MAX);
        assert_eq!(config.get_max_stack_size(), u64::MAX);

        // load the WAT text format
        config.wat(true);
        assert!(config.wat_enabled());

        // set the table size limit, up to the u64 that memory64 needs
        config.set_max_table_size(1 << 32);
        assert_eq!(config.get_max_table_size(), 1 << 32);
        #[cfg(feature = "aot")]
        config.set_aot_optimization_level(CompilerOptimizationLevel::Oz);
        #[cfg(feature = "aot")]
        assert_eq!(
            config.get_aot_optimization_level(),
            CompilerOptimizationLevel::Oz
        );
        #[cfg(feature = "aot")]
        config.set_aot_compiler_output_format(CompilerOutputFormat::Native);
        #[cfg(feature = "aot")]
        assert_eq!(
            config.get_aot_compiler_output_format(),
            CompilerOutputFormat::Native,
        );
    }

    #[test]
    fn test_config_wasm_standard() {
        // create a Config instance
        let result = Config::create();
        assert!(result.is_ok());
        let mut config = result.unwrap();

        // WASM 1.0: only the ImportExportMutGlobals proposal is enabled
        config.set_wasm_standard(WasmStandard::Wasm1);
        assert!(config.mutable_globals_enabled());
        assert!(!config.non_trap_conversions_enabled());
        assert!(!config.sign_extension_operators_enabled());
        assert!(!config.multi_value_enabled());
        assert!(!config.bulk_memory_operations_enabled());
        assert!(!config.reference_types_enabled());
        assert!(!config.simd_enabled());
        assert!(!config.relax_simd_enabled());
        assert!(!config.tail_call_enabled());
        assert!(!config.extended_const_enabled());
        assert!(!config.function_references_enabled());
        assert!(!config.gc_enabled());
        assert!(!config.multi_memories_enabled());
        assert!(!config.exception_handling_enabled());
        assert!(!config.memory64_enabled());
        assert!(!config.annotations_enabled());
        assert!(!config.threads_enabled());
        assert!(!config.component_model_enabled());

        // WASM 2.0: WASM 1.0 plus the WASM 2.0 proposals
        config.set_wasm_standard(WasmStandard::Wasm2);
        assert!(config.mutable_globals_enabled());
        assert!(config.non_trap_conversions_enabled());
        assert!(config.sign_extension_operators_enabled());
        assert!(config.multi_value_enabled());
        assert!(config.bulk_memory_operations_enabled());
        assert!(config.reference_types_enabled());
        assert!(config.simd_enabled());
        assert!(!config.relax_simd_enabled());
        assert!(!config.tail_call_enabled());
        assert!(!config.extended_const_enabled());
        assert!(!config.function_references_enabled());
        assert!(!config.gc_enabled());
        assert!(!config.multi_memories_enabled());
        assert!(!config.exception_handling_enabled());
        assert!(!config.memory64_enabled());

        // WASM 3.0: WASM 2.0 plus the WASM 3.0 proposals; matches the default proposal set
        config.set_wasm_standard(WasmStandard::Wasm3);
        assert!(config.mutable_globals_enabled());
        assert!(config.non_trap_conversions_enabled());
        assert!(config.sign_extension_operators_enabled());
        assert!(config.multi_value_enabled());
        assert!(config.bulk_memory_operations_enabled());
        assert!(config.reference_types_enabled());
        assert!(config.simd_enabled());
        assert!(config.relax_simd_enabled());
        assert!(config.tail_call_enabled());
        assert!(config.extended_const_enabled());
        assert!(config.function_references_enabled());
        assert!(config.gc_enabled());
        assert!(config.multi_memories_enabled());
        assert!(config.exception_handling_enabled());
        assert!(config.memory64_enabled());
        assert!(!config.annotations_enabled());
        assert!(!config.wide_arithmetic_enabled());
        assert!(!config.threads_enabled());
        assert!(!config.component_model_enabled());

        // applying a standard overwrites the proposals set before
        config.threads(true);
        config.component_model(true);
        config.set_wasm_standard(WasmStandard::Wasm3);
        assert!(!config.threads_enabled());
        assert!(!config.component_model_enabled());
    }

    #[test]
    fn test_config_send() {
        // create a Config instance
        let result = Config::create();
        assert!(result.is_ok());
        let mut config = result.unwrap();

        let handle = thread::spawn(move || {
            // check default settings
            // Note: multi_memories is enabled by default in WasmEdge 0.16.1+
            assert!(config.multi_memories_enabled());
            assert!(!config.annotations_enabled());
            assert!(config.bulk_memory_operations_enabled());
            // Note: exception_handling is enabled by default in WasmEdge 0.16.1+
            assert!(config.exception_handling_enabled());
            // Note: function_references is enabled by default in WasmEdge 0.16.1+
            assert!(config.function_references_enabled());
            // Note: memory64 is enabled by default in WasmEdge 0.17.0+
            assert!(config.memory64_enabled());
            assert!(config.reference_types_enabled());
            assert!(config.simd_enabled());
            // Note: tail_call is enabled by default in WasmEdge 0.16.1+
            assert!(config.tail_call_enabled());
            assert!(!config.threads_enabled());
            // Note: gc is enabled by default in WasmEdge 0.16.1+
            assert!(config.gc_enabled());
            assert!(!config.is_cost_measuring());
            #[cfg(feature = "aot")]
            assert!(!config.dump_ir_enabled());
            #[cfg(feature = "aot")]
            assert!(!config.generic_binary_enabled());
            assert!(!config.is_instruction_counting());
            assert!(!config.is_time_measuring());
            assert_eq!(config.get_max_memory_pages(), 65536);
            #[cfg(feature = "aot")]
            assert_eq!(
                config.get_aot_optimization_level(),
                CompilerOptimizationLevel::O3,
            );
            #[cfg(feature = "aot")]
            assert_eq!(
                config.get_aot_compiler_output_format(),
                CompilerOutputFormat::Wasm,
            );

            // set options
            config.multi_memories(true);
            config.annotations(true);
            config.bulk_memory_operations(false);
            config.exception_handling(true);
            config.memory64(true);
            config.reference_types(false);
            config.simd(false);
            config.tail_call(true);
            config.threads(true);
            config.measure_cost(true);
            config.measure_time(true);
            #[cfg(feature = "aot")]
            config.dump_ir(true);
            #[cfg(feature = "aot")]
            config.generic_binary(true);
            config.count_instructions(true);

            // check new settings
            assert!(config.multi_memories_enabled());
            assert!(config.annotations_enabled());
            // exception_handling(true) turned bulk_memory_operations back on, and then
            // reference_types(false) turned off what depends on it
            assert!(config.bulk_memory_operations_enabled());
            assert!(!config.exception_handling_enabled());
            assert!(!config.function_references_enabled());
            assert!(config.memory64_enabled());
            assert!(!config.reference_types_enabled());
            assert!(!config.simd_enabled());
            assert!(config.tail_call_enabled());
            assert!(config.threads_enabled());
            assert!(!config.gc_enabled());
            assert!(config.is_cost_measuring());
            #[cfg(feature = "aot")]
            assert!(config.dump_ir_enabled());
            #[cfg(feature = "aot")]
            assert!(config.generic_binary_enabled());
            assert!(config.is_instruction_counting());
            assert!(config.is_time_measuring());
        });

        handle.join().unwrap();
    }

    #[test]
    fn test_config_sync() {
        // create a Config instance
        let result = Config::create();
        assert!(result.is_ok());
        let config = result.unwrap();

        thread::scope(|s| {
            s.spawn(|| {
                {
                    // check default settings
                    // Note: multi_memories is enabled by default in WasmEdge 0.16.1+
                    assert!(config.multi_memories_enabled());
                    assert!(!config.annotations_enabled());
                    assert!(config.bulk_memory_operations_enabled());
                    // Note: exception_handling is enabled by default in WasmEdge 0.16.1+
                    assert!(config.exception_handling_enabled());
                    // Note: function_references is enabled by default in WasmEdge 0.16.1+
                    assert!(config.function_references_enabled());
                    // Note: memory64 is enabled by default in WasmEdge 0.17.0+
                    assert!(config.memory64_enabled());
                    assert!(config.reference_types_enabled());
                    assert!(config.simd_enabled());
                    // Note: tail_call is enabled by default in WasmEdge 0.16.1+
                    assert!(config.tail_call_enabled());
                    assert!(!config.threads_enabled());
                    // Note: gc is enabled by default in WasmEdge 0.16.1+
                    assert!(config.gc_enabled());
                    assert!(!config.is_cost_measuring());
                    assert!(!config.is_instruction_counting());
                    assert!(!config.is_time_measuring());
                    assert_eq!(config.get_max_memory_pages(), 65536);
                }
            })
            .join()
            .unwrap();
        });
    }
}
