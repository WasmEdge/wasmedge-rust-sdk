//! Defines WasmEdge Statistics struct.

use crate::{ffi, WasmEdgeResult};
use std::sync::Arc;
use wasmedge_types::error::WasmEdgeError;

#[derive(Debug, Clone)]
/// Struct of WasmEdge Statistics.
pub struct Statistics {
    pub(crate) inner: Arc<InnerStat>,
}
impl Statistics {
    /// Creates a new [Statistics].
    ///
    /// # Error
    ///
    /// If fail to create a [Statistics], then an error is returned.
    pub fn create() -> WasmEdgeResult<Self> {
        let ctx = unsafe { ffi::WasmEdge_StatisticsCreate() };
        match ctx.is_null() {
            true => Err(Box::new(WasmEdgeError::StatisticsCreate)),
            false => Ok(Statistics {
                inner: Arc::new(InnerStat(ctx)),
            }),
        }
    }

    /// Returns the instruction count in execution.
    pub fn instr_count(&self) -> u64 {
        unsafe { ffi::WasmEdge_StatisticsGetInstrCount(self.inner.0) }
    }

    /// Returns the instruction count per second in execution.
    ///
    /// # Notice
    ///
    /// For the following cases,
    /// * [Statistics] is not enabled, or
    /// * the total execution time is 0
    ///
    /// The instructions per second could be `NaN`, which represents `divided-by-zero`.
    /// Use the `is_nan` function of F64 to check the return value before use it,
    /// for example,
    ///
    /// ```
    /// use wasmedge_sys::Statistics;
    ///
    /// // create a Statistics instance
    /// let stat = Statistics::create().expect("fail to create a Statistics");
    ///
    /// // check instruction count per second
    /// assert!(stat.instr_per_sec().is_nan());
    /// ```
    pub fn instr_per_sec(&self) -> f64 {
        unsafe { ffi::WasmEdge_StatisticsGetInstrPerSecond(self.inner.0) }
    }

    /// Returns the total cost in execution.
    pub fn cost_in_total(&self) -> u64 {
        unsafe { ffi::WasmEdge_StatisticsGetTotalCost(self.inner.0) }
    }

    /// Sets the cost of instructions.
    ///
    /// The index in the table is the number that WasmEdge gives an instruction internally, in its
    /// `OpCode` enumeration. It can change between WasmEdge versions: 0.19.0 moved the SIMD and
    /// atomic instructions up by 4.
    ///
    /// An [executor](crate::Executor) with these statistics reads the table while it runs. Do not call this on another
    /// thread during a run.
    ///
    /// # Arguments
    ///
    /// * `cost_table` - The slice of cost table.
    pub fn set_cost_table(&mut self, cost_table: impl AsRef<[u64]>) {
        let cost_table = cost_table.as_ref();
        // The C API takes at most u32::MAX costs, and WasmEdge reads the cost of an instruction
        // at its opcode, below 65536, so the costs past that are never read.
        let len = u32::try_from(cost_table.len()).unwrap_or(u32::MAX);
        unsafe {
            ffi::WasmEdge_StatisticsSetCostTable(self.inner.0, cost_table.as_ptr() as *mut _, len)
        }
    }

    /// Sets the cost limit in execution.
    ///
    /// # Arguments
    ///
    /// * `limit` - The cost limit.
    pub fn set_cost_limit(&mut self, limit: u64) {
        unsafe { ffi::WasmEdge_StatisticsSetCostLimit(self.inner.0, limit) }
    }

    /// Clears the data in this statistics.
    pub fn clear(&mut self) {
        unsafe { ffi::WasmEdge_StatisticsClear(self.inner.0) }
    }

    /// Provides a raw pointer to the inner Statistics context.
    #[cfg(feature = "ffi")]
    #[cfg_attr(docsrs, doc(cfg(feature = "ffi")))]
    pub fn as_ptr(&self) -> *const ffi::WasmEdge_StatisticsContext {
        self.inner.0 as *const _
    }
}

#[derive(Debug)]
pub(crate) struct InnerStat(pub(crate) *mut ffi::WasmEdge_StatisticsContext);
impl Drop for InnerStat {
    fn drop(&mut self) {
        unsafe { ffi::WasmEdge_StatisticsDelete(self.0) }
    }
}
unsafe impl Send for InnerStat {}
unsafe impl Sync for InnerStat {}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{AsInstance, Config, Executor, Loader, Store, Validator};

    #[test]
    fn test_statistics_clone() {
        let stat = Statistics::create().unwrap();
        let clone = stat.clone();
        drop(stat);
        assert_eq!(clone.instr_count(), 0);
    }

    #[test]
    fn test_statistics_of_an_executor() -> Result<(), Box<dyn std::error::Error>> {
        let mut config = Config::create()?;
        config.count_instructions(true);
        let stat = Statistics::create()?;
        let mut executor = Executor::create(Some(&config), Some(stat.clone()))?;

        let wasm = wasmedge_types::wat2wasm(
            br#"(module (func (export "one") (result i32) (i32.const 1)))"#,
        )?;
        let module = Loader::create(None)?.from_bytes(wasm)?;
        Validator::create(None)?.validate(&module)?;
        let mut instance = executor.register_active_module(&mut Store::create()?, &module)?;
        let mut func = instance.get_func_mut("one")?;
        assert_eq!(executor.call_func(&mut func, [])?[0].to_i32(), 1);

        // `i32.const` and `end`
        drop(executor);
        assert_eq!(stat.instr_count(), 2);
        Ok(())
    }
}
