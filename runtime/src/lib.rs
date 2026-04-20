pub mod gc;
pub mod scheduler;
pub mod vm;
pub mod value;

pub use vm::Vm;

/// Runtime configuration.
#[derive(Debug, Clone)]
pub struct RuntimeConfig {
    /// Initial GC heap size in bytes.
    pub gc_initial_heap: usize,
    /// Max GC heap before triggering collection.
    pub gc_max_heap: usize,
    /// Number of OS threads for the async scheduler.
    pub worker_threads: usize,
    /// Enable GC (false = systems mode, use linear types only).
    pub enable_gc: bool,
}

impl Default for RuntimeConfig {
    fn default() -> Self {
        Self {
            gc_initial_heap: 8 * 1024 * 1024,    // 8 MiB
            gc_max_heap: 256 * 1024 * 1024,       // 256 MiB
            worker_threads: num_cpus(),
            enable_gc: true,
        }
    }
}

fn num_cpus() -> usize {
    std::thread::available_parallelism().map_or(1, |n| n.get())
}
