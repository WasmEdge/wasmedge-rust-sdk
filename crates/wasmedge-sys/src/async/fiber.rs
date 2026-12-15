//! Defines data structure for WasmEdge async mechanism.

use crate::WasmEdgeResult;
use fiber_for_wasmedge::{Fiber, FiberStack, Suspend};
use std::{
    future::Future,
    pin::Pin,
    ptr,
    task::{Context, Poll},
};
use wasmedge_types::error::WasmEdgeError;

/// The native stack that WasmEdge gives compiled code when the stack size limit is 0.
const DEFAULT_COMPILED_STACK: u64 = 512 << 10;

/// The part of a fiber stack past the stack size limit, for the frames of the call itself and of
/// the host functions that the compiled code calls: with the default limit, a fiber stack is 2 MiB.
const FIBER_STACK_MARGIN: u64 = (2 << 20) - DEFAULT_COMPILED_STACK;

/// Allocates the stack of a fiber that runs a call under the given stack size limit.
///
/// WasmEdge stops compiled code that goes deeper than the limit, counted from where the call
/// enters the stack, and on the stack of a thread, also at the bottom of that stack. It does not
/// know the bottom of a fiber stack, so the fiber stack has to hold the whole limit: compiled code
/// that ran off its end would crash the process.
///
/// # Error
///
/// If no stack holds the limit, as with `u64::MAX`, which removes it, or the stack cannot be
/// allocated, then an error is returned.
pub(crate) fn fiber_stack(max_stack_size: u64) -> WasmEdgeResult<FiberStack> {
    let limit = match max_stack_size {
        0 => DEFAULT_COMPILED_STACK,
        limit => limit,
    };
    limit
        .checked_add(FIBER_STACK_MARGIN)
        .and_then(|size| usize::try_from(size).ok())
        .and_then(|size| FiberStack::new(size).ok())
        .ok_or_else(|| {
            Box::new(WasmEdgeError::Operation(format!(
                "cannot allocate a stack for an async call under the stack size limit of \
                 {max_stack_size} bytes"
            )))
        })
}

/// Defines a FiberFuture.
pub(crate) struct FiberFuture<'a> {
    fiber: Fiber<'a, Result<(), ()>, (), Result<(), ()>>,
    current_suspend: *mut *const Suspend<Result<(), ()>, (), Result<(), ()>>,
    current_poll_cx: *mut *mut Context<'static>,
}
impl<'a> FiberFuture<'a> {
    /// Create a fiber to execute the given function.
    ///
    /// # Arguments
    ///
    /// * `async_state` - Used to store asynchronous state at run time.
    ///
    /// * `stack` - The stack of the fiber, from [fiber_stack].
    ///
    /// * `func` - The function to execute.
    ///
    /// # Error
    ///
    /// If fail to create the fiber or the fiber fail to resume, then an error is returned.
    pub(crate) async fn on_fiber<R>(
        async_state: &AsyncState,
        stack: FiberStack,
        func: impl FnOnce() -> R + Send,
    ) -> Result<R, ()> {
        let mut slot = None;
        let future = {
            let current_poll_cx = async_state.current_poll_cx.get();
            let current_suspend = async_state.current_suspend.get();

            let slot = &mut slot;
            let fiber = Fiber::new(stack, move |keep_going, suspend| {
                keep_going?;

                unsafe {
                    let _reset = Reset(current_suspend, *current_suspend);
                    *current_suspend = suspend;
                    *slot = Some(func());
                    Ok(())
                }
            })
            .map_err(|_e| ())?;

            FiberFuture {
                fiber,
                current_suspend,
                current_poll_cx,
            }
        };
        future.await?;

        Ok(slot.unwrap())
    }

    /// This is a helper function to call `resume` on the underlying
    /// fiber while correctly managing thread-local data.
    fn resume(&mut self, val: Result<(), ()>) -> Result<Result<(), ()>, ()> {
        let async_cx = AsyncCx {
            current_suspend: self.current_suspend,
            current_poll_cx: self.current_poll_cx,
        };
        ASYNC_CX.set(&async_cx, || self.fiber.resume(val))
    }
}
impl Future for FiberFuture<'_> {
    type Output = Result<(), ()>;
    fn poll(mut self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Self::Output> {
        unsafe {
            let _reset = Reset(self.current_poll_cx, *self.current_poll_cx);
            *self.current_poll_cx =
                std::mem::transmute::<&mut Context<'_>, *mut Context<'static>>(cx);

            match self.resume(Ok(())) {
                Ok(ret) => Poll::Ready(ret),
                Err(_) => Poll::Pending,
            }
        }
    }
}
unsafe impl Send for FiberFuture<'_> {}
unsafe impl Sync for FiberFuture<'_> {}

type FiberSuspend = Suspend<Result<(), ()>, (), Result<(), ()>>;

impl Drop for FiberFuture<'_> {
    fn drop(&mut self) {
        if !self.fiber.done() {
            let result = self.resume(Err(()));
            // This resumption with an error should always complete the
            // fiber. While it's technically possible for host code to catch
            // the trap and re-resume, we'd ideally like to signal that to
            // callers that they shouldn't be doing that.
            debug_assert!(result.is_ok());
        }
    }
}

/// Defines a TimeoutFiberFuture.
///
/// Not available on musl targets because it depends on signal-based timeout
/// mechanisms (sigsetjmp/siglongjmp, timer_create) that are gated behind
/// `not(target_env = "musl")` in the executor module.
#[cfg(not(target_env = "musl"))]
pub(crate) struct TimeoutFiberFuture<'a> {
    fiber: Fiber<'a, Result<(), ()>, (), Result<(), ()>>,
    current_suspend: *mut *const Suspend<Result<(), ()>, (), Result<(), ()>>,
    current_poll_cx: *mut *mut Context<'static>,
    deadline: std::time::SystemTime,
}

#[cfg(not(target_env = "musl"))]
impl<'a> TimeoutFiberFuture<'a> {
    /// Create a fiber to execute the given function.
    ///
    /// # Arguments
    ///
    /// * `async_state` - Used to store asynchronous state at run time.
    ///
    /// * `stack` - The stack of the fiber, from [fiber_stack].
    ///
    /// * `func` - The function to execute.
    ///
    /// * `deadline` - The deadline the function to be run.
    ///
    /// # Error
    ///
    /// If fail to create the fiber or the fiber fail to resume, then an error is returned.
    pub(crate) async fn on_fiber<R>(
        async_state: &AsyncState,
        stack: FiberStack,
        func: impl FnOnce() -> R + Send,
        deadline: std::time::SystemTime,
    ) -> Result<R, ()> {
        let mut slot = None;

        let future = {
            let current_poll_cx = async_state.current_poll_cx.get();
            let current_suspend = async_state.current_suspend.get();

            let slot = &mut slot;
            let fiber = Fiber::new(stack, move |keep_going, suspend| {
                keep_going?;

                unsafe {
                    let _reset = Reset(current_suspend, *current_suspend);
                    *current_suspend = suspend;
                    *slot = Some(func());
                    Ok(())
                }
            })
            .map_err(|_e| ())?;

            TimeoutFiberFuture {
                fiber,
                current_suspend,
                current_poll_cx,
                deadline,
            }
        };

        future.await?;

        Ok(slot.unwrap())
    }
}

#[cfg(not(target_env = "musl"))]
impl Future for TimeoutFiberFuture<'_> {
    type Output = Result<(), ()>;
    fn poll(mut self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Self::Output> {
        unsafe {
            crate::executor::init_signal_listen();

            let _reset = Reset(self.current_poll_cx, *self.current_poll_cx);
            *self.current_poll_cx =
                std::mem::transmute::<&mut Context<'_>, *mut Context<'static>>(cx);
            let async_cx = AsyncCx {
                current_suspend: self.current_suspend,
                current_poll_cx: self.current_poll_cx,
            };

            ASYNC_CX.set(&async_cx, || {
                let timeout = match self.deadline.duration_since(std::time::SystemTime::now()) {
                    Ok(timeout) => timeout.max(std::time::Duration::from_millis(100)),
                    Err(_) => return Poll::Ready(Err(())),
                };

                let mut self_thread = libc::pthread_self();
                let mut timerid: libc::timer_t = std::mem::zeroed();
                let mut sev: libc::sigevent = std::mem::zeroed();
                sev.sigev_notify = libc::SIGEV_SIGNAL;
                sev.sigev_signo = crate::executor::timeout_signo();
                sev.sigev_value.sival_ptr = &mut self_thread as *mut _ as *mut libc::c_void;

                if libc::timer_create(libc::CLOCK_REALTIME, &mut sev, &mut timerid) < 0 {
                    return Poll::Ready(Err(()));
                }

                let mut value: libc::itimerspec = std::mem::zeroed();
                value.it_value.tv_sec = timeout.as_secs() as _;
                value.it_value.tv_nsec = timeout.subsec_nanos() as _;
                if libc::timer_settime(timerid, 0, &value, std::ptr::null_mut()) < 0 {
                    libc::timer_delete(timerid);
                    return Poll::Ready(Err(()));
                }

                let mut env: setjmp::sigjmp_buf = std::mem::zeroed();
                let jmp_state = crate::executor::JmpState {
                    sigjmp_buf: &mut env,
                };

                crate::executor::JMP_BUF.set(&jmp_state, || {
                    if setjmp::sigsetjmp(&mut env, 1) == 0 {
                        let r = match self.as_ref().fiber.resume(Ok(())) {
                            Ok(ret) => Poll::Ready(ret),
                            Err(_) => Poll::Pending,
                        };
                        libc::timer_delete(timerid);
                        r
                    } else {
                        libc::timer_delete(timerid);
                        Poll::Ready(Err(()))
                    }
                })
            })
        }
    }
}
#[cfg(not(target_env = "musl"))]
unsafe impl Send for TimeoutFiberFuture<'_> {}
#[cfg(not(target_env = "musl"))]
unsafe impl Sync for TimeoutFiberFuture<'_> {}

#[cfg(not(target_env = "musl"))]
impl Drop for TimeoutFiberFuture<'_> {
    fn drop(&mut self) {
        if !self.fiber.done() {
            let async_cx = AsyncCx {
                current_suspend: self.current_suspend,
                current_poll_cx: self.current_poll_cx,
            };
            let result = ASYNC_CX.set(&async_cx, || self.fiber.resume(Err(())));
            // This resumption with an error should always complete the
            // fiber. While it's technically possible for host code to catch
            // the trap and re-resume, we'd ideally like to signal that to
            // callers that they shouldn't be doing that.
            debug_assert!(result.is_ok());
        }
    }
}

scoped_tls::scoped_thread_local!(static ASYNC_CX: AsyncCx);

/// Defines a async state that contains the pointer to current poll context and current suspend.
#[derive(Debug)]
pub struct AsyncState {
    current_suspend: std::cell::UnsafeCell<*const FiberSuspend>,
    current_poll_cx: std::cell::UnsafeCell<*mut Context<'static>>,
}
impl Default for AsyncState {
    fn default() -> Self {
        Self::new()
    }
}
impl AsyncState {
    /// Creates a new async state.
    pub fn new() -> Self {
        AsyncState {
            current_suspend: std::cell::UnsafeCell::new(std::ptr::null()),
            current_poll_cx: std::cell::UnsafeCell::new(std::ptr::null_mut()),
        }
    }

    /// Returns an async execution context.
    ///
    /// If the pointer of poll context is null, then None is returned.
    pub fn async_cx(&self) -> Option<AsyncCx> {
        let poll_cx_box_ptr = self.current_poll_cx.get();
        if poll_cx_box_ptr.is_null() {
            return None;
        }
        let poll_cx_inner_ptr = unsafe { *poll_cx_box_ptr };
        if poll_cx_inner_ptr.is_null() {
            return None;
        }

        Some(AsyncCx {
            current_suspend: self.current_suspend.get(),
            current_poll_cx: poll_cx_box_ptr,
        })
    }
}
unsafe impl Send for AsyncState {}
unsafe impl Sync for AsyncState {}

/// Defines an async execution context.
#[derive(Debug, Clone, Copy)]
pub struct AsyncCx {
    current_suspend: *mut *const Suspend<Result<(), ()>, (), Result<(), ()>>,
    current_poll_cx: *mut *mut Context<'static>,
}
impl Default for AsyncCx {
    fn default() -> Self {
        Self::new()
    }
}
impl AsyncCx {
    /// Creates a new async execution context.
    pub fn new() -> Self {
        ASYNC_CX.with(|async_cx| *async_cx)
    }

    /// Runs a future to completion.
    ///
    /// # Arguments
    ///
    /// * `future` - The future to run.
    ///
    /// # Error
    ///
    /// If fail to run, then an error is returned.
    pub(crate) unsafe fn block_on<U>(
        &self,
        mut future: Pin<&mut (dyn Future<Output = U> + Send)>,
    ) -> Result<U, ()> {
        let suspend = *self.current_suspend;
        let _reset = Reset(self.current_suspend, suspend);
        *self.current_suspend = ptr::null();
        assert!(!suspend.is_null());

        loop {
            let future_result = {
                let poll_cx = *self.current_poll_cx;
                let _reset = Reset(self.current_poll_cx, poll_cx);
                *self.current_poll_cx = ptr::null_mut();
                assert!(!poll_cx.is_null());
                future.as_mut().poll(&mut *poll_cx)
            };

            match future_result {
                Poll::Ready(t) => break Ok(t),
                Poll::Pending => {}
            }
            let res = (*suspend).suspend(());
            res?;
        }
    }
}

struct Reset<T: Copy>(*mut T, T);
impl<T: Copy> Drop for Reset<T> {
    fn drop(&mut self) {
        unsafe {
            *self.0 = self.1;
        }
    }
}

#[cfg(all(test, feature = "aot"))]
mod tests {
    use super::*;
    use crate::{AsInstance, Compiler, Config, Executor, Loader, Store, Validator, WasmValue};
    use wasmedge_types::{
        error::{CoreError, CoreExecutionError},
        wat2wasm, RunMode,
    };

    /// Runs, in an async call under the given stack size limit, AOT-compiled code that recurses
    /// deeper than any stack holds.
    async fn recurse_in_an_async_call(max_stack_size: u64) -> WasmEdgeResult<Vec<WasmValue>> {
        let wasm = wat2wasm(
            br#"
            (module
              (func $f (export "f") (param i32) (result i32)
                (if (result i32) (i32.eqz (local.get 0))
                  (then (i32.const 0))
                  (else (i32.add (call $f (i32.sub (local.get 0) (i32.const 1)))
                                 (i32.const 1))))))
            "#,
        )
        .unwrap();
        let mut config = Config::create()?;
        // only the AOT run mode runs the compiled code, which recurses on the native stack
        config.set_run_mode(RunMode::Aot);
        config.set_max_stack_size(max_stack_size);
        let path = std::env::temp_dir().join(format!(
            "wasmedge-sys-fiber-{}-{max_stack_size}.wasm",
            std::process::id()
        ));
        Compiler::create(Some(&config))?.compile_from_bytes(&wasm, &path)?;
        let module = Loader::create(Some(&config))?.from_file(&path);
        std::fs::remove_file(&path).unwrap();
        let module = module?;
        Validator::create(Some(&config))?.validate(&module)?;

        let mut executor = Executor::create(Some(&config), None)?;
        let mut store = Store::create()?;
        let mut instance = executor.register_active_module(&mut store, &module)?;
        let mut f = instance.get_func_mut("f")?;
        executor
            .call_func_async(&AsyncState::new(), &mut f, [WasmValue::from_i32(i32::MAX)])
            .await
    }

    #[tokio::test]
    async fn test_fiber_stack_holds_the_stack_size_limit() {
        // far past the 2 MiB fiber stack of the default limit
        let result = recurse_in_an_async_call(64 << 20).await;
        assert_eq!(
            result.unwrap_err(),
            Box::new(WasmEdgeError::Core(CoreError::Execution(
                CoreExecutionError::CallStackExhausted
            )))
        );
    }

    #[tokio::test]
    async fn test_fiber_stack_without_a_stack_size_limit() {
        // no fiber stack is unlimited, so the call fails instead of running off the end of it
        let result = recurse_in_an_async_call(u64::MAX).await;
        assert!(matches!(*result.unwrap_err(), WasmEdgeError::Operation(_)));
    }
}
