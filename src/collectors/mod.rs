//! Module de collecte des métriques système
//! 
//! Ce module fournit des interfaces unifiées pour collecter
//! les métriques CPU, mémoire, disque, réseau et processus.

pub mod cpu;
pub mod memory;
pub mod disk;
pub mod network;
pub mod process;

use sysinfo::System;
use std::sync::{Arc, Mutex};

/// Structure principale pour la collecte des métriques
#[derive(Debug)]
pub struct SystemCollector {
    system: Arc<Mutex<System>>,
}

impl SystemCollector {
    /// Crée un nouveau collecteur
    pub fn new() -> Self {
        let mut system = System::new_all();
        system.refresh_all();
        
        Self {
            system: Arc::new(Mutex::new(system)),
        }
    }
    
    /// Rafraîchit toutes les métriques
    pub fn refresh_all(&self) {
        let mut system = self.system.lock().unwrap();
        system.refresh_all();
    }
    
    /// Rafraîchit uniquement les informations CPU
    pub fn refresh_cpu(&self) {
        let mut system = self.system.lock().unwrap();
        system.refresh_cpu();
    }
    
    /// Rafraîchit uniquement les informations mémoire
    pub fn refresh_memory(&self) {
        let mut system = self.system.lock().unwrap();
        system.refresh_memory();
    }
    
    /// Rafraîchit uniquement les informations des processus
    pub fn refresh_processes(&self) {
        let mut system = self.system.lock().unwrap();
        system.refresh_processes();
    }
    
    /// Rafraîchit les informations matérielles (températures, etc.)
    pub fn refresh_components(&self) {
        let mut system = self.system.lock().unwrap();
        system.refresh_cpu();
    }
    
    /// Rafraîchit les informations réseau
    pub fn refresh_networks(&self) {
        // Networks are refreshed separately in NetworkCollector
    }
    
    /// Accède au système sous-jacent
    pub fn with_system<F, R>(&self, f: F) -> Option<R>
    where
        F: FnOnce(&System) -> R,
    {
        self.system.lock().ok().map(|system| f(&system))
    }
    
    /// Accède au système sous-jacent de manière mutable
    pub fn with_system_mut<F, R>(&self, f: F) -> Option<R>
    where
        F: FnOnce(&mut System) -> R,
    {
        self.system.lock().ok().map(|mut system| f(&mut system))
    }
}

impl Default for SystemCollector {
    fn default() -> Self {
        Self::new()
    }
}

impl Clone for SystemCollector {
    fn clone(&self) -> Self {
        Self {
            system: Arc::clone(&self.system),
        }
    }
}

/// Trait commun pour tous les collecteurs
pub trait Collector {
    /// Type de données collectées
    type Data;
    
    /// Collecte les données
    fn collect(&self) -> crate::utils::errors::Result<Self::Data>;
    
    /// Vérifie si le collecteur est disponible sur cette plateforme
    fn is_available() -> bool;
}
