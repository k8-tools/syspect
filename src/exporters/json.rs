//! Exporteur JSON pour syspect
//! 
//! Fournit des fonctionnalités pour exporter les métriques au format JSON.

use super::{Exporter, SystemSnapshot};
use crate::utils::errors::{Result, SyspectError};
use serde_json;
use std::fs;
use std::path::Path;

/// Exporteur JSON
pub struct JsonExporter;

impl JsonExporter {
    /// Crée un nouvel exporteur JSON
    pub fn new() -> Self {
        Self
    }
    
    /// Exporte avec une indentation personnalisée
    pub fn export_pretty(&self, snapshot: &SystemSnapshot) -> Result<String> {
        serde_json::to_string_pretty(snapshot)
            .map_err(|e| SyspectError::SerializationError(e))
    }
    
    /// Exporte en format compact
    pub fn export_compact(&self, snapshot: &SystemSnapshot) -> Result<String> {
        serde_json::to_string(snapshot)
            .map_err(|e| SyspectError::SerializationError(e))
    }
}

impl Default for JsonExporter {
    fn default() -> Self {
        Self::new()
    }
}

impl Exporter for JsonExporter {
    fn export_to_file(&self, snapshot: &SystemSnapshot, path: &Path) -> Result<()> {
        let json = self.export_pretty(snapshot)?;
        
        fs::write(path, json)
            .map_err(|e| SyspectError::SystemError(e))?;
        
        Ok(())
    }
    
    fn export_to_string(&self, snapshot: &SystemSnapshot) -> Result<String> {
        self.export_pretty(snapshot)
    }
    
    fn mime_type(&self) -> &'static str {
        "application/json"
    }
    
    fn file_extension(&self) -> &'static str {
        "json"
    }
}

/// Exporte uniquement les métriques CPU en JSON
pub fn export_cpu_only(cpu: &crate::collectors::cpu::CpuMetrics) -> Result<String> {
    serde_json::to_string_pretty(cpu)
        .map_err(|e| SyspectError::SerializationError(e))
}

/// Exporte uniquement les processus en JSON
pub fn export_processes_only(processes: &crate::collectors::process::ProcessesMetrics) -> Result<String> {
    serde_json::to_string_pretty(processes)
        .map_err(|e| SyspectError::SerializationError(e))
}

/// Crée un fichier JSON avec timestamp
pub fn export_with_timestamp(snapshot: &SystemSnapshot, base_path: &Path) -> Result<PathBuf> {
    use std::path::PathBuf;
    
    let timestamp = chrono::Local::now().format("%Y%m%d_%H%M%S");
    let filename = format!("syspect_{}.json", timestamp);
    let path = base_path.join(filename);
    
    let exporter = JsonExporter::new();
    exporter.export_to_file(snapshot, &path)?;
    
    Ok(path)
}

use std::path::PathBuf;
