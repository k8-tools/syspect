//! Module utilitaires pour syspect
//! 
//! Ce module fournit des fonctions communes utilisées par tous les autres modules.

pub mod errors;
pub mod config;
pub mod helpers;

pub use helpers::format_uptime;
pub use helpers::format_process_state;

use std::time::{Duration, Instant};

/// Formate une durée en format lisible (ex: "2.5s", "150ms")
pub fn format_duration(duration: Duration) -> String {
    let secs = duration.as_secs_f64();
    if secs >= 1.0 {
        format!("{:.1}s", secs)
    } else {
        format!("{}ms", duration.as_millis())
    }
}

/// Formate une taille en bytes en format lisible (KB, MB, GB, TB)
pub fn format_bytes(bytes: u64) -> String {
    const UNITS: &[&str] = &["B", "KB", "MB", "GB", "TB", "PB"];
    
    if bytes == 0 {
        return "0 B".to_string();
    }
    
    let exp = (bytes as f64).log(1024.0).min(UNITS.len() as f64 - 1.0) as usize;
    let value = bytes as f64 / 1024f64.powi(exp as i32);
    
    if exp == 0 {
        format!("{} {}", bytes, UNITS[0])
    } else {
        format!("{:.2} {}", value, UNITS[exp])
    }
}

/// Formate un pourcentage avec une barre de progression ASCII
pub fn format_percentage_bar(percentage: f32, width: usize) -> String {
    let filled = ((percentage / 100.0) * width as f32) as usize;
    let filled = filled.min(width);
    let empty = width - filled;
    
    let bar = "█".repeat(filled) + &"░".repeat(empty);
    format!("{} {:5.1}%", bar, percentage)
}

/// Récupère le timestamp actuel formaté
pub fn current_timestamp() -> String {
    use chrono::Local;
    Local::now().format("%Y-%m-%d %H:%M:%S").to_string()
}

/// Structure pour mesurer le temps d'exécution
pub struct Timer {
    start: Instant,
    name: String,
}

impl Timer {
    pub fn new(name: impl Into<String>) -> Self {
        Self {
            start: Instant::now(),
            name: name.into(),
        }
    }
    
    pub fn elapsed(&self) -> Duration {
        self.start.elapsed()
    }
}

impl Drop for Timer {
    fn drop(&mut self) {
        tracing::debug!("{} took {}", self.name, format_duration(self.elapsed()));
    }
}

/// Vérifie si l'application tourne avec les privilèges root/admin
pub fn is_running_as_root() -> bool {
    #[cfg(unix)]
    {
        unsafe { libc::geteuid() == 0 }
    }
    #[cfg(windows)]
    {
        // Sur Windows, vérifier si le processus a des privilèges élevés
        false // Simplifié pour l'exemple
    }
    #[cfg(not(any(unix, windows)))]
    {
        false
    }
}
