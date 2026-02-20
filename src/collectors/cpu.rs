//! Collecteur de métriques CPU
//! 
//! Fournit des informations détaillées sur l'utilisation du processeur,
//! incluant l'usage global, par cœur, et les fréquences.

use super::{Collector, SystemCollector};
use crate::utils::errors::{Result, SyspectError};
use serde::{Deserialize, Serialize};
use sysinfo::System;

/// Métriques CPU complètes
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CpuMetrics {
    /// Pourcentage d'utilisation global (0-100)
    pub global_usage: f32,
    
    /// Nombre de cœurs physiques
    pub physical_cores: usize,
    
    /// Nombre de cœurs logiques (threads)
    pub logical_cores: usize,
    
    /// Utilisation par cœur
    pub core_usage: Vec<CoreMetrics>,
    
    /// Fréquences (en MHz)
    pub frequencies: FrequencyInfo,
    
    /// Informations sur le processeur
    pub brand: String,
    pub vendor_id: String,
    
    /// Temps d'activité (en secondes depuis le boot)
    pub uptime_seconds: u64,
    
    /// Charge système (1min, 5min, 15min) si disponible
    pub load_average: Option<(f64, f64, f64)>,
}

/// Métriques par cœur
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CoreMetrics {
    pub core_id: usize,
    pub usage_percent: f32,
    pub frequency_mhz: u64,
}

/// Informations de fréquence
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FrequencyInfo {
    pub current_mhz: u64,
    pub min_mhz: u64,
    pub max_mhz: u64,
}

impl CpuMetrics {
    /// Crée des métriques vides
    pub fn empty() -> Self {
        Self {
            global_usage: 0.0,
            physical_cores: 0,
            logical_cores: 0,
            core_usage: Vec::new(),
            frequencies: FrequencyInfo {
                current_mhz: 0,
                min_mhz: 0,
                max_mhz: 0,
            },
            brand: String::new(),
            vendor_id: String::new(),
            uptime_seconds: 0,
            load_average: None,
        }
    }
    
    /// Détermine le niveau d'utilisation
    pub fn usage_level(&self) -> UsageLevel {
        match self.global_usage {
            u if u < 30.0 => UsageLevel::Low,
            u if u < 70.0 => UsageLevel::Medium,
            u if u < 90.0 => UsageLevel::High,
            _ => UsageLevel::Critical,
        }
    }
    
    /// Formate l'utilisation pour l'affichage
    pub fn format_usage(&self) -> String {
        format!("{:.1}%", self.global_usage)
    }
    
    /// Retourne une barre de progression ASCII
    pub fn usage_bar(&self, width: usize) -> String {
        crate::utils::format_percentage_bar(self.global_usage, width)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum UsageLevel {
    Low,      // < 30%
    Medium,   // 30-70%
    High,     // 70-90%
    Critical, // > 90%
}

impl UsageLevel {
    pub fn as_str(&self) -> &'static str {
        match self {
            UsageLevel::Low => "LOW",
            UsageLevel::Medium => "MEDIUM",
            UsageLevel::High => "HIGH",
            UsageLevel::Critical => "CRITICAL",
        }
    }
    
    pub fn emoji(&self) -> &'static str {
        match self {
            UsageLevel::Low => "🟢",
            UsageLevel::Medium => "🟡",
            UsageLevel::High => "🟠",
            UsageLevel::Critical => "🔴",
        }
    }
}

/// Collecteur CPU
pub struct CpuCollector {
    system_collector: SystemCollector,
}

impl CpuCollector {
    pub fn new(system_collector: SystemCollector) -> Self {
        Self { system_collector }
    }
    
    /// Collecte les métriques CPU
    pub fn collect(&self) -> Result<CpuMetrics> {
        self.system_collector.refresh_all();
        
        self.system_collector.with_system(|system| {
            let cpus = system.cpus();
            
            if cpus.is_empty() {
                return Err(SyspectError::CollectionError(
                    "Aucune information CPU disponible".to_string()
                ));
            }
            
            // Calcul de l'utilisation globale
            let global_usage: f32 = cpus.iter().map(|c| c.cpu_usage()).sum::<f32>() / cpus.len() as f32;
            
            // Informations par cœur
            let core_usage: Vec<CoreMetrics> = cpus.iter().enumerate().map(|(id, cpu)| {
                CoreMetrics {
                    core_id: id,
                    usage_percent: cpu.cpu_usage(),
                    frequency_mhz: cpu.frequency(),
                }
            }).collect();
            
            // Fréquences
            let frequencies = FrequencyInfo {
                current_mhz: cpus.first().map(|c| c.frequency()).unwrap_or(0),
                min_mhz: 0, // sysinfo ne fournit pas min/max directement
                max_mhz: 0,
            };
            
            // Informations du processeur
            let brand = cpus.first().map(|c| c.brand().to_string()).unwrap_or_default();
            let vendor_id = cpus.first().map(|c| c.vendor_id().to_string()).unwrap_or_default();
            
            // Charge système (Unix seulement)
            #[cfg(unix)]
            let load_average = {
                let mut loadavg: [f64; 3] = [0.0; 3];
                unsafe {
                    if unsafe { libc::getloadavg(loadavg.as_mut_ptr(), 3) } == 3 {
                        Some((loadavg[0], loadavg[1], loadavg[2]))
                    } else {
                        None
                    }
                }
            };
            #[cfg(not(unix))]
            let load_average: Option<(f64, f64, f64)> = None;
            
            Ok(CpuMetrics {
                global_usage,
                physical_cores: cpus.len(),
                logical_cores: cpus.len(), // Simplifié
                core_usage,
                frequencies,
                brand,
                vendor_id,
                uptime_seconds: System::uptime(),
                load_average,
            })
        }).unwrap_or_else(|| Err(SyspectError::CollectionError(
            "Impossible d'accéder au système".to_string()
        )))
    }
    
    /// Vérifie si un seuil est dépassé
    pub fn check_threshold(&self, threshold: f32) -> Result<bool> {
        let metrics = self.collect()?;
        Ok(metrics.global_usage >= threshold)
    }
}

impl Collector for CpuCollector {
    type Data = CpuMetrics;
    
    fn collect(&self) -> Result<Self::Data> {
        self.collect()
    }
    
    fn is_available() -> bool {
        true // CPU toujours disponible
    }
}
