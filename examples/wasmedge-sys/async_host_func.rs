//! This example demonstrates how to create host functions and call them asynchronously.
//!
//! To run this example on Linux, use the following command:
//!
//! ```bash
//! cargo run --features async --example async_host_func
//! ```

#[cfg(all(feature = "async", target_os = "linux"))]
use wasmedge_sys::{
    r#async::{fiber::AsyncState, function::AsyncFunction, module::AsyncInstance},
    CallingFrame, Executor, FuncType, WasmValue,
};
#[cfg(all(feature = "async", target_os = "linux"))]
use wasmedge_types::error::CoreError;

#[cfg(all(feature = "async", target_os = "linux"))]
#[derive(Debug)]
struct Data<T, S> {
    _x: i32,
    _y: String,
    _v: Vec<T>,
    _s: Vec<S>,
}

#[cfg(all(feature = "async", target_os = "linux"))]
fn say_hello(
    data: &mut Data<i32, &'static str>,
    _inst: &mut AsyncInstance,
    _frame: &mut CallingFrame,
    _args: Vec<WasmValue>,
) -> Box<dyn std::future::Future<Output = Result<Vec<WasmValue>, CoreError>> + Send> {
    println!("Hello, world!");
    println!("host_data: {data:?}");

    Box::new(async move {
        tokio::time::sleep(std::time::Duration::from_secs(1)).await;
        // Wrap the future with a `Timeout` set to expire in 100 milliseconds.
        let res = tokio::time::timeout(std::time::Duration::from_millis(100), async {
            tokio::time::sleep(std::time::Duration::from_secs(1)).await;
        })
        .await;
        if res.is_err() {
            println!("did not receive value within 100 ms");
        }
        println!("Hello, world after sleep!");
        Ok(vec![])
    })
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    #[cfg(all(feature = "async", target_os = "linux"))]
    {
        let mut data: Data<i32, &str> = Data {
            _x: 12,
            _y: "hello".to_string(),
            _v: vec![1, 2, 3],
            _s: vec!["macos", "linux", "windows"],
        };

        // create a FuncType
        let func_ty = FuncType::new(vec![], vec![]);

        // create a host function, which borrows `data` for as long as it lives
        let mut async_host_func =
            AsyncFunction::create_async_func(&func_ty, say_hello, &mut data, 0)?;

        // run this function
        let mut executor = Executor::create(None, None)?;

        // create an async execution state
        let async_state = AsyncState::new();

        executor
            .call_func_async(&async_state, async_host_func.as_mut(), vec![])
            .await?;
    }

    Ok(())
}
