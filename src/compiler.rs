//! Defines WasmEdge ahead-of-time compiler.

use crate::{config::Config, WasmEdgeResult};
use std::path::{Path, PathBuf};
use wasmedge_sys as sys;

/// Defines WasmEdge ahead-of-time(AOT) compiler and the relevant APIs.
///
/// Compile modules again after a WasmEdge upgrade that changes the format of the compiled code, as 0.19.0 does. Otherwise, in the [Aot](crate::RunMode::Aot) run mode, the only one that uses compiled code, a module in the [Wasm](crate::CompilerOutputFormat::Wasm) output format still loads but runs interpreted, and WasmEdge only logs an error. One in the [Native](crate::CompilerOutputFormat::Native) output format fails to load with [MalformedVersion](wasmedge_types::error::CoreLoadError::MalformedVersion). The other run modes reject every module in the Native format with [MalformedMagic](wasmedge_types::error::CoreLoadError::MalformedMagic).
#[derive(Debug)]
pub struct Compiler {
    pub(crate) inner: sys::Compiler,
}
impl Compiler {
    /// Creates a new AOT compiler.
    ///
    /// # Error
    ///
    /// If fail to create a AOT compiler, then an error is returned.
    pub fn new(config: Option<&Config>) -> WasmEdgeResult<Self> {
        let inner = match config {
            Some(cfg) => sys::Compiler::create(Some(&cfg.inner))?,
            None => sys::Compiler::create(None)?,
        };

        Ok(Self { inner })
    }

    /// Compiles the given wasm file into a shared library file (*.so in Linux, *.dylib in macOS, or *.dll in Windows). The file path of the generated shared library file will be returned if the method works successfully.
    ///
    /// # Arguments
    ///
    /// * `wasm_file` - The target wasm file.
    ///
    /// * `filename` - The filename of the generated shared library file.
    ///
    /// * `out_dir` - The target directory to save the generated shared library file.
    ///
    /// # Error
    ///
    /// If fail to compile, then an error is returned.
    pub fn compile_from_file(
        &self,
        wasm_file: impl AsRef<Path>,
        filename: impl AsRef<str>,
        out_dir: impl AsRef<Path>,
    ) -> WasmEdgeResult<PathBuf> {
        #[cfg(target_os = "linux")]
        let extension = "so";
        #[cfg(target_os = "macos")]
        let extension = "dylib";
        #[cfg(target_os = "windows")]
        let extension = "dll";
        let aot_file = out_dir
            .as_ref()
            .join(format!("{}.{}", filename.as_ref(), extension));
        self.inner.compile_from_file(wasm_file, &aot_file)?;

        Ok(aot_file)
    }

    /// Compiles the given wasm bytes into a shared library file (*.so in Linux, *.dylib in macOS, or *.dll in Windows). The file path of the generated shared library file will be returned if the method works successfully.
    ///
    /// # Argument
    ///
    /// * `bytes` - A in-memory WASM bytes. They may be WAT text if the configuration turns [CommonConfigOptions::wat](crate::config::CommonConfigOptions::wat) on.
    ///
    /// * `filename` - The filename of the generated shared library file.
    ///
    /// * `out_dir` - The target directory to save the generated shared library file.
    ///
    /// # Error
    ///
    /// If fail to compile, then an error is returned.
    pub fn compile_from_bytes(
        &self,
        bytes: impl AsRef<[u8]>,
        filename: impl AsRef<str>,
        out_dir: impl AsRef<Path>,
    ) -> WasmEdgeResult<PathBuf> {
        #[cfg(target_os = "linux")]
        let extension = "so";
        #[cfg(target_os = "macos")]
        let extension = "dylib";
        #[cfg(target_os = "windows")]
        let extension = "dll";
        let aot_file = out_dir
            .as_ref()
            .join(format!("{}.{}", filename.as_ref(), extension));
        self.inner.compile_from_bytes(bytes, &aot_file)?;

        Ok(aot_file)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        config::{CommonConfigOptions, CompilerConfigOptions, ConfigBuilder},
        params,
        vm::SyncInst,
        wat2wasm, CompilerOutputFormat, Module, RunMode, Store, Vm, WasmVal,
    };
    use std::collections::HashMap;

    #[test]
    fn test_compiler_native_output() -> Result<(), Box<dyn std::error::Error>> {
        // WasmEdge loads a shared library only in the AOT run mode
        let config = ConfigBuilder::new(CommonConfigOptions::default().run_mode(RunMode::Aot))
            .with_compiler_config(
                CompilerConfigOptions::new().out_format(CompilerOutputFormat::Native),
            )
            .build()?;
        let compiler = Compiler::new(Some(&config))?;
        let wat = "examples/wasmedge-sys/data/fibonacci.wat";
        let text = std::fs::read(wat)?;
        let wasm = wat2wasm(&text)?;
        let dir = tempfile::tempdir()?;

        for (name, library) in [
            ("file", compiler.compile_from_file(wat, "file", dir.path())?),
            (
                "bytes",
                compiler.compile_from_bytes(wasm, "bytes", dir.path())?,
            ),
        ] {
            let file_name = format!("{name}{}", std::env::consts::DLL_SUFFIX);
            assert_eq!(library, dir.path().join(file_name));
            assert_ne!(std::fs::read(&library)?[..4], *b"\0asm");

            let store = Store::<dyn SyncInst>::new(Some(&config), HashMap::new())?;
            let mut vm = Vm::new(store);
            vm.register_module(None, Module::from_file(Some(&config), library)?)?;
            assert_eq!(vm.run_func(None, "fib", params!(5))?[0].to_i32(), 8);
        }

        Ok(())
    }
}
