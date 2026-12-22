//! Defines WasmEdge Vm struct.
use crate::{
    error::{VmError, WasmEdgeError},
    ImportObject, Instance, Module, Store, WasmEdgeResult, WasmValue,
};
use sys::AsInstance;
use wasmedge_sys as sys;

pub trait SyncInst: AsInstance {}
impl<T> SyncInst for ImportObject<T> {}
impl SyncInst for Instance {}

/// A [Vm] defines a virtual environment for managing WebAssembly programs.
///
/// # Example
///
/// The example below presents how to register a module as named module in a Vm instance and run a target wasm function.
///
/// ```rust
/// use std::collections::HashMap;
/// use wasmedge_sdk::{params, Store, Module, WasmVal, wat2wasm, ValType, NeverType, Vm, vm::SyncInst};
///
/// // create a Vm context
/// let mut vm =
///     Vm::new(Store::new(None, HashMap::<String, &mut dyn SyncInst>::new()).unwrap());
/// // register a wasm module from the given in-memory wasm bytes
/// // load wasm module
/// let result = wat2wasm(
///     br#"(module
///     (export "fib" (func $fib))
///     (func $fib (param $n i32) (result i32)
///      (if
///       (i32.lt_s
///        (local.get $n)
///        (i32.const 2)
///       )
///       (then
///         (return i32.const 1)
///       )
///      )
///      (return
///       (i32.add
///        (call $fib
///         (i32.sub
///          (local.get $n)
///          (i32.const 2)
///         )
///        )
///        (call $fib
///         (i32.sub
///          (local.get $n)
///          (i32.const 1)
///         )
///        )
///       )
///      )
///     )
///    )
/// "#,
/// );
/// assert!(result.is_ok());
/// let wasm_bytes = result.unwrap();
/// // run `fib` function from the wasm bytes
/// let fib_module = Module::from_bytes(None, wasm_bytes).unwrap();
/// vm.register_module(None, fib_module).unwrap();
/// let result = vm.run_func(None, "fib", params!(10i32));
/// assert!(result.is_ok());
/// let returns = result.unwrap();
/// assert_eq!(returns.len(), 1);
/// assert_eq!(returns[0].to_i32(), 89);
/// ```
#[derive(Debug)]
pub struct Vm<'inst, T: ?Sized + SyncInst> {
    store: Store<'inst, T>,
    active_instance: Option<sys::Instance>,
}
impl<'inst, T: ?Sized + SyncInst> Vm<'inst, T> {
    pub fn new(store: Store<'inst, T>) -> Self {
        // create a Vm instance
        Vm {
            store,
            active_instance: None,
        }
    }

    /// Registers a [wasm module](crate::Module) into this vm as a named or active module [instance](crate::Instance).
    ///
    /// # Arguments
    ///
    /// * `mod_name` - The exported name for the registered module. If `None`, then the module is registered as an active instance.
    ///
    /// * `module` - The module to be registered.
    ///
    /// # Error
    ///
    /// If fail to register the given [module](crate::Module), then an error is returned.
    ///
    /// Since WasmEdge 0.19.0, it is not an error here if the module imports a function of an official plug-in, such as `wasi_ephemeral_nn`, that the [store](crate::Store) does not hold. Calling the function fails instead, with [HostFuncFailed](wasmedge_types::error::CoreExecutionError::HostFuncFailed).
    ///
    pub fn register_module(
        &mut self,
        mod_name: Option<&str>,
        module: Module,
    ) -> WasmEdgeResult<&mut Self> {
        match mod_name {
            Some(name) => {
                self.store.register_named_module(name, &module)?;
            }
            None => {
                self.active_instance = Some(self.store.register_active_module(&module)?);
            }
        };

        Ok(self)
    }

    /// Runs an exported wasm function in a (named or active) [module instance](crate::Instance).
    ///
    /// The result is empty if `proc_exit` of WASI ends the call.
    ///
    /// # Arguments
    ///
    /// * `mod_name` - The exported name of the module instance, which holds the target function. If `None`, then the active module is used.
    ///
    /// * `func_name` - The exported name of the target wasm function.
    ///
    /// * `args` - The arguments to be passed to the target wasm function. A function reference among them must not outlive the [module instance](crate::Instance) that it comes from.
    ///
    /// # Error
    ///
    /// If fail to run the wasm function, then an error is returned.
    pub fn run_func(
        &mut self,
        mod_name: Option<&str>,
        func_name: impl AsRef<str>,
        args: impl IntoIterator<Item = WasmValue>,
    ) -> WasmEdgeResult<Vec<WasmValue>> {
        let (mut func, executor) = match mod_name {
            Some(mod_name) => {
                if let Some((inst, executor)) = self.store.get_instance_and_executor(mod_name) {
                    (inst.get_func_mut(func_name.as_ref())?, executor)
                } else if let Some((wasm_mod, executor)) =
                    self.store.get_named_wasm_and_executor(mod_name)
                {
                    (wasm_mod.get_func_mut(func_name.as_ref())?, executor)
                } else {
                    return Err(Box::new(WasmEdgeError::Vm(VmError::NotFoundModule(
                        mod_name.into(),
                    ))));
                }
            }
            None => {
                let active_inst = self
                    .active_instance
                    .as_mut()
                    .ok_or(Box::new(WasmEdgeError::Vm(VmError::NotFoundActiveModule)))?;

                (
                    active_inst.get_func_mut(func_name.as_ref())?,
                    self.store.executor(),
                )
            }
        };
        executor.call_func(&mut func, args)
    }

    /// Runs an exported wasm function in a (named or active) [module instance](crate::Instance) with a timeout setting
    ///
    /// The result is empty if `proc_exit` of WASI ends the call.
    ///
    /// # Arguments
    ///
    /// * `mod_name` - The exported name of the module instance, which holds the target function. If `None`, then the active module is used.
    ///
    /// * `func_name` - The exported name of the target wasm function.
    ///
    /// * `args` - The arguments to be passed to the target wasm function. A function reference among them must not outlive the [module instance](crate::Instance) that it comes from.
    ///
    /// * `timeout` - The maximum execution time of the function to be run.
    ///
    /// # Error
    ///
    /// If fail to run the wasm function, then an error is returned.
    #[cfg(all(target_os = "linux", not(target_env = "musl")))]
    pub fn run_func_with_timeout(
        &mut self,
        mod_name: Option<&str>,
        func_name: impl AsRef<str>,
        args: impl IntoIterator<Item = WasmValue>,
        timeout: std::time::Duration,
    ) -> WasmEdgeResult<Vec<WasmValue>> {
        let (mut func, executor) = match mod_name {
            Some(mod_name) => {
                if let Some((inst, executor)) = self.store.get_instance_and_executor(mod_name) {
                    (inst.get_func_mut(func_name.as_ref())?, executor)
                } else if let Some((wasm_mod, executor)) =
                    self.store.get_named_wasm_and_executor(mod_name)
                {
                    (wasm_mod.get_func_mut(func_name.as_ref())?, executor)
                } else {
                    return Err(Box::new(WasmEdgeError::Vm(VmError::NotFoundModule(
                        mod_name.into(),
                    ))));
                }
            }
            None => {
                let active_inst = self
                    .active_instance
                    .as_mut()
                    .ok_or(Box::new(WasmEdgeError::Vm(VmError::NotFoundActiveModule)))?;

                (
                    active_inst.get_func_mut(func_name.as_ref())?,
                    self.store.executor(),
                )
            }
        };
        executor.call_func_with_timeout(&mut func, args, timeout)
    }

    /// Returns a reference to the internal [store](crate::Store) from this vm.
    pub fn store(&self) -> &Store<'inst, T> {
        &self.store
    }

    /// Returns a mutable reference to the internal [store](crate::Store) from this vm.
    pub fn store_mut(&mut self) -> &mut Store<'inst, T> {
        &mut self.store
    }

    /// Returns a reference to the active [module instance](crate::Instance) from this vm.
    ///
    /// # Error
    ///
    /// If fail to get the reference to the active module instance, then an error is returned.
    pub fn active_module(&self) -> Option<&Instance> {
        self.active_instance.as_ref()
    }

    /// Returns a mutable reference to the active [module instance](crate::Instance) from this vm.
    ///
    /// # Error
    ///
    /// If fail to get the mutable reference to the active module instance, then an error is returned.
    pub fn active_module_mut(&mut self) -> Option<&mut Instance> {
        self.active_instance.as_mut()
    }

    /// Checks if the vm contains a named module instance.
    ///
    /// # Argument
    ///
    /// * `mod_name` - The exported name of the target module instance.
    ///
    pub fn contains_module(&self, mod_name: impl AsRef<str>) -> bool {
        self.store.contains(mod_name)
    }

    /// Returns the count of the named [module instances](crate::Instance) this vm holds.
    pub fn named_instance_count(&self) -> usize {
        self.store.named_instance_count()
    }

    /// Returns the names of all named [module instances](crate::Instance) this vm holds.
    pub fn instance_names(&self) -> Vec<String> {
        self.store.instance_names()
    }
}

#[cfg(test)]
mod tests {
    use std::collections::HashMap;

    use wasmedge_types::wat2wasm;

    use super::*;
    use crate::{params, WasmVal};

    #[test]
    #[cfg(target_os = "linux")]
    // To enable this test function, please install `wasi_crypto` plugin first.
    fn test_vmbuilder() -> Result<(), Box<dyn std::error::Error>> {
        use crate::{params, plugin::PluginManager};

        // load plugins from the default plugin path
        PluginManager::load(None)?;

        PluginManager::names().iter().for_each(|name| {
            println!("plugin name: {}", name);
        });

        let wasm_app_file = "examples/wasmedge-sys/data/test_crypto.wasm";

        let mut wasi = crate::wasi::WasiModule::create(None, None, None).unwrap();
        let mut wasi_crypto_asymmetric_common =
            PluginManager::load_wasi_crypto_asymmetric_common().unwrap();
        let mut wasi_crypto_signatures = PluginManager::load_wasi_crypto_signatures().unwrap();
        let mut wasi_crypto_symmetric = PluginManager::load_wasi_crypto_symmetric().unwrap();

        let mut instances = HashMap::new();
        instances.insert(wasi.name().to_string(), wasi.as_mut());
        instances.insert(
            wasi_crypto_asymmetric_common.name().unwrap(),
            &mut wasi_crypto_asymmetric_common,
        );
        instances.insert(
            wasi_crypto_signatures.name().unwrap(),
            &mut wasi_crypto_signatures,
        );
        instances.insert(
            wasi_crypto_symmetric.name().unwrap(),
            &mut wasi_crypto_symmetric,
        );

        let mut vm = Vm::new(Store::new(None, instances).unwrap());

        let module = Module::from_file(None, wasm_app_file).unwrap();

        vm.register_module(Some("wasm-app"), module).unwrap();
        vm.run_func(Some("wasm-app"), "_start", params!())?;

        Ok(())
    }

    #[test]
    fn test_vm_run_func_from_file() {
        // create a Vm context
        let mut vm =
            Vm::new(Store::new(None, HashMap::<String, &mut dyn SyncInst>::new()).unwrap());

        // register a wasm module from a specified wasm file
        let file = std::env::current_dir()
            .unwrap()
            .join("examples/wasmedge-sys/data/fibonacci.wat");

        // run `fib` function from the wasm file
        let fib_module = Module::from_file(None, file).unwrap();
        vm.register_module(None, fib_module).unwrap();
        let result = vm.run_func(None, "fib", params!(10i32));
        assert!(result.is_ok());
        let returns = result.unwrap();
        assert_eq!(returns.len(), 1);
        assert_eq!(returns[0].to_i32(), 89);
    }

    #[test]
    fn test_vm_run_func_from_bytes() {
        // create a Vm context
        let mut vm =
            Vm::new(Store::new(None, HashMap::<String, &mut dyn SyncInst>::new()).unwrap());

        // register a wasm module from the given in-memory wasm bytes
        // load wasm module
        let result = wat2wasm(
            br#"(module
            (export "fib" (func $fib))
            (func $fib (param $n i32) (result i32)
             (if
              (i32.lt_s
               (local.get $n)
               (i32.const 2)
              )
              (then
                (return (i32.const 1))
              )
             )
             (return
              (i32.add
               (call $fib
                (i32.sub
                 (local.get $n)
                 (i32.const 2)
                )
               )
               (call $fib
                (i32.sub
                 (local.get $n)
                 (i32.const 1)
                )
               )
              )
             )
            )
           )
        "#,
        );
        assert!(result.is_ok());
        let wasm_bytes = result.unwrap();

        // run `fib` function from the wasm bytes
        let fib_module = Module::from_bytes(None, wasm_bytes).unwrap();
        vm.register_module(None, fib_module).unwrap();
        let result = vm.run_func(None, "fib", params!(10i32));
        assert!(result.is_ok());
        let returns = result.unwrap();
        assert_eq!(returns.len(), 1);
        assert_eq!(returns[0].to_i32(), 89);
    }

    #[test]
    fn test_vm_max_stack_size_limits_recursion() {
        use crate::config::{CommonConfigOptions, ConfigBuilder, RuntimeConfigOptions};
        use wasmedge_types::error::{CoreError, CoreExecutionError, WasmEdgeError};

        // `depth(n)` recurses n calls deep and returns n
        let wasm_bytes = wat2wasm(
            br#"(module
            (func $depth (export "depth") (param $n i32) (result i32)
             (if (result i32) (local.get $n)
              (then
               (i32.add (call $depth (i32.sub (local.get $n) (i32.const 1))) (i32.const 1)))
              (else (i32.const 0)))))
        "#,
        )
        .unwrap();
        let run = |max_stack_size: u64| {
            let config = ConfigBuilder::new(CommonConfigOptions::default())
                .with_runtime_config(RuntimeConfigOptions::default().max_stack_size(max_stack_size))
                .build()
                .unwrap();
            let mut vm = Vm::new(
                Store::new(Some(&config), HashMap::<String, &mut dyn SyncInst>::new()).unwrap(),
            );
            let module = Module::from_bytes(Some(&config), &wasm_bytes).unwrap();
            vm.register_module(None, module).unwrap();
            vm.run_func(None, "depth", params!(10_000))
        };

        // 0 selects the engine default, 8 MiB in the interpreter
        assert_eq!(run(0).unwrap()[0].to_i32(), 10_000);
        assert_eq!(
            run(64 << 10).unwrap_err(),
            Box::new(WasmEdgeError::Core(CoreError::Execution(
                CoreExecutionError::CallStackExhausted
            )))
        );
    }

    #[test]
    fn test_vm_missing_plugin_traps_at_the_call() {
        use wasmedge_types::error::{
            CoreError, CoreExecutionError, CoreInstantiationError, WasmEdgeError,
        };

        // the error, with the step that it comes from
        let run = |import: &str| {
            let wat = format!(
                r#"(module (import "{import}" "f" (func $f (result i32)))
                (func (export "run") (result i32) (call $f)))"#
            );
            let module = Module::from_bytes(None, wat2wasm(wat.as_bytes()).unwrap()).unwrap();
            let mut vm =
                Vm::new(Store::new(None, HashMap::<String, &mut dyn SyncInst>::new()).unwrap());
            vm.register_module(None, module)
                .map_err(|e| ("register", *e))?;
            vm.run_func(None, "run", []).map_err(|e| ("run", *e))
        };

        // a module name of the official WASI-NN plug-in
        assert_eq!(
            run("wasi_ephemeral_nn").unwrap_err(),
            (
                "run",
                WasmEdgeError::Core(CoreError::Execution(CoreExecutionError::HostFuncFailed))
            )
        );
        assert_eq!(
            run("env").unwrap_err(),
            (
                "register",
                WasmEdgeError::Core(CoreError::Instantiation(
                    CoreInstantiationError::UnknownImport
                ))
            )
        );
    }

    #[test]
    fn test_vm_max_table_size() {
        use crate::config::{CommonConfigOptions, ConfigBuilder, RuntimeConfigOptions};

        let run = |wat: &str, max_table_size: u64| {
            let config = ConfigBuilder::new(CommonConfigOptions::default())
                .with_runtime_config(RuntimeConfigOptions::default().max_table_size(max_table_size))
                .build()
                .unwrap();
            let mut vm = Vm::new(
                Store::new(Some(&config), HashMap::<String, &mut dyn SyncInst>::new()).unwrap(),
            );
            let wasm_bytes = wat2wasm(wat.as_bytes()).unwrap();
            let module = Module::from_bytes(Some(&config), wasm_bytes).unwrap();
            vm.register_module(None, module).unwrap();
            vm.run_func(None, "run", []).unwrap()[0].to_i32()
        };

        // `table.grow` returns the old size, or -1 when the table would pass the limit
        let grow = r#"(module (table 10 funcref) (func (export "run") (result i32)
            (table.grow 0 (ref.null func) (i32.const 1))))"#;
        assert_eq!(run(grow, 11), 10);
        assert_eq!(run(grow, 10), -1);
        // a table declared larger than the limit is cut to the limit
        let size =
            r#"(module (table 11 funcref) (func (export "run") (result i32) (table.size 0)))"#;
        assert_eq!(run(size, 10), 10);
    }

    #[test]
    fn test_vm_wide_arithmetic() {
        use crate::config::{CommonConfigOptions, ConfigBuilder};
        use wasmedge_types::error::{CoreError, CoreLoadError, WasmEdgeError};

        // the 128-bit sum of 0xffff_ffff_ffff_ffff and 1, as its low and high halves
        let wasm_bytes = wat2wasm(
            br#"(module (func (export "run") (result i64 i64)
            (i64.add128 (i64.const -1) (i64.const 0) (i64.const 1) (i64.const 0))))"#,
        )
        .unwrap();

        // the proposal is off by default
        assert_eq!(
            Module::from_bytes(None, &wasm_bytes).unwrap_err(),
            Box::new(WasmEdgeError::Core(CoreError::Load(
                CoreLoadError::IllegalOpCode
            )))
        );

        let config = ConfigBuilder::new(CommonConfigOptions::default().wide_arithmetic(true))
            .build()
            .unwrap();
        let mut vm = Vm::new(
            Store::new(Some(&config), HashMap::<String, &mut dyn SyncInst>::new()).unwrap(),
        );
        let module = Module::from_bytes(Some(&config), &wasm_bytes).unwrap();
        vm.register_module(None, module).unwrap();
        let returns = vm.run_func(None, "run", []).unwrap();
        assert_eq!((returns[0].to_i64(), returns[1].to_i64()), (0, 1));
    }

    #[test]
    fn test_vm_v128_lanes() {
        // the lanes tell the halves apart, which a round trip through the host cannot
        let wasm_bytes = wat2wasm(
            br#"(module
            (func (export "low") (param v128) (result i64) (i64x2.extract_lane 0 (local.get 0)))
            (func (export "high") (param v128) (result i64) (i64x2.extract_lane 1 (local.get 0)))
            (func (export "same") (param v128) (result v128) (local.get 0)))"#,
        )
        .unwrap();
        let mut vm =
            Vm::new(Store::new(None, HashMap::<String, &mut dyn SyncInst>::new()).unwrap());
        vm.register_module(None, Module::from_bytes(None, wasm_bytes).unwrap())
            .unwrap();
        for val in [
            0x0011_2233_4455_6677_8899_aabb_ccdd_eeff_i128,
            -2,
            i128::MIN,
        ] {
            assert_eq!(
                vm.run_func(None, "low", params!(val)).unwrap()[0].to_i64(),
                val as i64
            );
            assert_eq!(
                vm.run_func(None, "high", params!(val)).unwrap()[0].to_i64(),
                (val >> 64) as i64
            );
            assert_eq!(
                vm.run_func(None, "same", params!(val)).unwrap()[0].to_v128(),
                val
            );
        }
    }

    #[test]
    fn test_vm_run_func_in_named_module_instance() {
        // create a Vm context
        let mut vm =
            Vm::new(Store::new(None, HashMap::<String, &mut dyn SyncInst>::new()).unwrap());

        // register a wasm module from the given in-memory wasm bytes
        // load wasm module
        let result = wat2wasm(
            br#"(module
            (export "fib" (func $fib))
            (func $fib (param $n i32) (result i32)
             (if
              (i32.lt_s
               (local.get $n)
               (i32.const 2)
              )
              (then
                (return (i32.const 1))
              )
             )
             (return
              (i32.add
               (call $fib
                (i32.sub
                 (local.get $n)
                 (i32.const 2)
                )
               )
               (call $fib
                (i32.sub
                 (local.get $n)
                 (i32.const 1)
                )
               )
              )
             )
            )
           )
        "#,
        );
        assert!(result.is_ok());
        let wasm_bytes = result.unwrap();
        let fib_module = Module::from_bytes(None, wasm_bytes).unwrap();
        vm.register_module(Some("extern"), fib_module).unwrap();
        // run `fib` function in the named module instance
        let result = vm.run_func(Some("extern"), "fib", params!(10));
        assert!(result.is_ok());
        let returns = result.unwrap();
        assert_eq!(returns.len(), 1);
        assert_eq!(returns[0].to_i32(), 89);
    }
}
