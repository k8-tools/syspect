//! Collecteur de métriques disque
//! 
//! Fournit des informations sur l'utilisation des disques et des partitions.

use super::{Collector, SystemCollector};
use crate::utils::errors::{Result, SyspectError};
use serde::{Deserialize, Serialize};
use sysinfo::Disks;

/// Métriques disque complètes
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DiskMetrics {
    /// Liste des disques
    pub disks: Vec<DiskInfo>,
    
    /// Utilisation totale (tous les disques)
    pub total_space: u64,
    pub used_space: u64,
    pub free_space: u64,
    pub global_usage_percent: f32,
}

/// Informations sur un disque spécifique
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DiskInfo {
    /// Nom du disque
    pub name: String,
    
    /// Point de montage
    pub mount_point: String,
    
    /// Type de système de fichiers
    pub file_system: String,
    
    /// Type de disque (HDD, SSD, etc.)
    pub disk_type: DiskType,
    
    /// Espace total
    pub total_space: u64,
    
    /// Espace utilisé
    pub used_space: u64,
    
    /// Espace disponible
    pub available_space: u64,
    
    /// Pourcentage d'utilisation
    pub usage_percent: f32,
    
    /// Est-ce le disque système (root)
    pub is_system_disk: bool,
    
    /// Est-ce amovible
    pub is_removable: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum DiskType {
    Hdd,
    Ssd,
    Nvme,
    Unknown,
}

impl std::fmt::Display for DiskType {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            DiskType::Hdd => write!(f, "HDD"),
            DiskType::Ssd => write!(f, "SSD"),
            DiskType::Nvme => write!(f, "NVMe"),
            DiskType::Unknown => write!(f, "Unknown"),
        }
    }
}

impl DiskInfo {
    /// Détermine le niveau d'utilisation
    pub fn usage_level(&self) -> super::cpu::UsageLevel {
        match self.usage_percent {
            u if u < 70.0 => super::cpu::UsageLevel::Low,
            u if u < 85.0 => super::cpu::UsageLevel::Medium,
            u if u < 95.0 => super::cpu::UsageLevel::High,
            _ => super::cpu::UsageLevel::Critical,
        }
    }
    
    /// Formate l'espace total
    pub fn format_total(&self) -> String {
        crate::utils::format_bytes(self.total_space)
    }
    
    /// Formate l'espace utilisé
    pub fn format_used(&self) -> String {
        crate::utils::format_bytes(self.used_space)
    }
    
    /// Formate l'espace disponible
    pub fn format_available(&self) -> String {
        crate::utils::format_bytes(self.available_space)
    }
    
    /// Retourne une barre de progression ASCII
    pub fn usage_bar(&self, width: usize) -> String {
        crate::utils::format_percentage_bar(self.usage_percent, width)
    }
    
    /// Vérifie si un seuil est dépassé
    pub fn check_threshold(&self, threshold: f32) -> bool {
        self.usage_percent >= threshold
    }
}

/// Collecteur de disques
pub struct DiskCollector {
    system_collector: SystemCollector,
}

impl DiskCollector {
    pub fn new(system_collector: SystemCollector) -> Self {
        Self { system_collector }
    }
    
    /// Collecte les métriques de tous les disques
    pub fn collect(&self) -> Result<DiskMetrics> {
        let disks = Disks::new_with_refreshed_list();
        
        let disk_infos: Vec<DiskInfo> = disks.iter().map(|disk| {
            let total = disk.total_space();
            let available = disk.available_space();
            let used = total.saturating_sub(available);
            
            let usage_percent = if total > 0 {
                (used as f32 / total as f32) * 100.0
            } else {
                0.0
            };
            
            let mount_point = disk.mount_point().to_string_lossy().to_string();
            let is_system_disk = mount_point == "/" || mount_point.starts_with("C:\\");
            
            DiskInfo {
                name: disk.name().to_string_lossy().to_string(),
                mount_point: mount_point.clone(),
                file_system: disk.file_system().to_string_lossy().to_string(),
                disk_type: Self::detect_disk_type(&disk.name().to_string_lossy()),
                total_space: total,
                used_space: used,
                available_space: available,
                usage_percent,
                is_system_disk,
                is_removable: disk.is_removable(),
            }
        }).collect();
        
        let total_space: u64 = disk_infos.iter().map(|d| d.total_space).sum::<u64>();
        let used_space: u64 = disk_infos.iter().map(|d| d.used_space).sum::<u64>();
        let free_space: u64 = total_space.saturating_sub(used_space);
        
        let global_usage_percent = if total_space > 0 {
            (used_space as f32 / total_space as f32) * 100.0
        } else {
            0.0
        };
        
        Ok(DiskMetrics {
            disks: disk_infos,
            total_space,
            used_space,
            free_space,
            global_usage_percent,
        })
    }
    
    /// Collecte les métriques pour un point de montage spécifique
    pub fn collect_for_mount(&self, mount_path: &str) -> Result<DiskInfo> {
        let metrics = self.collect()?;
        
        metrics.disks.into_iter()
            .find(|d| d.mount_point == mount_path)
            .ok_or_else(|| SyspectError::MountPointNotFound(mount_path.to_string()))
    }
    
    /// Vérifie si un seuil global est dépassé
    pub fn check_global_threshold(&self, threshold: f32) -> Result<bool> {
        let metrics = self.collect()?;
        Ok(metrics.global_usage_percent >= threshold)
    }
    
    /// Vérifie si un disque dépasse le seuil
    pub fn check_disk_threshold(&self, mount_path: &str, threshold: f32) -> Result<bool> {
        let disk = self.collect_for_mount(mount_path)?;
        Ok(disk.check_threshold(threshold))
    }
    
    /// Détecte le type de disque basé sur son nom
    fn detect_disk_type(name: &str) -> DiskType {
        let name_lower = name.to_lowercase();
        if name_lower.contains("nvme") {
            DiskType::Nvme
        } else if name_lower.contains("ssd") || name_lower.contains("solid") {
            DiskType::Ssd
        } else if name_lower.contains("hd") || name_lower.contains("sd") {
            DiskType::Hdd
        } else {
            DiskType::Unknown
        }
    }
    
    /// Retourne les disques système uniquement
    pub fn system_disks(&self) -> Result<Vec<DiskInfo>> {
        let metrics = self.collect()?;
        Ok(metrics.disks.into_iter()
            .filter(|d| d.is_system_disk)
            .collect())
    }
}

impl Collector for DiskCollector {
    type Data = DiskMetrics;
    
    fn collect(&self) -> Result<Self::Data> {
        self.collect()
    }
    
    fn is_available() -> bool {
        true // Disques toujours disponibles
    }
}
