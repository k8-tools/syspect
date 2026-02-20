//! Collecteur de métriques réseau
//! 
//! Fournit des informations sur les interfaces réseau, le débit,
//! et les connexions actives.

use super::{Collector, SystemCollector};
use crate::utils::errors::{Result, SyspectError};
use serde::{Deserialize, Serialize};
use sysinfo::Networks;

/// Métriques réseau complètes
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NetworkMetrics {
    /// Liste des interfaces
    pub interfaces: Vec<InterfaceInfo>,
    
    /// Débit total
    pub total_received: u64,
    pub total_transmitted: u64,
    
    /// Débit instantané (depuis le dernier rafraîchissement)
    pub received_per_sec: u64,
    pub transmitted_per_sec: u64,
    
    /// Nombre de connexions actives
    pub active_connections: usize,
    
    /// Paquets reçus/transmis
    pub packets_received: u64,
    pub packets_transmitted: u64,
    
    /// Erreurs et collisions
    pub errors_in: u64,
    pub errors_out: u64,
}

/// Informations sur une interface réseau
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct InterfaceInfo {
    /// Nom de l'interface
    pub name: String,
    
    /// Adresse MAC
    pub mac_address: String,
    
    /// Adresses IP associées
    pub ip_addresses: Vec<String>,
    
    /// Débit reçu (total depuis le boot)
    pub total_received: u64,
    
    /// Débit transmis (total depuis le boot)
    pub total_transmitted: u64,
    
    /// Débit instantané
    pub received_per_sec: u64,
    pub transmitted_per_sec: u64,
    
    /// Paquets
    pub packets_received: u64,
    pub packets_transmitted: u64,
    
    /// Erreurs
    pub errors_in: u64,
    pub errors_out: u64,
    
    /// MTU
    pub mtu: u64,
    
    /// L'interface est-elle active
    pub is_up: bool,
}

impl InterfaceInfo {
    /// Formate le débit reçu
    pub fn format_received(&self) -> String {
        crate::utils::format_bytes(self.total_received)
    }
    
    /// Formate le débit transmis
    pub fn format_transmitted(&self) -> String {
        crate::utils::format_bytes(self.total_transmitted)
    }
    
    /// Formate le débit instantané reçu
    pub fn format_received_per_sec(&self) -> String {
        format!("{}/s", crate::utils::format_bytes(self.received_per_sec))
    }
    
    /// Formate le débit instantané transmis
    pub fn format_transmitted_per_sec(&self) -> String {
        format!("{}/s", crate::utils::format_bytes(self.transmitted_per_sec))
    }
    
    /// Calcule l'utilisation approximative (basée sur le débit)
    pub fn usage_percent(&self, max_bandwidth: u64) -> f32 {
        if max_bandwidth == 0 {
            return 0.0;
        }
        let current = self.received_per_sec + self.transmitted_per_sec;
        ((current as f32 / max_bandwidth as f32) * 100.0).min(100.0)
    }
}

/// Collecteur réseau
pub struct NetworkCollector {
    system_collector: SystemCollector,
    previous_stats: std::sync::Mutex<std::collections::HashMap<String, (u64, u64, std::time::Instant)>>,
}

impl NetworkCollector {
    pub fn new(system_collector: SystemCollector) -> Self {
        Self {
            system_collector,
            previous_stats: std::sync::Mutex::new(std::collections::HashMap::new()),
        }
    }
    
    /// Collecte les métriques réseau
    pub fn collect(&self) -> Result<NetworkMetrics> {
        let mut networks = Networks::new_with_refreshed_list();
        networks.refresh();
        
        self.system_collector.with_system(|_system| {
            
            let mut interfaces = Vec::new();
            let mut total_received = 0u64;
            let mut total_transmitted = 0u64;
            let mut total_packets_received = 0u64;
            let mut total_packets_transmitted = 0u64;
            let mut total_errors_in = 0u64;
            let mut total_errors_out = 0u64;
            
            let now = std::time::Instant::now();
            let mut prev_stats = self.previous_stats.lock().unwrap();
            
            for (name, network) in networks.iter() {
                let name_str: String = name.to_string();
                
                let total_rx: u64 = network.total_received();
                let total_tx = network.total_transmitted();
                
                // Calcul du débit instantané
                let (rx_per_sec, tx_per_sec) = if let Some((prev_rx, prev_tx, prev_time)) = prev_stats.get(&name_str) {
                    let elapsed = now.duration_since(*prev_time).as_secs_f64();
                    if elapsed > 0.0 {
                        let rx_diff = total_rx.saturating_sub(*prev_rx);
                        let tx_diff = total_tx.saturating_sub(*prev_tx);
                        (
                            (rx_diff as f64 / elapsed) as u64,
                            (tx_diff as f64 / elapsed) as u64,
                        )
                    } else {
                        (0, 0)
                    }
                } else {
                    (0, 0)
                };
                
                // Met à jour les statistiques précédentes
                prev_stats.insert(name_str.clone(), (total_rx, total_tx, now));
                
                // Note: IP addresses and MTU are not available in sysinfo 0.30 NetworkData
                let ip_addresses: Vec<String> = Vec::new();
                
                let interface = InterfaceInfo {
                    name: name_str.clone(),
                    mac_address: network.mac_address().to_string(),
                    ip_addresses,
                    total_received: total_rx,
                    total_transmitted: total_tx,
                    received_per_sec: rx_per_sec,
                    transmitted_per_sec: tx_per_sec,
                    packets_received: network.total_packets_received(),
                    packets_transmitted: network.total_packets_transmitted(),
                    errors_in: network.total_errors_on_received(),
                    errors_out: network.total_errors_on_transmitted(),
                    mtu: 1500, // Default MTU, not available in sysinfo 0.30
                    is_up: true, // Simplifié
                };
                
                total_received += total_rx;
                total_transmitted += total_tx;
                total_packets_received += network.total_packets_received();
                total_packets_transmitted += network.total_packets_transmitted();
                total_errors_in += network.total_errors_on_received();
                total_errors_out += network.total_errors_on_transmitted();
                
                interfaces.push(interface);
            }
            
            // Calcul des débits totaux instantanés
            let received_per_sec: u64 = interfaces.iter().map(|i| i.received_per_sec).sum();
            let transmitted_per_sec: u64 = interfaces.iter().map(|i| i.transmitted_per_sec).sum();
            
            Ok(NetworkMetrics {
                interfaces,
                total_received,
                total_transmitted,
                received_per_sec,
                transmitted_per_sec,
                active_connections: 0, // Nécessiterait des appels système supplémentaires
                packets_received: total_packets_received,
                packets_transmitted: total_packets_transmitted,
                errors_in: total_errors_in,
                errors_out: total_errors_out,
            })
        }).unwrap_or_else(|| Err(SyspectError::CollectionError(
            "Impossible d'accéder aux métriques réseau".to_string()
        )))
    }
    
    /// Collecte les métriques pour une interface spécifique
    pub fn collect_for_interface(&self, interface_name: &str) -> Result<InterfaceInfo> {
        let metrics = self.collect()?;
        
        metrics.interfaces.into_iter()
            .find(|i| i.name == interface_name)
            .ok_or_else(|| SyspectError::InterfaceNotFound(interface_name.to_string()))
    }
    
    /// Liste les noms des interfaces disponibles
    pub fn list_interfaces(&self) -> Result<Vec<String>> {
        let metrics = self.collect()?;
        Ok(metrics.interfaces.iter().map(|i| i.name.clone()).collect())
    }
    
    /// Vérifie s'il y a des erreurs réseau significatives
    pub fn has_errors(&self) -> Result<bool> {
        let metrics = self.collect()?;
        Ok(metrics.errors_in > 0 || metrics.errors_out > 0)
    }
}

impl Collector for NetworkCollector {
    type Data = NetworkMetrics;
    
    fn collect(&self) -> Result<Self::Data> {
        self.collect()
    }
    
    fn is_available() -> bool {
        true // Réseau toujours disponible
    }
}
