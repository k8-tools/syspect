//! syspect - Outil d'inspection et de monitoring système en temps réel
//! 
//! Une bibliothèque Rust pour la surveillance et l'analyse des performances système.
//! 
//! # Exemple d'utilisation
//! 
//! ```rust
//! use syspect::collectors::{SystemCollector, cpu::CpuCollector};
//! 
//! let collector = SystemCollector::new();
//! let cpu_collector = CpuCollector::new(collector);
//! let metrics = cpu_collector.collect().unwrap();
//! 
//! println!("CPU Usage: {:.1}%", metrics.global_usage);
//! ```

// Modules publics
pub mod collectors;
pub mod display;
pub mod alerts;
pub mod exporters;
pub mod watchers;
pub mod utils;
pub mod app;

// Ré-exports pour une utilisation facile
pub use collectors::SystemCollector;
pub use app::App;
pub use utils::config::Config;
pub use utils::errors::{SyspectError, Result};
