//! Import a Rust host function that suspends the guest on a Tokio timer.

#[cfg(target_os = "linux")]
#[tokio::main(flavor = "current_thread")]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    use std::{collections::HashMap, future::Future, time::Duration};
    use wasmedge_sdk::{
        error::CoreError,
        r#async::{import::ImportObjectBuilder, vm::Vm, AsyncInstance},
        wat2wasm, CallingFrame, Module, Store, WasmValue,
    };

    fn next_count(
        count: &mut i32,
        _instance: &mut AsyncInstance,
        _frame: &mut CallingFrame,
        _args: Vec<WasmValue>,
    ) -> Box<dyn Future<Output = Result<Vec<WasmValue>, CoreError>> + Send> {
        *count += 1;
        let value = *count;
        Box::new(async move {
            tokio::time::sleep(Duration::from_millis(10)).await;
            Ok(vec![WasmValue::from_i32(value)])
        })
    }

    let mut builder = ImportObjectBuilder::new("host", 0)?;
    builder.with_func::<(), i32>("next_count", next_count)?;
    let mut host = builder.build();
    let instances = HashMap::from([("host".to_owned(), &mut host)]);
    let mut vm = Vm::new(Store::new(None, instances)?);

    let wasm = wat2wasm(
        br#"(module
              (import "host" "next_count" (func $next (result i32)))
              (func (export "run") (result i32) call $next))"#,
    )?;
    vm.register_module(None, Module::from_bytes(None, wasm)?)?;
    for expected in 1..=2 {
        let result = vm.run_func(None, "run", []).await?;
        let count = result[0].to_i32();
        assert_eq!(count, expected);
        println!("guest received {count}");
    }
    Ok(())
}

#[cfg(not(target_os = "linux"))]
fn main() {
    eprintln!("This example requires Linux for async WasmEdge support.");
    std::process::exit(1);
}
