//! Module d'export pour syspect
//! 
//! Fournit des fonctionnalités pour exporter les métriques
//! dans différents formats (JSON, CSV, etc.).

pub mod json;
pub mod csv;
pub mod report;

use crate::collectors::{
    cpu::CpuMetrics,
    memory::MemoryMetrics,
    disk::DiskMetrics,
    network::NetworkMetrics,
    process::ProcessesMetrics,
};
use serde::{Deserialize, Serialize};
use std::path::Path;

/// Format d'export supporté
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ExportFormat {
    Json,
    Csv,
    Table,
    Html,
}

impl std::str::FromStr for ExportFormat {
    type Err = String;
    
    fn from_str(s: &str) -> std::result::Result<Self, Self::Err> {
        match s.to_lowercase().as_str() {
            "json" => Ok(ExportFormat::Json),
            "csv" => Ok(ExportFormat::Csv),
            "table" => Ok(ExportFormat::Table),
            "html" => Ok(ExportFormat::Html),
            _ => Err(format!("Format non supporté: {}", s)),
        }
    }
}

impl std::fmt::Display for ExportFormat {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            ExportFormat::Json => write!(f, "json"),
            ExportFormat::Csv => write!(f, "csv"),
            ExportFormat::Table => write!(f, "table"),
            ExportFormat::Html => write!(f, "html"),
        }
    }
}

/// Données complètes du système pour export
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SystemSnapshot {
    /// Timestamp de la capture
    pub timestamp: String,
    
    /// Informations système
    pub hostname: String,
    pub platform: String,
    pub uptime_seconds: u64,
    
    /// Métriques CPU
    pub cpu: CpuMetrics,
    
    /// Métriques mémoire
    pub memory: MemoryMetrics,
    
    /// Métriques disque
    pub disk: DiskMetrics,
    
    /// Métriques réseau
    pub network: NetworkMetrics,
    
    /// Métriques processus
    pub processes: ProcessesMetrics,
}

impl SystemSnapshot {
    /// Crée un snapshot complet du système
    pub fn capture() -> crate::utils::errors::Result<Self> {
        use crate::collectors::{SystemCollector, cpu::CpuCollector, memory::MemoryCollector, 
                               disk::DiskCollector, network::NetworkCollector, process::ProcessCollector};
        
        let system_collector = SystemCollector::new();
        let _sysinfo_system = sysinfo::System::new_all();
        
        let cpu_collector = CpuCollector::new(system_collector.clone());
        let memory_collector = MemoryCollector::new(system_collector.clone());
        let disk_collector = DiskCollector::new(system_collector.clone());
        let network_collector = NetworkCollector::new(system_collector.clone());
        let process_collector = ProcessCollector::new(system_collector);
        
        Ok(Self {
            timestamp: crate::utils::current_timestamp(),
            hostname: sysinfo::System::host_name().unwrap_or_else(|| "unknown".to_string()),
            platform: format!("{} {}", 
                sysinfo::System::name().unwrap_or_default(),
                sysinfo::System::os_version().unwrap_or_default()
            ),
            uptime_seconds: sysinfo::System::uptime(),
            cpu: cpu_collector.collect()?,
            memory: memory_collector.collect()?,
            disk: disk_collector.collect()?,
            network: network_collector.collect()?,
            processes: process_collector.collect()?,
        })
    }
}

/// Trait pour les exporteurs
pub trait Exporter {
    /// Exporte les données vers un fichier
    fn export_to_file(&self, snapshot: &SystemSnapshot, path: &Path) -> crate::utils::errors::Result<()>;
    
    /// Exporte les données vers une chaîne
    fn export_to_string(&self, snapshot: &SystemSnapshot) -> crate::utils::errors::Result<String>;
    
    /// Retourne le format MIME
    fn mime_type(&self) -> &'static str;
    
    /// Retourne l'extension de fichier
    fn file_extension(&self) -> &'static str;
}

/// Exporte un snapshot dans le format spécifié
pub fn export_snapshot(
    snapshot: &SystemSnapshot,
    format: ExportFormat,
    path: Option<&Path>,
) -> crate::utils::errors::Result<String> {
    match format {
        ExportFormat::Json => {
            let exporter = json::JsonExporter;
            if let Some(p) = path {
                exporter.export_to_file(snapshot, p)?;
            }
            exporter.export_to_string(snapshot)
        }
        ExportFormat::Csv => {
            let exporter = csv::CsvExporter;
            if let Some(p) = path {
                exporter.export_to_file(snapshot, p)?;
            }
            exporter.export_to_string(snapshot)
        }
        ExportFormat::Table => {
            let exporter = report::TableExporter;
            if let Some(p) = path {
                exporter.export_to_file(snapshot, p)?;
            }
            exporter.export_to_string(snapshot)
        }
        ExportFormat::Html => {
            // Pourrait implémenter un exporteur HTML
            Err(crate::utils::errors::SyspectError::ExportError(
                "Format HTML non encore implémenté".to_string()
            ))
        }
    }
}
