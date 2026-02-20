//! Collecteur de métriques mémoire
//! 
//! Fournit des informations sur l'utilisation de la RAM et du swap.

use super::{Collector, SystemCollector};
use crate::utils::errors::{Result, SyspectError};
use serde::{Deserialize, Serialize};

/// Métriques mémoire complètes
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MemoryMetrics {
    /// Mémoire totale (en octets)
    pub total: u64,
    
    /// Mémoire utilisée (en octets)
    pub used: u64,
    
    /// Mémoire libre (en octets)
    pub free: u64,
    
    /// Mémoire disponible (en octets) - inclut la mémoire cache/buffer
    pub available: u64,
    
    /// Pourcentage d'utilisation
    pub usage_percent: f32,
    
    /// Informations sur le swap
    pub swap: SwapInfo,
    
    /// Mémoire cache/buffer (si disponible)
    pub cached: Option<u64>,
    pub buffers: Option<u64>,
}

/// Informations sur le swap
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SwapInfo {
    pub total: u64,
    pub used: u64,
    pub free: u64,
    pub usage_percent: f32,
}

impl MemoryMetrics {
    /// Crée des métriques vides
    pub fn empty() -> Self {
        Self {
            total: 0,
            used: 0,
            free: 0,
            available: 0,
            usage_percent: 0.0,
            swap: SwapInfo {
                total: 0,
                used: 0,
                free: 0,
                usage_percent: 0.0,
            },
            cached: None,
            buffers: None,
        }
    }
    
    /// Détermine le niveau d'utilisation
    pub fn usage_level(&self) -> super::cpu::UsageLevel {
        match self.usage_percent {
            u if u < 50.0 => super::cpu::UsageLevel::Low,
            u if u < 80.0 => super::cpu::UsageLevel::Medium,
            u if u < 95.0 => super::cpu::UsageLevel::High,
            _ => super::cpu::UsageLevel::Critical,
        }
    }
    
    /// Formate la mémoire totale
    pub fn format_total(&self) -> String {
        crate::utils::format_bytes(self.total)
    }
    
    /// Formate la mémoire utilisée
    pub fn format_used(&self) -> String {
        crate::utils::format_bytes(self.used)
    }
    
    /// Formate la mémoire disponible
    pub fn format_available(&self) -> String {
        crate::utils::format_bytes(self.available)
    }
    
    /// Retourne une barre de progression ASCII
    pub fn usage_bar(&self, width: usize) -> String {
        crate::utils::format_percentage_bar(self.usage_percent, width)
    }
    
    /// Vérifie si le swap est utilisé de manière significative
    pub fn swap_pressure(&self) -> bool {
        self.swap.usage_percent > 50.0
    }
}

/// Collecteur de mémoire
pub struct MemoryCollector {
    system_collector: SystemCollector,
}

impl MemoryCollector {
    pub fn new(system_collector: SystemCollector) -> Self {
        Self { system_collector }
    }
    
    /// Collecte les métriques mémoire
    pub fn collect(&self) -> Result<MemoryMetrics> {
        self.system_collector.refresh_all();
        
        self.system_collector.with_system(|system| {
            let total = system.total_memory();
            let used = system.used_memory();
            let free = system.free_memory();
            let available = system.available_memory();
            
            let usage_percent = if total > 0 {
                (used as f32 / total as f32) * 100.0
            } else {
                0.0
            };
            
            let swap_total = system.total_swap();
            let swap_used = system.used_swap();
            let swap_free = system.free_swap();
            
            let swap_usage_percent = if swap_total > 0 {
                (swap_used as f32 / swap_total as f32) * 100.0
            } else {
                0.0
            };
            
            Ok(MemoryMetrics {
                total,
                used,
                free,
                available,
                usage_percent,
                swap: SwapInfo {
                    total: swap_total,
                    used: swap_used,
                    free: swap_free,
                    usage_percent: swap_usage_percent,
                },
                cached: None, // sysinfo ne fournit pas ces valeurs directement
                buffers: None,
            })
        }).unwrap_or_else(|| Err(SyspectError::CollectionError(
            "Impossible d'accéder aux métriques mémoire".to_string()
        )))
    }
    
    /// Vérifie si un seuil est dépassé
    pub fn check_threshold(&self, threshold: f32) -> Result<bool> {
        let metrics = self.collect()?;
        Ok(metrics.usage_percent >= threshold)
    }
    
    /// Retourne les informations de swap uniquement
    pub fn swap_info(&self) -> Result<SwapInfo> {
        let metrics = self.collect()?;
        Ok(metrics.swap)
    }
}

impl Collector for MemoryCollector {
    type Data = MemoryMetrics;
    
    fn collect(&self) -> Result<Self::Data> {
        self.collect()
    }
    
    fn is_available() -> bool {
        true // Mémoire toujours disponible
    }
}
