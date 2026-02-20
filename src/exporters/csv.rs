//! Exporteur CSV pour syspect
//! 
//! Fournit des fonctionnalités pour exporter les métriques au format CSV.

use super::{Exporter, SystemSnapshot};
use crate::utils::errors::{Result, SyspectError};
use csv::Writer;
use std::fs::File;
use std::io::Write;
use std::path::Path;

/// Exporteur CSV
pub struct CsvExporter;

impl CsvExporter {
    /// Crée un nouvel exporteur CSV
    pub fn new() -> Self {
        Self
    }
    
    /// Exporte les processus en CSV
    pub fn export_processes<W: Write>(
        &self,
        snapshot: &SystemSnapshot,
        writer: W,
    ) -> Result<()> {
        let mut csv_writer = Writer::from_writer(writer);
        
        // En-têtes
        csv_writer.write_record(&[
            "PID", "Name", "Command", "CPU%", "Memory%", "MemoryBytes",
            "User", "Status", "RuntimeSeconds", "ParentPID", "Threads",
        ]).map_err(|e| SyspectError::CsvError(e))?;
        
        // Données
        for proc in &snapshot.processes.processes {
            csv_writer.write_record(&[
                proc.pid.to_string(),
                proc.name.clone(),
                proc.command.clone(),
                format!("{:.2}", proc.cpu_usage),
                format!("{:.2}", proc.memory_percent),
                proc.memory_bytes.to_string(),
                proc.user.clone(),
                proc.status.to_string(),
                proc.runtime_seconds.to_string(),
                proc.parent_pid.map(|p| p.to_string()).unwrap_or_default(),
                proc.threads.to_string(),
            ]).map_err(|e| SyspectError::CsvError(e))?;
        }
        
        csv_writer.flush().map_err(|e| SyspectError::CsvError(e.into()))?;
        Ok(())
    }
    
    /// Exporte les disques en CSV
    pub fn export_disks<W: Write>(
        &self,
        snapshot: &SystemSnapshot,
        writer: W,
    ) -> Result<()> {
        let mut csv_writer = Writer::from_writer(writer);
        
        // En-têtes
        csv_writer.write_record(&[
            "Name", "MountPoint", "FileSystem", "Type",
            "TotalBytes", "UsedBytes", "AvailableBytes",
            "UsagePercent", "IsSystem", "IsRemovable",
        ]).map_err(|e| SyspectError::CsvError(e))?;
        
        // Données
        for disk in &snapshot.disk.disks {
            csv_writer.write_record(&[
                disk.name.clone(),
                disk.mount_point.clone(),
                disk.file_system.clone(),
                disk.disk_type.to_string(),
                disk.total_space.to_string(),
                disk.used_space.to_string(),
                disk.available_space.to_string(),
                format!("{:.2}", disk.usage_percent),
                disk.is_system_disk.to_string(),
                disk.is_removable.to_string(),
            ]).map_err(|e| SyspectError::CsvError(e))?;
        }
        
        csv_writer.flush().map_err(|e| SyspectError::CsvError(e.into()))?;
        Ok(())
    }
    
    /// Exporte les interfaces réseau en CSV
    pub fn export_network<W: Write>(
        &self,
        snapshot: &SystemSnapshot,
        writer: W,
    ) -> Result<()> {
        let mut csv_writer = Writer::from_writer(writer);
        
        // En-têtes
        csv_writer.write_record(&[
            "Name", "MacAddress", "TotalReceived", "TotalTransmitted",
            "ReceivedPerSec", "TransmittedPerSec", "IsUp",
        ]).map_err(|e| SyspectError::CsvError(e))?;
        
        // Données
        for iface in &snapshot.network.interfaces {
            csv_writer.write_record(&[
                iface.name.clone(),
                iface.mac_address.clone(),
                iface.total_received.to_string(),
                iface.total_transmitted.to_string(),
                iface.received_per_sec.to_string(),
                iface.transmitted_per_sec.to_string(),
                iface.is_up.to_string(),
            ]).map_err(|e| SyspectError::CsvError(e))?;
        }
        
        csv_writer.flush().map_err(|e| SyspectError::CsvError(e.into()))?;
        Ok(())
    }
    
    /// Exporte un résumé système en CSV
    pub fn export_summary<W: Write>(
        &self,
        snapshot: &SystemSnapshot,
        writer: W,
    ) -> Result<()> {
        let mut csv_writer = Writer::from_writer(writer);
        
        // En-têtes
        csv_writer.write_record(&[
            "Timestamp", "Hostname", "Platform", "Uptime",
            "CpuUsage", "CpuCores", "MemoryUsage", "MemoryTotal", "MemoryUsed",
            "DiskUsage", "DiskTotal", "DiskUsed",
            "NetworkReceived", "NetworkTransmitted",
            "ProcessCount", "RunningProcesses",
        ]).map_err(|e| SyspectError::CsvError(e))?;
        
        // Données
        csv_writer.write_record(&[
            snapshot.timestamp.clone(),
            snapshot.hostname.clone(),
            snapshot.platform.clone(),
            snapshot.uptime_seconds.to_string(),
            format!("{:.2}", snapshot.cpu.global_usage),
            snapshot.cpu.logical_cores.to_string(),
            format!("{:.2}", snapshot.memory.usage_percent),
            snapshot.memory.total.to_string(),
            snapshot.memory.used.to_string(),
            format!("{:.2}", snapshot.disk.global_usage_percent),
            snapshot.disk.total_space.to_string(),
            snapshot.disk.used_space.to_string(),
            snapshot.network.total_received.to_string(),
            snapshot.network.total_transmitted.to_string(),
            snapshot.processes.total_count.to_string(),
            snapshot.processes.running_count.to_string(),
        ]).map_err(|e| SyspectError::CsvError(e))?;
        
        csv_writer.flush().map_err(|e| SyspectError::CsvError(e.into()))?;
        Ok(())
    }
}

impl Default for CsvExporter {
    fn default() -> Self {
        Self::new()
    }
}

impl Exporter for CsvExporter {
    fn export_to_file(&self, snapshot: &SystemSnapshot, path: &Path) -> Result<()> {
        let file = File::create(path)
            .map_err(|e| SyspectError::SystemError(e))?;
        
        // Exporte un résumé par défaut
        self.export_summary(snapshot, file)
    }
    
    fn export_to_string(&self, snapshot: &SystemSnapshot) -> Result<String> {
        let mut writer = Vec::new();
        self.export_summary(snapshot, &mut writer)?;
        String::from_utf8(writer)
            .map_err(|e| SyspectError::ExportError(format!("Erreur UTF-8: {}", e)))
    }
    
    fn mime_type(&self) -> &'static str {
        "text/csv"
    }
    
    fn file_extension(&self) -> &'static str {
        "csv"
    }
}

/// Exporte plusieurs sections dans des fichiers CSV séparés
pub fn export_multi_csv(
    snapshot: &SystemSnapshot,
    base_path: &Path,
    base_name: &str,
) -> Result<Vec<std::path::PathBuf>> {
    use std::path::PathBuf;
    
    let exporter = CsvExporter::new();
    let mut files = Vec::new();
    
    // Processus
    let processes_path = base_path.join(format!("{}_processes.csv", base_name));
    let file = File::create(&processes_path)
        .map_err(|e| SyspectError::SystemError(e))?;
    exporter.export_processes(snapshot, file)?;
    files.push(processes_path);
    
    // Disques
    let disks_path = base_path.join(format!("{}_disks.csv", base_name));
    let file = File::create(&disks_path)
        .map_err(|e| SyspectError::SystemError(e))?;
    exporter.export_disks(snapshot, file)?;
    files.push(disks_path);
    
    // Réseau
    let network_path = base_path.join(format!("{}_network.csv", base_name));
    let file = File::create(&network_path)
        .map_err(|e| SyspectError::SystemError(e))?;
    exporter.export_network(snapshot, file)?;
    files.push(network_path);
    
    // Résumé
    let summary_path = base_path.join(format!("{}_summary.csv", base_name));
    let file = File::create(&summary_path)
        .map_err(|e| SyspectError::SystemError(e))?;
    exporter.export_summary(snapshot, file)?;
    files.push(summary_path);
    
    Ok(files)
}
