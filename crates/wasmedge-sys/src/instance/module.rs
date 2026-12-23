//! Defines WasmEdge Instance and other relevant types.
use crate::{
    ffi::{self},
    instance::{global::InnerGlobal, memory::InnerMemory, table::InnerTable},
    types::WasmEdgeString,
    utils::{check, list},
    FuncRef, Function, Global, Memory, Table, WasmEdgeResult,
};

use wasmedge_types::error::{InstanceError, WasmEdgeError};

use super::{function::AsFunc, InnerRef};

/// An [Instance] represents an instantiated module. In the instantiation process, An [Instance] is created from al[Module](crate::Module). From an [Instance] the exported [functions](crate::Function), [tables](crate::Table), [memories](crate::Memory), and [globals](crate::Global) can be fetched.
#[derive(Debug)]
pub struct Instance {
    pub(crate) inner: InnerInstance,
}
impl Drop for Instance {
    fn drop(&mut self) {
        unsafe {
            ffi::WasmEdge_ModuleInstanceDelete(self.inner.0);
        }
    }
}
impl AsInstance for Instance {
    unsafe fn as_ptr(&self) -> *const ffi::WasmEdge_ModuleInstanceContext {
        self.inner.0
    }
}

impl<Inst: Sized> AsInstance for Inst
where
    Inst: AsMut<Instance> + AsRef<Instance>,
{
    unsafe fn as_ptr(&self) -> *const ffi::WasmEdge_ModuleInstanceContext {
        self.as_ref().as_ptr()
    }
}

#[derive(Debug, Clone)]
pub(crate) struct InnerInstance(pub(crate) *mut ffi::WasmEdge_ModuleInstanceContext);
unsafe impl Send for InnerInstance {}
unsafe impl Sync for InnerInstance {}

/// The object as an module instance is required to implement this trait.
pub trait AsInstance {
    /// Returns the name of this exported [module instance](crate::Instance).
    ///
    /// If this module instance is an active module instance, then None is returned.
    fn name(&self) -> Option<String> {
        let name = unsafe { ffi::WasmEdge_ModuleInstanceGetModuleName(self.as_ptr()) };

        let name: String = (&name).into();
        if name.is_empty() {
            return None;
        }

        Some(name)
    }

    /// Returns the exported [table instance](crate::Table) by name.
    ///
    /// # Argument
    ///
    /// * `name` - The name of the target exported [table instance](crate::Table).
    ///
    /// # Error
    ///
    /// If fail to find the target [table instance](crate::Table), then an error is returned.
    fn get_table(&self, name: impl AsRef<str>) -> WasmEdgeResult<InnerRef<Table, &Self>>
    where
        Self: Sized,
    {
        let table_name: WasmEdgeString = name.as_ref().into();
        let ctx =
            unsafe { ffi::WasmEdge_ModuleInstanceFindTable(self.as_ptr(), table_name.as_raw()) };
        match ctx.is_null() {
            true => Err(Box::new(WasmEdgeError::Instance(
                InstanceError::NotFoundTable(name.as_ref().to_string()),
            ))),
            false => {
                let table = std::mem::ManuallyDrop::new(Table {
                    inner: InnerTable(ctx),
                });
                Ok(unsafe { InnerRef::create_from_ref(table, self) })
            }
        }
    }

    /// Returns the exported [table instance](crate::Table) by name, to change it.
    ///
    /// # Argument
    ///
    /// * `name` - The name of the target exported [table instance](crate::Table).
    ///
    /// # Error
    ///
    /// If fail to find the target [table instance](crate::Table), then an error is returned.
    fn get_table_mut(&mut self, name: impl AsRef<str>) -> WasmEdgeResult<InnerRef<Table, &mut Self>>
    where
        Self: Sized,
    {
        let table_name: WasmEdgeString = name.as_ref().into();
        let ctx =
            unsafe { ffi::WasmEdge_ModuleInstanceFindTable(self.as_ptr(), table_name.as_raw()) };
        match ctx.is_null() {
            true => Err(Box::new(WasmEdgeError::Instance(
                InstanceError::NotFoundTable(name.as_ref().to_string()),
            ))),
            false => {
                let table = std::mem::ManuallyDrop::new(Table {
                    inner: InnerTable(ctx),
                });
                Ok(unsafe { InnerRef::create_from_mut(table, self) })
            }
        }
    }

    /// Returns the exported [memory instance](crate::Memory) by name.
    ///
    /// # Argument
    ///
    /// * `name` - The name of the target exported [memory instance](crate::Memory).
    ///
    /// # Error
    ///
    /// If fail to find the target [memory instance](crate::Memory), then an error is returned.
    fn get_memory_ref(&self, name: impl AsRef<str>) -> WasmEdgeResult<InnerRef<Memory, &Self>>
    where
        Self: Sized,
    {
        unsafe {
            let mem_name: WasmEdgeString = name.as_ref().into();
            let ctx = ffi::WasmEdge_ModuleInstanceFindMemory(self.as_ptr(), mem_name.as_raw());

            if ctx.is_null() {
                Err(Box::new(WasmEdgeError::Instance(
                    InstanceError::NotFoundMem(name.as_ref().to_string()),
                )))
            } else {
                let mem = Memory {
                    inner: InnerMemory(ctx),
                };

                Ok(InnerRef::create_from_ref(
                    std::mem::ManuallyDrop::new(mem),
                    self,
                ))
            }
        }
    }

    fn get_memory_mut(
        &mut self,
        name: impl AsRef<str>,
    ) -> WasmEdgeResult<InnerRef<Memory, &mut Self>>
    where
        Self: Sized,
    {
        unsafe {
            let mem_name: WasmEdgeString = name.as_ref().into();
            let ctx = ffi::WasmEdge_ModuleInstanceFindMemory(self.as_ptr(), mem_name.as_raw());

            if ctx.is_null() {
                Err(Box::new(WasmEdgeError::Instance(
                    InstanceError::NotFoundMem(name.as_ref().to_string()),
                )))
            } else {
                let mem = Memory {
                    inner: InnerMemory(ctx),
                };

                Ok(InnerRef::create_from_mut(
                    std::mem::ManuallyDrop::new(mem),
                    self,
                ))
            }
        }
    }

    /// Returns the exported [global instance](crate::Global) by name.
    ///
    /// # Argument
    ///
    /// * `name` - The name of the target exported [global instance](crate::Global).
    ///
    /// # Error
    ///
    /// If fail to find the target [global instance](crate::Global), then an error is returned.
    fn get_global(&self, name: impl AsRef<str>) -> WasmEdgeResult<InnerRef<Global, &Self>>
    where
        Self: Sized,
    {
        let global_name: WasmEdgeString = name.as_ref().into();
        let ctx =
            unsafe { ffi::WasmEdge_ModuleInstanceFindGlobal(self.as_ptr(), global_name.as_raw()) };
        match ctx.is_null() {
            true => Err(Box::new(WasmEdgeError::Instance(
                InstanceError::NotFoundGlobal(name.as_ref().to_string()),
            ))),
            false => {
                let value = std::mem::ManuallyDrop::new(Global {
                    inner: InnerGlobal(ctx),
                });
                Ok(unsafe { InnerRef::create_from_ref(value, self) })
            }
        }
    }

    fn get_global_mut(
        &mut self,
        name: impl AsRef<str>,
    ) -> WasmEdgeResult<InnerRef<Global, &mut Self>>
    where
        Self: Sized,
    {
        let global_name: WasmEdgeString = name.as_ref().into();
        let ctx =
            unsafe { ffi::WasmEdge_ModuleInstanceFindGlobal(self.as_ptr(), global_name.as_raw()) };
        match ctx.is_null() {
            true => Err(Box::new(WasmEdgeError::Instance(
                InstanceError::NotFoundGlobal(name.as_ref().to_string()),
            ))),
            false => {
                let value = std::mem::ManuallyDrop::new(Global {
                    inner: InnerGlobal(ctx),
                });
                Ok(unsafe { InnerRef::create_from_mut(value, self) })
            }
        }
    }

    /// Returns the length of the exported [function instances](crate::Function) in this module instance.
    fn func_len(&self) -> u32 {
        unsafe { ffi::WasmEdge_ModuleInstanceListFunctionLength(self.as_ptr()) }
    }

    /// Returns the names of the exported [function instances](crate::Function) in this module instance.
    fn func_names(&self) -> Option<Vec<String>> {
        let len_func_names = self.func_len();
        match len_func_names > 0 {
            true => {
                let func_names = unsafe {
                    list(len_func_names, |ptr, len| {
                        ffi::WasmEdge_ModuleInstanceListFunction(self.as_ptr(), ptr, len)
                    })
                };

                let names = func_names
                    .into_iter()
                    .map(|x| x.into())
                    .collect::<Vec<String>>();
                Some(names)
            }
            false => None,
        }
    }

    /// Returns the exported [function instance](crate::Function) by name.
    ///
    /// # Argument
    ///
    /// * `name` - The name of the target exported [function instance](crate::Function).
    ///
    /// # Error
    ///
    /// If fail to find the target [function](crate::Function), then an error is returned.
    fn get_func(&self, name: &str) -> WasmEdgeResult<FuncRef<&Instance>> {
        unsafe {
            let func_name: WasmEdgeString = name.into();
            let func_ctx =
                ffi::WasmEdge_ModuleInstanceFindFunction(self.as_ptr(), func_name.as_raw());

            if func_ctx.is_null() {
                Err(Box::new(WasmEdgeError::Instance(
                    InstanceError::NotFoundFunc(name.to_string()),
                )))
            } else {
                let value = Function::from_raw(func_ctx);
                Ok(FuncRef::create_ref(std::mem::ManuallyDrop::new(value)))
            }
        }
    }

    /// Returns the exported [function instance](crate::Function) by name.
    ///
    /// # Argument
    ///
    /// * `name` - The name of the target exported [function instance](crate::Function).
    ///
    /// # Error
    ///
    /// If fail to find the target [function](crate::Function), then an error is returned.
    fn get_func_mut(&mut self, name: &str) -> WasmEdgeResult<FuncRef<&mut Instance>> {
        unsafe {
            let func_name: WasmEdgeString = name.into();
            let func_ctx =
                ffi::WasmEdge_ModuleInstanceFindFunction(self.as_ptr(), func_name.as_raw());

            if func_ctx.is_null() {
                Err(Box::new(WasmEdgeError::Instance(
                    InstanceError::NotFoundFunc(name.to_string()),
                )))
            } else {
                let value = Function::from_raw(func_ctx);
                Ok(FuncRef::create_mut(std::mem::ManuallyDrop::new(value)))
            }
        }
    }

    /// Returns the length of the exported [table instances](crate::Table) in this module instance.
    fn table_len(&self) -> u32 {
        unsafe { ffi::WasmEdge_ModuleInstanceListTableLength(self.as_ptr()) }
    }

    /// Returns the names of the exported [table instances](crate::Table) in this module instance.
    fn table_names(&self) -> Option<Vec<String>> {
        let len_table_names = self.table_len();
        match len_table_names > 0 {
            true => {
                let table_names = unsafe {
                    list(len_table_names, |ptr, len| {
                        ffi::WasmEdge_ModuleInstanceListTable(self.as_ptr(), ptr, len)
                    })
                };

                let names = table_names
                    .into_iter()
                    .map(|x| x.into())
                    .collect::<Vec<String>>();
                Some(names)
            }
            false => None,
        }
    }

    /// Returns the length of the exported [memory instances](crate::Memory) in this module instance.
    fn mem_len(&self) -> u32 {
        unsafe { ffi::WasmEdge_ModuleInstanceListMemoryLength(self.as_ptr()) }
    }

    /// Returns the names of all exported [memory instances](crate::Memory) in this module instance.
    fn mem_names(&self) -> Option<Vec<String>> {
        let len_mem_names = self.mem_len();
        match len_mem_names > 0 {
            true => {
                let mem_names = unsafe {
                    list(len_mem_names, |ptr, len| {
                        ffi::WasmEdge_ModuleInstanceListMemory(self.as_ptr(), ptr, len)
                    })
                };

                let names = mem_names
                    .into_iter()
                    .map(|x| x.into())
                    .collect::<Vec<String>>();
                Some(names)
            }
            false => None,
        }
    }

    /// Returns the length of the exported [global instances](crate::Global) in this module instance.
    fn global_len(&self) -> u32 {
        unsafe { ffi::WasmEdge_ModuleInstanceListGlobalLength(self.as_ptr()) }
    }

    /// Returns the names of the exported [global instances](crate::Global) in this module instance.
    fn global_names(&self) -> Option<Vec<String>> {
        let len_global_names = self.global_len();
        match len_global_names > 0 {
            true => {
                let global_names = unsafe {
                    list(len_global_names, |ptr, len| {
                        ffi::WasmEdge_ModuleInstanceListGlobal(self.as_ptr(), ptr, len)
                    })
                };

                let names = global_names
                    .into_iter()
                    .map(|x| x.into())
                    .collect::<Vec<String>>();
                Some(names)
            }
            false => None,
        }
    }

    /// # Safety
    ///
    /// Provides a raw pointer to the inner module instance context.
    /// The lifetime of the returned pointer must not exceed that of the object itself.
    unsafe fn as_ptr(&self) -> *const ffi::WasmEdge_ModuleInstanceContext;
}

/// An [ImportModule] represents a host module with a name. A host module consists of one or more host [function](crate::Function), [table](crate::Table), [memory](crate::Memory), and [global](crate::Global) instances,  which are defined outside wasm modules and fed into wasm modules as imports.
#[derive(Debug)]
pub struct ImportModule<T: ?Sized> {
    pub(crate) inner: InnerInstance,
    name: String,
    _data: std::marker::PhantomData<T>,
}
impl<T: ?Sized> Drop for ImportModule<T> {
    fn drop(&mut self) {
        unsafe {
            ffi::WasmEdge_ModuleInstanceDelete(self.inner.0);
        }
    }
}

unsafe extern "C" fn import_data_finalizer<T>(ptr: *mut std::os::raw::c_void) {
    let box_data: Box<T> = Box::from_raw(ptr as _);
    std::mem::drop(box_data)
}

impl<T: Sized> ImportModule<T> {
    /// Creates a module instance which is used to import host functions, tables, memories, and globals into a wasm module.
    ///
    /// # Argument
    ///
    /// * `name` - The name of the import module instance.
    ///
    /// * `data` - The host context data used in this function.
    ///
    /// # Error
    ///
    /// If fail to create the import module instance, then an error is returned.
    pub fn create(name: impl AsRef<str>, data: Box<T>) -> WasmEdgeResult<Self> {
        let raw_name = WasmEdgeString::from(name.as_ref());

        // ffi::WasmEdge_ModuleInstanceGetModuleName(Cxt)

        let ctx = unsafe {
            ffi::WasmEdge_ModuleInstanceCreateWithData(
                raw_name.as_raw(),
                Box::leak(data) as *mut _ as *mut std::ffi::c_void,
                Some(import_data_finalizer::<T>),
            )
        };

        let import = Self {
            inner: InnerInstance(ctx),
            name: name.as_ref().to_string(),
            _data: Default::default(),
        };

        Ok(import)
    }

    /// # Safety
    ///
    /// Provides a raw pointer to the inner module instance context.
    /// The lifetime of the returned pointer must not exceed that of the object itself.
    pub unsafe fn as_raw(&self) -> *mut ffi::WasmEdge_ModuleInstanceContext {
        self.inner.0
    }

    /// # Safety
    ///
    /// This function will take over the lifetime management of `ctx`, so do not call `ffi::WasmEdge_ModuleInstanceDelete` on `ctx` after this.
    pub unsafe fn from_raw(ctx: *mut ffi::WasmEdge_ModuleInstanceContext) -> Self {
        // the name belongs to the context
        let name = ffi::WasmEdge_ModuleInstanceGetModuleName(ctx).into();
        Self {
            inner: InnerInstance(ctx),
            name,
            _data: Default::default(),
        }
    }

    pub fn get_host_data(&self) -> &T {
        unsafe { &*(ffi::WasmEdge_ModuleInstanceGetHostData(self.as_ptr()) as *mut T) }
    }

    pub fn get_host_data_mut(&mut self) -> &mut T {
        unsafe { &mut *(ffi::WasmEdge_ModuleInstanceGetHostData(self.as_ptr()) as *mut T) }
    }
}
impl<T: Sized> AsInstance for ImportModule<T> {
    unsafe fn as_ptr(&self) -> *const ffi::WasmEdge_ModuleInstanceContext {
        self.inner.0
    }

    fn name(&self) -> Option<String> {
        Some(self.name.clone())
    }
}
impl<T: Sized> ImportModule<T> {
    /// Adds a [host function](crate::Function) to this module instance under the given name.
    ///
    /// # Errors
    ///
    /// Fails with [`WrongVMWorkflow`](wasmedge_types::error::CoreCommonError::WrongVMWorkflow)
    /// once the module instance is finalized, which WasmEdge does the first time one of its host
    /// functions is called. The rejected function is dropped.
    pub fn add_func(&mut self, name: impl AsRef<str>, func: Function) -> WasmEdgeResult<()> {
        let func_name: WasmEdgeString = name.into();
        unsafe {
            check(ffi::WasmEdge_ModuleInstanceAddFunction(
                self.inner.0,
                func_name.as_raw(),
                func.get_func_raw(),
            ))?;
        }
        // The module instance owns the function now.
        std::mem::forget(func);
        Ok(())
    }

    /// Adds a [table](crate::Table) to this module instance under the given name.
    ///
    /// # Errors
    ///
    /// Fails with [`WrongVMWorkflow`](wasmedge_types::error::CoreCommonError::WrongVMWorkflow)
    /// once the module instance is finalized, which WasmEdge does the first time one of its host
    /// functions is called. The rejected table is dropped.
    pub fn add_table(&mut self, name: impl AsRef<str>, table: Table) -> WasmEdgeResult<()> {
        let table_name: WasmEdgeString = name.as_ref().into();
        unsafe {
            check(ffi::WasmEdge_ModuleInstanceAddTable(
                self.inner.0,
                table_name.as_raw(),
                table.inner.0,
            ))?;
        }
        // The module instance owns the table now.
        std::mem::forget(table);
        Ok(())
    }

    /// Adds a [memory](crate::Memory) to this module instance under the given name.
    ///
    /// # Errors
    ///
    /// Fails with [`WrongVMWorkflow`](wasmedge_types::error::CoreCommonError::WrongVMWorkflow)
    /// once the module instance is finalized, which WasmEdge does the first time one of its host
    /// functions is called. The rejected memory is dropped.
    pub fn add_memory(&mut self, name: impl AsRef<str>, memory: Memory) -> WasmEdgeResult<()> {
        let mem_name: WasmEdgeString = name.as_ref().into();
        unsafe {
            check(ffi::WasmEdge_ModuleInstanceAddMemory(
                self.inner.0,
                mem_name.as_raw(),
                memory.inner.0,
            ))?;
        }
        // The module instance owns the memory now.
        std::mem::forget(memory);
        Ok(())
    }

    /// Adds a [global](crate::Global) to this module instance under the given name.
    ///
    /// # Errors
    ///
    /// Fails with [`WrongVMWorkflow`](wasmedge_types::error::CoreCommonError::WrongVMWorkflow)
    /// once the module instance is finalized, which WasmEdge does the first time one of its host
    /// functions is called. The rejected global is dropped.
    pub fn add_global(&mut self, name: impl AsRef<str>, global: Global) -> WasmEdgeResult<()> {
        let global_name: WasmEdgeString = name.as_ref().into();
        unsafe {
            check(ffi::WasmEdge_ModuleInstanceAddGlobal(
                self.inner.0,
                global_name.as_raw(),
                global.inner.0,
            ))?;
        }
        // The module instance owns the global now.
        std::mem::forget(global);
        Ok(())
    }
}

/// A [WasiModule] is a module instance for the WASI specification.
#[derive(Debug)]
pub struct WasiModule(Instance);

impl AsRef<Instance> for WasiModule {
    fn as_ref(&self) -> &Instance {
        &self.0
    }
}
impl AsMut<Instance> for WasiModule {
    fn as_mut(&mut self) -> &mut Instance {
        &mut self.0
    }
}

impl WasiModule {
    /// Creates a WASI host module which contains the WASI host functions, and initializes it with the given parameters.
    ///
    /// # Arguments
    ///
    /// * `args` - The commandline arguments. The first argument is the program name.
    ///
    /// * `envs` - The environment variables in the format `ENV_VAR_NAME=VALUE`.
    ///
    /// * `preopens` - The directories to pre-open. The required format is `GUEST_PATH:HOST_PATH[:readonly]`, or `GUEST_PATH::HOST_PATH[::readonly]` if a path contains `:`, as a Windows drive path does. WasmEdge skips a directory that it cannot open or whose mode is not `readonly`, and only logs an error.
    ///
    /// # Error
    ///
    /// If fail to create a host module, then an error is returned.
    pub fn create(
        args: Option<Vec<&str>>,
        envs: Option<Vec<&str>>,
        preopens: Option<Vec<&str>>,
    ) -> WasmEdgeResult<Self> {
        Self::create_impl(args, envs, preopens, None)
    }

    /// Creates a WASI host module with custom standard-stream file descriptors.
    ///
    /// `args`, `envs`, and `preopens` have the same meaning as in [`Self::create`].
    /// `stdin_fd`, `stdout_fd`, and `stderr_fd` are mapped to WASI descriptors 0,
    /// 1, and 2, respectively. The runtime borrows these descriptors; it does
    /// not duplicate them or take ownership of them.
    ///
    /// On Unix, these are native file descriptors. On Windows, these must be
    /// C runtime file descriptors, not Windows `HANDLE` values.
    ///
    /// # Safety
    ///
    /// The caller must keep all three descriptors valid and open until this
    /// WASI module is dropped. They must be suitable for reading from
    /// stdin and writing to stdout and stderr, respectively. Closing a
    /// descriptor early can cause the guest to access a different resource
    /// if the operating system reuses its descriptor number.
    ///
    /// # Errors
    ///
    /// Returns an error if the runtime fails to create the host module or refuses a descriptor.
    pub unsafe fn create_with_fds(
        args: Option<Vec<&str>>,
        envs: Option<Vec<&str>>,
        preopens: Option<Vec<&str>>,
        stdin_fd: i32,
        stdout_fd: i32,
        stderr_fd: i32,
    ) -> WasmEdgeResult<Self> {
        let wasi = Self::create_impl(args, envs, preopens, Some([stdin_fd, stdout_fd, stderr_fd]))?;
        // The runtime only logs that it refuses a descriptor. The module then has none at all.
        match wasi.get_native_handler(0) {
            Ok(_) => Ok(wasi),
            Err(_) => Err(Box::new(WasmEdgeError::ImportObjCreate)),
        }
    }

    fn create_impl(
        args: Option<Vec<&str>>,
        envs: Option<Vec<&str>>,
        preopens: Option<Vec<&str>>,
        fds: Option<[i32; 3]>,
    ) -> WasmEdgeResult<Self> {
        // parse args
        let cstr_args: Vec<_> = match args {
            Some(args) => args
                .iter()
                .map(|&x| std::ffi::CString::new(x).unwrap())
                .collect(),
            None => vec![],
        };
        let mut p_args: Vec<_> = cstr_args.iter().map(|x| x.as_ptr()).collect();
        let p_args_len = u32::try_from(p_args.len()).map_err(|_| WasmEdgeError::ImportObjCreate)?;
        p_args.push(std::ptr::null());

        // parse envs
        let cstr_envs: Vec<_> = match envs {
            Some(envs) => envs
                .iter()
                .map(|&x| std::ffi::CString::new(x).unwrap())
                .collect(),
            None => vec![],
        };
        let mut p_envs: Vec<_> = cstr_envs.iter().map(|x| x.as_ptr()).collect();
        let p_envs_len = u32::try_from(p_envs.len()).map_err(|_| WasmEdgeError::ImportObjCreate)?;
        p_envs.push(std::ptr::null());

        // parse preopens
        let cstr_preopens: Vec<_> = match preopens {
            Some(preopens) => preopens
                .iter()
                .map(|&x| std::ffi::CString::new(x).unwrap())
                .collect(),
            None => vec![],
        };
        let mut p_preopens: Vec<_> = cstr_preopens.iter().map(|x| x.as_ptr()).collect();
        let p_preopens_len =
            u32::try_from(p_preopens.len()).map_err(|_| WasmEdgeError::ImportObjCreate)?;
        p_preopens.push(std::ptr::null());

        let ctx = unsafe {
            match fds {
                Some([stdin_fd, stdout_fd, stderr_fd]) => {
                    ffi::WasmEdge_ModuleInstanceCreateWASIWithFds(
                        p_args.as_ptr(),
                        p_args_len,
                        p_envs.as_ptr(),
                        p_envs_len,
                        p_preopens.as_ptr(),
                        p_preopens_len,
                        stdin_fd,
                        stdout_fd,
                        stderr_fd,
                    )
                }
                None => ffi::WasmEdge_ModuleInstanceCreateWASI(
                    p_args.as_ptr(),
                    p_args_len,
                    p_envs.as_ptr(),
                    p_envs_len,
                    p_preopens.as_ptr(),
                    p_preopens_len,
                ),
            }
        };
        match ctx.is_null() {
            true => Err(Box::new(WasmEdgeError::ImportObjCreate)),
            false => Ok(Self(Instance {
                inner: InnerInstance(ctx),
            })),
        }
    }

    /// Returns the name of the module instance.
    pub fn name(&self) -> &str {
        "wasi_snapshot_preview1"
    }

    /// Initializes the WASI host module with the given parameters.
    ///
    /// This replaces the arguments and the environment variables of an earlier call, but not its pre-opened directories:
    /// the guest can still use them, and a new directory that would get the descriptor of one of them is ignored.
    /// Create a new [WasiModule] for another guest.
    ///
    /// # Arguments
    ///
    /// * `args` - The commandline arguments. The first argument is the program name.
    ///
    /// * `envs` - The environment variables in the format `ENV_VAR_NAME=VALUE`.
    ///
    /// * `preopens` - The directories to pre-open. The required format is `GUEST_PATH:HOST_PATH[:readonly]`, or `GUEST_PATH::HOST_PATH[::readonly]` if a path contains `:`, as a Windows drive path does. WasmEdge skips a directory that it cannot open or whose mode is not `readonly`, and only logs an error.
    pub fn init_wasi(
        &mut self,
        args: Option<Vec<&str>>,
        envs: Option<Vec<&str>>,
        preopens: Option<Vec<&str>>,
    ) {
        // parse args
        let cstr_args: Vec<_> = match args {
            Some(args) => args
                .iter()
                .map(|&x| std::ffi::CString::new(x).unwrap())
                .collect(),
            None => vec![],
        };
        let mut p_args: Vec<_> = cstr_args.iter().map(|x| x.as_ptr()).collect();
        let p_args_len = u32::try_from(p_args.len()).expect("too many WASI args for the C API");
        p_args.push(std::ptr::null());

        // parse envs
        let cstr_envs: Vec<_> = match envs {
            Some(envs) => envs
                .iter()
                .map(|&x| std::ffi::CString::new(x).unwrap())
                .collect(),
            None => vec![],
        };
        let mut p_envs: Vec<_> = cstr_envs.iter().map(|x| x.as_ptr()).collect();
        let p_envs_len = u32::try_from(p_envs.len()).expect("too many WASI envs for the C API");
        p_envs.push(std::ptr::null());

        // parse preopens
        let cstr_preopens: Vec<_> = match preopens {
            Some(preopens) => preopens
                .iter()
                .map(|&x| std::ffi::CString::new(x).unwrap())
                .collect(),
            None => vec![],
        };
        let mut p_preopens: Vec<_> = cstr_preopens.iter().map(|x| x.as_ptr()).collect();
        let p_preopens_len =
            u32::try_from(p_preopens.len()).expect("too many WASI preopens for the C API");
        p_preopens.push(std::ptr::null());

        unsafe {
            ffi::WasmEdge_ModuleInstanceInitWASI(
                self.0.as_ptr() as *mut _,
                p_args.as_ptr(),
                p_args_len,
                p_envs.as_ptr(),
                p_envs_len,
                p_preopens.as_ptr(),
                p_preopens_len,
            )
        };
    }

    /// Returns the WASI exit code.
    ///
    /// The WASI exit code can be accessed after running the "_start" function of a `wasm32-wasi` program.
    pub fn exit_code(&self) -> u32 {
        unsafe { ffi::WasmEdge_ModuleInstanceWASIGetExitCode(self.0.as_ptr()) }
    }

    /// Returns the native handler from the mapped FD/Handler.
    ///
    /// # Argument
    ///
    /// * `fd` - The WASI mapped Fd.
    ///
    /// # Error
    ///
    /// If fail to get the native handler, then an error is returned.
    pub fn get_native_handler(&self, fd: i32) -> WasmEdgeResult<u64> {
        let mut handler: u64 = 0;
        let code: u32 = unsafe {
            ffi::WasmEdge_ModuleInstanceWASIGetNativeHandler(
                self.0.as_ptr(),
                fd,
                &mut handler as *mut u64,
            )
        };

        match code {
            0 => Ok(handler),
            _ => Err(Box::new(WasmEdgeError::Instance(
                InstanceError::NotFoundMappedFdHandler,
            ))),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{CallingFrame, Executor, GlobalType, ImportModule, Store, TableType, WasmValue};

    use wasmedge_types::{
        error::{CoreCommonError, CoreError, CoreExecutionError},
        FuncType, MemoryType, Mutability, RefType, ValType,
    };

    #[test]
    #[allow(clippy::assertions_on_result_states)]
    fn test_instance_add_instance() {
        let host_name = "extern";

        // create an import module
        let result = ImportModule::<()>::create(host_name, Box::new(()));
        assert!(result.is_ok());
        let mut import = result.unwrap();

        // create a host function
        let func_ty = wasmedge_types::FuncType::new(
            vec![ValType::ExternRef, ValType::I32],
            vec![ValType::I32],
        );

        let result = unsafe {
            Function::create_sync_func(&func_ty, real_add, import.get_host_data_mut(), 0)
        };
        assert!(result.is_ok());

        let host_func = result.unwrap();
        // add the host function
        import.add_func("func-add", host_func).unwrap();

        // create a table
        let table_ty = TableType::new(RefType::FuncRef, 10, Some(20));
        let result = Table::create(table_ty);
        assert!(result.is_ok());
        let host_table = result.unwrap();
        // add the table
        import.add_table("table", host_table).unwrap();

        // create a memory
        let result = MemoryType::new(1, Some(2), false);
        assert!(result.is_ok());
        let mem_ty = result.unwrap();
        let result = Memory::create(&mem_ty);
        assert!(result.is_ok());
        let host_memory = result.unwrap();
        // add the memory
        import.add_memory("memory", host_memory).unwrap();

        // create a global
        let global_ty = GlobalType::new(ValType::I32, Mutability::Const);
        let result = Global::create(&global_ty, WasmValue::from_i32(666));
        assert!(result.is_ok());
        let host_global = result.unwrap();
        // add the global
        import.add_global("global_i32", host_global).unwrap();
    }

    #[test]
    fn test_import_module_rejects_additions_once_finalized(
    ) -> Result<(), Box<dyn std::error::Error>> {
        let mut import = ImportModule::<()>::create("extern", Box::new(()))?;
        let func_ty = FuncType::new(vec![ValType::I32; 2], vec![ValType::I32]);
        let add = unsafe {
            Function::create_sync_func(&func_ty, real_add, import.get_host_data_mut(), 0)?
        };
        import.add_func("add", add)?;

        // Calling one of its host functions finalizes the module instance.
        let mut executor = Executor::create(None, None)?;
        let mut add_ref = import.get_func_mut("add")?;
        let returns = executor.call_func(
            &mut add_ref,
            vec![WasmValue::from_i32(1), WasmValue::from_i32(2)],
        )?;
        assert_eq!(returns[0].to_i32(), 3);

        let finalized = Box::new(WasmEdgeError::Core(CoreError::Common(
            CoreCommonError::WrongVMWorkflow,
        )));

        let late_add = unsafe {
            Function::create_sync_func(&func_ty, real_add, import.get_host_data_mut(), 0)?
        };
        assert_eq!(
            import.add_func("late_add", late_add),
            Err(finalized.clone())
        );

        let table = Table::create(TableType::new(RefType::FuncRef, 10, Some(20)))?;
        assert_eq!(
            import.add_table("late_table", table),
            Err(finalized.clone())
        );

        let memory = Memory::create(&MemoryType::new(1, Some(2), false)?)?;
        assert_eq!(
            import.add_memory("late_memory", memory),
            Err(finalized.clone())
        );

        let global = Global::create(
            &GlobalType::new(ValType::I32, Mutability::Const),
            WasmValue::from_i32(666),
        )?;
        assert_eq!(import.add_global("late_global", global), Err(finalized));

        Ok(())
    }

    #[test]
    fn test_instance_get_table_mut() -> Result<(), Box<dyn std::error::Error>> {
        let mut import = ImportModule::<()>::create("extern", Box::new(()))?;
        let table = Table::create(TableType::new(RefType::FuncRef, 1, Some(10)))?;
        import.add_table("table", table)?;

        import.get_table_mut("table")?.grow(2)?;
        assert_eq!(import.get_table("table")?.capacity(), 3);
        assert_eq!(
            import.get_table_mut("missing").map(|_| ()),
            Err(Box::new(WasmEdgeError::Instance(
                InstanceError::NotFoundTable("missing".into())
            )))
        );
        Ok(())
    }

    #[test]
    fn test_instance_import_module_from_raw() {
        let import = ImportModule::create("extern", Box::new(7_i32)).unwrap();
        let import = std::mem::ManuallyDrop::new(import);
        // SAFETY: Nothing else owns the context, and its host data is an `i32`.
        let import = unsafe { ImportModule::<i32>::from_raw(import.as_raw()) };
        assert_eq!(import.name().as_deref(), Some("extern"));
        assert_eq!(import.get_host_data(), &7);
    }

    #[cfg(target_family = "unix")]
    #[test]
    fn test_instance_wasi() {
        // create a wasi module instance
        {
            let result = WasiModule::create(None, None, None);
            assert!(result.is_ok());

            let result = WasiModule::create(
                Some(vec!["arg1", "arg2"]),
                Some(vec!["ENV1=VAL1", "ENV1=VAL2", "ENV3=VAL3"]),
                Some(vec![
                    "apiTestData",
                    "Makefile",
                    "CMakeFiles",
                    "ssvmAPICoreTests",
                    ".:.",
                ]),
            );
            assert!(result.is_ok());

            let result = WasiModule::create(
                None,
                Some(vec!["ENV1=VAL1", "ENV1=VAL2", "ENV3=VAL3"]),
                Some(vec![
                    "apiTestData",
                    "Makefile",
                    "CMakeFiles",
                    "ssvmAPICoreTests",
                    ".:.",
                ]),
            );
            assert!(result.is_ok());
            let wasi_import = result.unwrap();
            assert_eq!(wasi_import.exit_code(), 0);
        }
    }

    #[test]
    fn test_instance_wasi_refused_descriptor() {
        // SAFETY: The runtime checks the descriptors before it uses one, and -1 is never open.
        let result = unsafe { WasiModule::create_with_fds(None, None, None, 0, 1, -1) };
        assert_eq!(
            result.unwrap_err(),
            Box::new(WasmEdgeError::ImportObjCreate)
        );
    }

    #[test]
    #[allow(clippy::assertions_on_result_states)]
    fn test_instance_find_xxx() -> Result<(), Box<dyn std::error::Error>> {
        let module_name = "extern_module";

        // create ImportModule instance
        let result = ImportModule::create(module_name, Box::new(()));
        assert!(result.is_ok());
        let mut import = result.unwrap();

        // add host function
        let func_ty = FuncType::new(vec![ValType::I32; 2], vec![ValType::I32]);
        let result = unsafe {
            Function::create_sync_func(&func_ty, real_add, import.get_host_data_mut(), 0)
        };
        assert!(result.is_ok());
        let host_func = result.unwrap();
        import.add_func("add", host_func)?;

        // add table
        let ty = TableType::new(RefType::FuncRef, 0, Some(u32::MAX.into()));
        let result = Table::create(ty);
        assert!(result.is_ok());
        let table = result.unwrap();
        import.add_table("table", table)?;

        // add memory
        let result = MemoryType::new(0, Some(u32::MAX.into()), false);
        assert!(result.is_ok());
        let mem_ty = result.unwrap();
        let result = Memory::create(&mem_ty);
        assert!(result.is_ok());
        let memory = result.unwrap();
        import.add_memory("mem", memory)?;

        // add global
        let ty = GlobalType::new(ValType::F32, Mutability::Const);
        let result = Global::create(&ty, WasmValue::from_f32(3.5));
        assert!(result.is_ok());
        let global = result.unwrap();
        import.add_global("global", global)?;

        // create an executor
        let mut executor = Executor::create(None, None)?;

        // create a store
        let mut store = Store::create()?;

        executor.register_import_module(&mut store, &import)?;

        // get the module named "extern"
        let result = store.module("extern_module");
        assert!(result.is_ok());
        let instance = result.unwrap();

        // check the name of the module
        assert!(instance.name().is_some());
        assert_eq!(instance.name().unwrap(), "extern_module");

        // get the exported function named "fib"
        let result = instance.get_func("add");
        assert!(result.is_ok());
        let func = result.unwrap();

        // check the type of the function
        let result = func.ty();
        assert!(result.is_some());
        let ty = result.unwrap();

        // check the parameter types
        assert_eq!(ty.args(), &[ValType::I32, ValType::I32]);

        // check the return types
        assert_eq!(ty.returns(), &[ValType::I32]);

        // get the exported table named "table"
        let result = instance.get_table("table");
        assert!(result.is_ok());
        let table = result.unwrap();

        // check the type of the table
        let result = table.ty();
        assert!(result.is_ok());
        let ty = result.unwrap();
        assert_eq!(ty.elem_ty(), RefType::FuncRef);
        assert_eq!(ty.minimum(), 0);
        assert_eq!(ty.maximum(), Some(u32::MAX.into()));

        // get the exported memory named "mem"
        let result = instance.get_memory_ref("mem");
        assert!(result.is_ok());
        let memory = result.unwrap();

        // check the type of the memory
        let result = memory.ty();
        assert!(result.is_ok());
        let ty = result.unwrap();
        assert_eq!(ty.minimum(), 0);
        assert_eq!(ty.maximum(), Some(u32::MAX.into()));

        // get the exported global named "global"
        let result = instance.get_global("global");
        assert!(result.is_ok());
        let global = result.unwrap();

        // check the type of the global
        let result = global.ty();
        assert!(result.is_ok());
        let global = result.unwrap();
        assert_eq!(global.value_ty(), ValType::F32);
        assert_eq!(global.mutability(), Mutability::Const);

        Ok(())
    }

    #[test]
    #[allow(clippy::assertions_on_result_states)]
    fn test_instance_find_names() -> Result<(), Box<dyn std::error::Error>> {
        let module_name = "extern_module";

        // create ImportModule instance
        let result = ImportModule::create(module_name, Box::new(()));
        assert!(result.is_ok());
        let mut import = result.unwrap();

        // add host function
        let func_ty = FuncType::new(vec![ValType::I32; 2], vec![ValType::I32]);
        let result = unsafe {
            Function::create_sync_func(&func_ty, real_add, import.get_host_data_mut(), 0)
        };
        assert!(result.is_ok());
        let host_func = result.unwrap();
        import.add_func("add", host_func)?;

        // add table
        let ty = TableType::new(RefType::FuncRef, 0, Some(u32::MAX.into()));
        let result = Table::create(ty);
        assert!(result.is_ok());
        let table = result.unwrap();
        import.add_table("table", table)?;

        // add memory
        let result = MemoryType::new(0, Some(u32::MAX.into()), false);
        assert!(result.is_ok());
        let mem_ty = result.unwrap();
        let result = Memory::create(&mem_ty);
        assert!(result.is_ok());
        let memory = result.unwrap();
        import.add_memory("mem", memory)?;

        // add global
        let ty = GlobalType::new(ValType::F32, Mutability::Const);
        let result = Global::create(&ty, WasmValue::from_f32(3.5));
        assert!(result.is_ok());
        let global = result.unwrap();
        import.add_global("global", global)?;

        // create an executor
        let mut executor = Executor::create(None, None)?;

        // create a store
        let mut store = Store::create()?;

        executor.register_import_module(&mut store, &import)?;

        // get the module named "extern"
        let result = store.module("extern_module");
        assert!(result.is_ok());
        let instance = result.unwrap();

        // check the name of the module
        assert!(instance.name().is_some());
        assert_eq!(instance.name().unwrap(), "extern_module");

        assert_eq!(instance.func_len(), 1);
        let result = instance.func_names();
        assert!(result.is_some());
        assert_eq!(result.unwrap(), ["add"]);

        assert_eq!(instance.table_len(), 1);
        let result = instance.table_names();
        assert!(result.is_some());
        assert_eq!(result.unwrap(), ["table"]);

        assert_eq!(instance.mem_len(), 1);
        let result = instance.mem_names();
        assert!(result.is_some());
        assert_eq!(result.unwrap(), ["mem"]);

        assert_eq!(instance.global_len(), 1);
        let result = instance.global_names();
        assert!(result.is_some());
        assert_eq!(result.unwrap(), ["global"]);

        Ok(())
    }

    fn real_add(
        _data: &mut (),
        _inst: &mut Instance,
        _frame: &mut CallingFrame,
        inputs: Vec<WasmValue>,
    ) -> Result<Vec<WasmValue>, CoreError> {
        if inputs.len() != 2 {
            return Err(CoreError::Execution(CoreExecutionError::FuncSigMismatch));
        }

        let a = if inputs[0].ty() == ValType::I32 {
            inputs[0].to_i32()
        } else {
            return Err(CoreError::Execution(CoreExecutionError::FuncSigMismatch));
        };

        let b = if inputs[1].ty() == ValType::I32 {
            inputs[1].to_i32()
        } else {
            return Err(CoreError::Execution(CoreExecutionError::FuncSigMismatch));
        };

        let c = a + b;

        Ok(vec![WasmValue::from_i32(c)])
    }
}
