# Changelog

All notable changes to this project will be documented in this file.

## [0.19.0] - 2026-12-23

### ⛰️  Features

- *(sys)* Add get_table_mut to write to an exported table
- *(sys)* Create memories and tables with a size limit
- *(sys)* [**breaking**] Upgrade to WasmEdge 0.19.0
- *(types)* [**breaking**] Name the errors as WasmEdge 0.19.0 does
- *(uncategorized)* Load WAT text with the experimental wat option
- *(uncategorized)* Limit the size of tables, to 10000000 elements by default
- *(uncategorized)* Add the wide arithmetic proposal
- *(uncategorized)* [**breaking**] Turn proposals on and off together with the ones they depend on

### 🐛 Bug Fixes

- *(async-wasi)* Do not let the timeout of poll_oneoff overflow
- *(async-wasi)* Report 0 for a file time before 1970
- *(async-wasi)* Return an error when an in-memory file gets too large
- *(async-wasi)* Do not remove the directory of the descriptor itself
- *(async-wasi)* Check the length of the buffer in sock_getaddrinfo
- *(async-wasi)* Accept a buffer longer than the name of a preopen
- *(async-wasi)* Return an error for a rename to an unknown descriptor
- *(async-wasi)* Keep a socket blocking when its timeout is set
- *(async-wasi)* Take the microseconds of a socket timeout as such
- *(async-wasi)* Report an elapsed clock in poll_oneoff
- *(sys)* Return None from extern_ref for an object of the guest
- *(sys)* Return an error for types that the SDK does not have
- *(sys)* Return no values from a call that proc_exit ends
- *(sys)* Return an error when WASI refuses a descriptor
- *(sys)* Free the statistics once, after the last user
- *(sys)* Do not free the name of a module in ImportModule::from_raw
- *(sys)* Correct two function types of the async WASI module
- *(types)* [**breaking**] Put SharedMemoryNoMax among the validation errors
- *(uncategorized)* Accept colons in the path of a NNPreload string

### 📚 Documentation

- *(examples)* Drop openssl@3 from the GGML guide
- *(examples)* Run the WASI-NN guides on WasmEdge 0.19.0
- *(sys)* Say that init_wasi keeps the directories of an earlier call
- *(sys)* Do not link to Compiler from Config
- *(sys)* Say that is_null_ref is false for numbers since 0.19.0
- *(uncategorized)* Say that O0 disables optimizations
- *(uncategorized)* Say that a function reference must not outlive its instance
- *(uncategorized)* Say that plug-ins of older releases are skipped
- *(uncategorized)* Say that the C API loads no components
- *(uncategorized)* Cover the other forms of a preopened directory
- *(uncategorized)* Say that 0.19.0 moved SIMD and atomics in the cost table
- *(uncategorized)* Say that NNPreload takes a host path
- *(uncategorized)* Say that modules compiled before 0.19.0 now run interpreted
- *(uncategorized)* Say that compile_from_bytes fails with annotations on since 0.19.0
- *(uncategorized)* Say that calls into a missing official plug-in trap since 0.19.0

### 🧪 Testing

- *(uncategorized)* Port the compiler test of the SDK to the current API

## [0.18.2] - 2026-12-16

### ⛰️  Features

- *(async-wasi)* [**breaking**] Take only plain-old-data types in the Memory views
- *(examples)* Bring Rust SDK examples into the repository ([#170](https://github.com/WasmEdge/wasmedge-rust-sdk/pull/170))
- *(sys)* [**breaking**] Take only plain-old-data types in the typed memory views
- *(sys)* [**breaking**] Take u64 table indices and sizes
- *(sys)* [**breaking**] Take u64 memory offsets, lengths and page counts
- *(sys)* [**breaking**] Return the result of ImportModule::add_*
- *(sys)* Upgrade to WasmEdge 0.18.2
- *(sys)* Build on docs.rs from pregenerated bindings ([#167](https://github.com/WasmEdge/wasmedge-rust-sdk/pull/167))
- *(types)* Deprecate HostRegistration
- *(types)* [**breaking**] Give memory and table types u64 limits and a 64-bit flag
- *(types)* Deprecate RunMode::Jit
- *(types)* [**breaking**] Map the error codes added up to WasmEdge 0.18.2
- *(wasi)* Let Rust guests use separate standard streams ([#161](https://github.com/WasmEdge/wasmedge-rust-sdk/pull/161))
- *(uncategorized)* Re-export Global, Memory and Table
- *(uncategorized)* [**breaking**] Take the maximum memory pages as u64
- *(uncategorized)* Deprecate the wasmedge_process API
- *(uncategorized)* Limit the stack size of an execution

### 🐛 Bug Fixes

- *(async-wasi)* [**breaking**] Tie the get_iovec slices to the borrow of the memory
- *(examples)* Port the wasmedge-sys examples to the current API
- *(sys)* Take at most 1024 iovecs in the async WASI calls
- *(sys)* Hand out disjoint buffers from the async WASI mut_iovec
- *(sys)* [**breaking**] Borrow the memory mutably in Memory::mut_slice
- *(sys)* Reject memory views that are not aligned for their type
- *(sys)* Keep only the list items the C API wrote
- *(sys)* Check the lengths passed to the C API
- *(sys)* Check the full length of a memory view
- *(types)* Word changed validation errors as the runtime does

### 📚 Documentation

- *(examples)* Run the WASI-NN guides on WasmEdge 0.18.2
- *(uncategorized)* Name the items in CLAUDE.md instead of their lines
- *(uncategorized)* Fix the rustdoc warnings
- *(uncategorized)* Say that macOS links WasmEdge statically too
- *(uncategorized)* Say the executor interprets WASM in the JIT run mode

### 🧪 Testing

- *(uncategorized)* Fix the clippy lints in the tests

### ⚙️ Miscellaneous Tasks

- *(sys)* Depend on libc and scoped-tls only on Linux
- *(uncategorized)* Delete the modules that are never compiled
- *(uncategorized)* Drop unused dependencies

### Ci

- *(uncategorized)* Fix the shellcheck findings in the workflows
- *(uncategorized)* Drop the Windows job's wasmedge_process plug-in path
- *(uncategorized)* Run the wasmedge-sys examples

## [0.17.1] - 2026-10-15

### ⛰️  Features

- *(sys)* Wrap the missing WasmEdge 0.17.1 configure C APIs
- *(sys)* Upgrade to WasmEdge 0.17.1 ([#142](https://github.com/WasmEdge/wasmedge-rust-sdk/pull/142))
- *(sys)* Upgrade to WasmEdge 0.17.0 and add macOS arm64 static support ([#141](https://github.com/WasmEdge/wasmedge-rust-sdk/pull/141))
- *(types)* Add the WasmStandard enum
- *(uncategorized)* Align the SDK config defaults and proposals with WasmEdge 0.17.1
- *(uncategorized)* Add run-mode support ([#148](https://github.com/WasmEdge/wasmedge-rust-sdk/pull/148))

### 🐛 Bug Fixes

- *(async-wasi)* Register sockets with AsyncFd::register ([#165](https://github.com/WasmEdge/wasmedge-rust-sdk/pull/165))
- *(sys)* Pass wasm bytes to the C API without a leaking heap copy ([#160](https://github.com/WasmEdge/wasmedge-rust-sdk/pull/160))
- *(sys)* Compile fiber-for-wasmedge only on Linux targets ([#158](https://github.com/WasmEdge/wasmedge-rust-sdk/pull/158))
- *(sys)* Point rerun-if-changed at build_standalone.rs ([#150](https://github.com/WasmEdge/wasmedge-rust-sdk/pull/150))
- *(uncategorized)* Disable config proposals in dependency order

### 📚 Documentation

- *(uncategorized)* Describe the new release flow in CLAUDE.md
- *(uncategorized)* Add CLAUDE.md with repository guidance

### ⚙️ Miscellaneous Tasks

- *(uncategorized)* Drop debug info for dependencies in dev builds
- *(uncategorized)* Prune .rustfmt.toml to options that differ from defaults ([#149](https://github.com/WasmEdge/wasmedge-rust-sdk/pull/149))

### Ci

- *(uncategorized)* Skip the macOS release verification while async-wasi is unpublished ([#164](https://github.com/WasmEdge/wasmedge-rust-sdk/pull/164))
- *(uncategorized)* Build the pinned WasmEdge release in the Windows job ([#163](https://github.com/WasmEdge/wasmedge-rust-sdk/pull/163))
- *(uncategorized)* Delete publish-async-api-docs.yml
- *(uncategorized)* Replace the release DAG with cargo publish workspace support
- *(uncategorized)* Check the public API against the published baseline on pull requests
- *(uncategorized)* Reject already-published versions before releasing
- *(uncategorized)* Fix upstream canary build of WasmEdge HEAD ([#154](https://github.com/WasmEdge/wasmedge-rust-sdk/pull/154))
- *(uncategorized)* Convert ci-build.yml into a scheduled upstream canary ([#151](https://github.com/WasmEdge/wasmedge-rust-sdk/pull/151))
- *(uncategorized)* Migrate crate releases to trusted publishing ([#146](https://github.com/WasmEdge/wasmedge-rust-sdk/pull/146))
- *(uncategorized)* Upgrade workflows and add release dry runs ([#144](https://github.com/WasmEdge/wasmedge-rust-sdk/pull/144))

## [0.13.5-newapi] - 2024-04-30

[The sdk has changed a lot, please read this document.](docs/Upgrade_to_0.14.0.md)
### 🚜 Refactor

- [BREAKING] Significant refactoring was done to fix memory leaks ([#98](https://github.com/WasmEdge/wasmedge-rust-sdk/pull/98))

## [0.13.2] - 2023-11-15

### 🐛 Bug Fixes

- Fix the static build to link against `zstd` ([#91](https://github.com/WasmEdge/wasmedge-rust-sdk/pull/91))

## [0.13.1] - 2023-11-14

- Update the `wat` dep. This update is to fix [#88](https://github.com/WasmEdge/wasmedge-rust-sdk/issues/88).

## [0.13.0] - 2023-11-07

### ⛰️  Features

- New API `PluginManager::nn_preload`. This API is used to initialize the `wasi_nn` plug-in with given preloads ([#74](https://github.com/WasmEdge/wasmedge-rust-sdk/pull/74))

- Implement `FromStr` trait for `NNPreload` struct ([#81](https://github.com/WasmEdge/wasmedge-rust-sdk/pull/81))

### 🚜 Refactor

- [BREAKING] Update the argument types ([#82](https://github.com/WasmEdge/wasmedge-rust-sdk/pull/82)):
  - `VmBuilder::with_plugin`
  - `VmBuilder::with_plugin_wasi_nn`
  - `VmBuilder::with_plugin_wasi_crypto`
  - `VmBuilder::with_plugin_wasmedge_process`

- [BREAKING] Update the argument types ([#76](https://github.com/WasmEdge/wasmedge-rust-sdk/pull/76)):
  - `Executor::run_func_with_timeout` and `Executor::run_func_async_with_timeout`
  - `Vm::run_func_with_timeout` and `Vm::run_func_async_with_timeout`
  - `Func::run_with_timeout` and `Func::run_async_with_timeout`

### 🐛 Bug Fixes

- Introduce new C-API `WasmEdge_FunctionInstanceGetData` to fix the memory leak issue caused by host data ([#84](https://github.com/WasmEdge/wasmedge-rust-sdk/pull/84))

### Ci

- Support `macos-13` and remove `macos-11` from the `ci-build` and `standalone` workflows ([#84](https://github.com/WasmEdge/wasmedge-rust-sdk/pull/84))

## [0.12.2] - 2023-09-22

### 🚜 Refactor

- Disable `timeout` related APIs for the `musl` environment ([#71](https://github.com/WasmEdge/wasmedge-rust-sdk/pull/71))

## [0.12.1] - 2023-09-14

### 🐛 Bug Fixes

- *(wasmedge-sys)* Update the `sha256sum` of WasmEdge 0.13.4 ([#66](https://github.com/WasmEdge/wasmedge-rust-sdk/pull/66))

## [0.12.0] - 2023-09-10

### ⛰️  Features

- New `timeout` APIs ([#61](https://github.com/WasmEdge/wasmedge-rust-sdk/pull/61))
  - Add `Vm::run_func_with_timeout` and `Vm::run_func_async_with_timeout`. These APIs are used to run a host function with a timeout
  - Add `Executor::run_func_with_timeout` and `Executor::run_func_async_with_timeout`. These APIs are used to run a host function with a timeout
  - Add `Func::run_with_timeout` and `Func::run_async_with_timeout`. These APIs are used to run a host function with a timeout
- New API `Store::register_plugin_module`. This API is used to register a `PluginInstance`` into a store instance ([#53](https://github.com/WasmEdge/wasmedge-rust-sdk/pull/53))
- New type alias `PluginInstance` ([#53](https://github.com/WasmEdge/wasmedge-rust-sdk/pull/53))

### 🚜 Refactor

- [BREAKING] Merge `async` mod into `wasi` mod ([#55](https://github.com/WasmEdge/wasmedge-rust-sdk/pull/55))
- [BREAKING] Update the return type of `PluginManager::find` from `Option<Plugin>` to `WasmEdgeResult<Plugin>` ([#53](https://github.com/WasmEdge/wasmedge-rust-sdk/pull/53))
- [BREAKING] Update the return type of `Plugin::mod_instance` from `Option<Instance>` to `WasmEdgeResult<PluginInstance>` ([#53](https://github.com/WasmEdge/wasmedge-rust-sdk/pull/53))

### 📚 Documentation

- Update WasmEdge RustSDK API Document ([#55](https://github.com/WasmEdge/wasmedge-rust-sdk/pull/55))

## [0.11.2] - 2023-08-07

### ⛰️  Features

- New API `WasiContext::generate`. This API provides more flexible argument types than the existed `WasiContext::new` ([#49](https://github.com/WasmEdge/wasmedge-rust-sdk/pull/49))

### 🚜 Refactor

- Improve `host_function` and `async_host_function` proc-macros ([#49](https://github.com/WasmEdge/wasmedge-rust-sdk/pull/49))
- Improve build script ([#48](https://github.com/WasmEdge/wasmedge-rust-sdk/pull/48))
  - Options to specify the type of linking required for the different dependencies using environment variables.
  - Adds an option to use an external `rust-bindgen` using environment variables.
  - Adds support for `musl libc`

### 📚 Documentation

- Update `README.md` ([#50](https://github.com/WasmEdge/wasmedge-rust-sdk/pull/50))
- Update Rust SDK API Document ([#50](https://github.com/WasmEdge/wasmedge-rust-sdk/pull/50))

### Ci

- Disable the publish of the async API document ([#50](https://github.com/WasmEdge/wasmedge-rust-sdk/pull/50))

## [0.11.0] - 2023-07-31

### ⛰️  Features

- Add `Func::wrap_async_func_with_type` ([#43](https://github.com/WasmEdge/wasmedge-rust-sdk/pull/43))
- Add `WasiInstance::exit_code` in `async` mod ([#43](https://github.com/WasmEdge/wasmedge-rust-sdk/pull/43))
- Add `WasiInstance::name` in `wasi` mod ([#42](https://github.com/WasmEdge/wasmedge-rust-sdk/pull/42))
- Add `WasiContext` ([#39](https://github.com/WasmEdge/wasmedge-rust-sdk/pull/39))
- Add `VmBuilder::with_wasi_context` ([#39](https://github.com/WasmEdge/wasmedge-rust-sdk/pull/39))

### 🚜 Refactor

- [BREAKING] Update `Func::new`
  - Rename `Func::new` to `Func::wrap_with_type` ([#43](https://github.com/WasmEdge/wasmedge-rust-sdk/pull/43))
  - Change the type of the `data` argument to `Option<Box<T>>` ([#39](https://github.com/WasmEdge/wasmedge-rust-sdk/pull/39))
- [BREAKING] Update `Func::wrap_func`
  - Rename `Func::wrap_func` to `Func::wrap` ([#43](https://github.com/WasmEdge/wasmedge-rust-sdk/pull/43))
  - The type of the `data` argument is changed to `Option<Box<T>>` ([#39](https://github.com/WasmEdge/wasmedge-rust-sdk/pull/39))
- [BREAKING] Update async `WasiInstance`
  - Move `WasiInstance` for `async` scenarios from `wasi` mod to `async` mod ([#39](https://github.com/WasmEdge/wasmedge-rust-sdk/pull/39))
  - Remove the implementation of `AsInstance` trait for `WasiInstance` defined in `async` mod ([#39](https://github.com/WasmEdge/wasmedge-rust-sdk/pull/39))
  - Remove `WasiInstance::initialize` defined in `async` mod ([#39](https://github.com/WasmEdge/wasmedge-rust-sdk/pull/39))
- [BREAKING] Update `WasiInstance`
  - Remove the implementation of `AsInstance` trait for `WasiInstance` defined in `wasi` mod ([#42](https://github.com/WasmEdge/wasmedge-rust-sdk/pull/42))
- [BREAKING] Move `AsyncState` into `async` mod ([#39](https://github.com/WasmEdge/wasmedge-rust-sdk/pull/39))
- [BREAKING] Remove `HostFn<T>` and `AsyncHostFn<T>` ([#39](https://github.com/WasmEdge/wasmedge-rust-sdk/pull/39))
- [BREAKING] Update `ImportObjectBuilder`
  - Add `?Size` and `Clone` trait bounds on generic type of `ImportObjectBuilder::build` ([#41](https://github.com/WasmEdge/wasmedge-rust-sdk/pull/41))
  - Change the type of the `data` argument of `ImportObjectBuilder::with_func` to `Option<Box<D>>` ([#39](https://github.com/WasmEdge/wasmedge-rust-sdk/pull/39))
  - Change the type of the `data` argument of `ImportObjectBuilder::with_func_by_type` to `Option<Box<D>>` ([#39](https://github.com/WasmEdge/wasmedge-rust-sdk/pull/39))
- [BREAKING] Update `ImportObject`
  - Add generic type to `ImportObject` ([#41](https://github.com/WasmEdge/wasmedge-rust-sdk/pull/41))
  - Rename `as_raw_ptr` to `as_ptr` ([#41](https://github.com/WasmEdge/wasmedge-rust-sdk/pull/41))
- [BREAKING] Update `PluginModuleBuilder`
  - Change the type of the `data` argument of `PluginModuleBuilder::with_func` to `Option<Box<D>>` ([#39](https://github.com/WasmEdge/wasmedge-rust-sdk/pull/39))
  - Add `?Sized` trait bound on the generic type of `PluginModuleBuilder<T>` ([#42](https://github.com/WasmEdge/wasmedge-rust-sdk/pull/42))
  - Update `PluginModuleBuilder::build` ([#42](https://github.com/WasmEdge/wasmedge-rust-sdk/pull/42))
- [BREAKING] Update `PluginModule` ([#42](https://github.com/WasmEdge/wasmedge-rust-sdk/pull/42))
- [BREAKING] Add generic type to `Store::register_import_module` ([#41](https://github.com/WasmEdge/wasmedge-rust-sdk/pull/41))
- [BREAKING] Update `async_host_function` proc-macro ([#43](https://github.com/WasmEdge/wasmedge-rust-sdk/pull/43))
- Update `Vm`
  - Remove `imports` field from `Vm` ([#41](https://github.com/WasmEdge/wasmedge-rust-sdk/pull/41))
  - [BREAKING] Update the signature of `Vm::register_import_module` ([#41](https://github.com/WasmEdge/wasmedge-rust-sdk/pull/41))
  - Update `Vm::build` for async scenarios ([#42](https://github.com/WasmEdge/wasmedge-rust-sdk/pull/42))
  - Enable `Vm::wasi_module` and `Vm::wasi_module_mut` for async scenarios ([#43](https://github.com/WasmEdge/wasmedge-rust-sdk/pull/43))
- Update `VmBuilder::build` ([#39](https://github.com/WasmEdge/wasmedge-rust-sdk/pull/39))
- Improve the `standalone` deployment mode ([#40](https://github.com/WasmEdge/wasmedge-rust-sdk/pull/40))

### 📚 Documentation

- Update `README.md` ([#43](https://github.com/WasmEdge/wasmedge-rust-sdk/pull/43))
- Update Rust SDK API Document ([#44](https://github.com/WasmEdge/wasmedge-rust-sdk/pull/44))

### Ci

- Add steps for publishing async API document in `release-wasmedge-sdk` workflow ([#44](https://github.com/WasmEdge/wasmedge-rust-sdk/pull/44))

## [0.10.0] - 2023-07-21

### ⛰️  Features

- Support closures in `Func` and `ImportObjectBuilder` ([#20](https://github.com/WasmEdge/wasmedge-rust-sdk/pull/20))
  - [BREAKING] Update `Func::new` method
  - [BREAKING] Update `Func::wrap_func` method
  - [BREAKING] Update `Func::wrap_async_func` method
  - [BREAKING] Update `ImportObjectBuilder::with_func` method
  - [BREAKING] Update `ImportObjectBuilder::with_func_by_type` method
  - [BREAKING] Update `ImportObjectBuilder::with_async_func` method

- Support `host_data` in `ImportObjectBuilder::with_async_func` and `ImportObjectBuilder::build` methods ([#21](https://github.com/WasmEdge/wasmedge-rust-sdk/pull/21))

- Support standalone static libraries ([#22](https://github.com/WasmEdge/wasmedge-rust-sdk/pull/22) [#24](https://github.com/WasmEdge/wasmedge-rust-sdk/pull/24))

### 🚜 Refactor

- [BREAKING] Rename `Func::wrap` to `Func::wrap_func` ([#20](https://github.com/WasmEdge/wasmedge-rust-sdk/pull/20))
- [BREAKING] Rename `Func::wrap_async` to `Func::wrap_async_func` ([#20](https://github.com/WasmEdge/wasmedge-rust-sdk/pull/20))
- [BREAKING] Rename `ImportObjectBuilder::with_func_async` to `ImportObjectBuilder::with_async_func` ([#20](https://github.com/WasmEdge/wasmedge-rust-sdk/pull/20))
- Remove the `host_data` field in `ImportObjectBuilder` ([#21](https://github.com/WasmEdge/wasmedge-rust-sdk/pull/21))
  - [BREAKING] Update `ImportObjectBuilder::with_async_func` method
- Remove the generic type in `ImportObject` ([#21](https://github.com/WasmEdge/wasmedge-rust-sdk/pull/21))
  - [BREAKING] Update `VmBuilder::build` method
  - [BREAKING] Remove the generic type in `Vm`

### 📚 Documentation

- Update README and rustdoc ([#28](https://github.com/WasmEdge/wasmedge-rust-sdk/pull/28))

## [0.9.0] - 2023-06-30

### ⛰️  Features

- Introduce `NeverType` type ([WasmEdge #2497](https://github.com/WasmEdge/WasmEdge/pull/2497))
  - [BREAKING] Update `Func::new` method
  - [BREAKING] Update `Func::wrap` method
  - [BREAKING] Update `ImportObjectBuilder::with_func` method
  - [BREAKING] Update `ImportObjectBuilder::with_func_by_type` method
- Support async wasi ([WasmEdge #2528](https://github.com/WasmEdge/WasmEdge/pull/2528))
  - [BREAKING] Update `Executor::run_func_async` method
  - [BREAKING] Update `Executor::run_func_ref_async` method
  - [BREAKING] Update `Func::run_async` method
  - [BREAKING] Update `FuncRef::run_async` method
  - [BREAKING] Update `ImportObjectBuilder::with_func_async` method
  - [BREAKING] Update `Vm::run_func_async` method
  - [BREAKING] Update `Vm::run_func_from_module_async` method
  - [BREAKING] Update `Vm::run_func_from_file_async` method
  - [BREAKING] Update `Vm::run_func_from_bytes_async` method
- Migrate WasmEdge Rust SDK into [WasmEdge/wasmedge-rust-sdk](https://github.com/WasmEdge/wasmedge-rust-sdk) ([#1](https://github.com/WasmEdge/wasmedge-rust-sdk/pull/1))
- Migrate async-wasi into Rust SDK ([#2](https://github.com/WasmEdge/wasmedge-rust-sdk/pull/2))
- Implement a separate VmBuilder::build method for `async` cases ([#3](https://github.com/WasmEdge/wasmedge-rust-sdk/pull/3))
- Support new WasmEdge C-API: `WasmEdge_Driver_UniTool` ([#6](https://github.com/WasmEdge/wasmedge-rust-sdk/pull/6))
- Support new C-APIs: `WasmEdge_ModuleInstanceCreateWithData` and `WasmEdge_ModuleInstanceGetHostData` ([#13](https://github.com/WasmEdge/wasmedge-rust-sdk/pull/13))
  - [BREAKING] Update `VmDock` type
  - [BREAKING] Update `Param::settle` method
  - [BREAKING] Update `Param::allocate` method
  - [BREAKING] Update `ImportObjectBuilder` type
  - [BREAKING] Update `ImportObjectBuilder::with_func` method
  - [BREAKING] Update `ImportObjectBuilder::with_func_by_type` method
  - [BREAKING] Update `ImportObjectBuilder::with_global` method
  - [BREAKING] Update `ImportObjectBuilder::with_memory` method
  - [BREAKING] Update `ImportObjectBuilder::with_table` method
  - [BREAKING] Update `ImportObjectBuilder::build` method
  - [BREAKING] Update `ImportObject` type
  - [BREAKING] Update `Store::register_import_module` method
  - [BREAKING] Update `VmBuilder::build` method
  - [BREAKING] Update `Vm` type
  - [BREAKING] Update `Vm::register_import_module` method
- Implement `PluginModule` and `PluginModuleBuilder` ([#14](https://github.com/WasmEdge/wasmedge-rust-sdk/pull/14))
  - [BREAKING] Update `ImportObjectBuilder::with_func` method
  - [BREAKING] Update `ImportObjectBuilder::with_func_by_type` method
  - [BREAKING] Update `ImportObjectBuilder::with_func_async` method
  - [BREAKING] Update `ImportObjectBuilder::with_host_data` method

### 📚 Documentation

- Update README ([#7](https://github.com/WasmEdge/wasmedge-rust-sdk/pull/7))

### ⚙️ Miscellaneous Tasks

- Remove the deprecated examples ([#4](https://github.com/WasmEdge/wasmedge-rust-sdk/pull/4))
- Remove the deprecated examples ([#8](https://github.com/WasmEdge/wasmedge-rust-sdk/pull/8))
- Release preparation: bump versions and update docs ([#15](https://github.com/WasmEdge/wasmedge-rust-sdk/pull/15))
- Update documentation url ([#17](https://github.com/WasmEdge/wasmedge-rust-sdk/pull/17))

### Ci

- Update the release workflows ([#5](https://github.com/WasmEdge/wasmedge-rust-sdk/pull/5))
- Add `standlone` workflow ([#9](https://github.com/WasmEdge/wasmedge-rust-sdk/pull/9))
- Support `macOS` and `Fedora` in the `standalone` workflow ([#11](https://github.com/WasmEdge/wasmedge-rust-sdk/pull/11))
- Update the `release-async-wasi` workflow ([#16](https://github.com/WasmEdge/wasmedge-rust-sdk/pull/16))
