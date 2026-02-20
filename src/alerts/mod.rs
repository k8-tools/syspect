//! Module de gestion des alertes pour syspect
//! 
//! Fournit des fonctionnalités pour surveiller les seuils système
//! et envoyer des notifications.

pub mod thresholds;
pub mod notifier;

use crate::collectors::{
    cpu::{CpuCollector, CpuMetrics},
    memory::{MemoryCollector, MemoryMetrics},
    disk::{DiskCollector},
    SystemCollector,
};
use crate::utils::config::AlertConfig;
use colored::Colorize;
use thresholds::ThresholdChecker;
use notifier::NotificationManager;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

/// Gestionnaire d'alertes principal
pub struct AlertManager {
    /// Configuration des alertes
    config: AlertConfig,
    
    /// Vérificateur de seuils
    threshold_checker: ThresholdChecker,
    
    /// Gestionnaire de notifications
    notifier: NotificationManager,
    
    /// Historique des alertes (pour éviter les spams)
    last_alerts: Arc<Mutex<std::collections::HashMap<AlertType, Instant>>>,
    
    /// Est-ce que le gestionnaire est actif
    active: bool,
}

/// Types d'alertes
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum AlertType {
    CpuHigh,
    MemoryHigh,
    DiskFull,
    ProcessZombie,
    NetworkError,
}

impl std::fmt::Display for AlertType {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            AlertType::CpuHigh => write!(f, "CPU élevé"),
            AlertType::MemoryHigh => write!(f, "Mémoire élevée"),
            AlertType::DiskFull => write!(f, "Disque plein"),
            AlertType::ProcessZombie => write!(f, "Processus zombie"),
            AlertType::NetworkError => write!(f, "Erreur réseau"),
        }
    }
}

/// Niveau d'une alerte
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AlertLevel {
    Info,
    Warning,
    Critical,
}

impl AlertLevel {
    pub fn emoji(&self) -> &'static str {
        match self {
            AlertLevel::Info => "ℹ️",
            AlertLevel::Warning => "⚠️",
            AlertLevel::Critical => "🚨",
        }
    }
    
    pub fn as_str(&self) -> &'static str {
        match self {
            AlertLevel::Info => "INFO",
            AlertLevel::Warning => "WARNING",
            AlertLevel::Critical => "CRITICAL",
        }
    }
}

/// Événement d'alerte
#[derive(Debug, Clone)]
pub struct AlertEvent {
    pub alert_type: AlertType,
    pub level: AlertLevel,
    pub message: String,
    pub timestamp: String,
    pub value: Option<f32>,
    pub threshold: Option<f32>,
}

impl AlertManager {
    /// Crée un nouveau gestionnaire d'alertes
    pub fn new(config: AlertConfig) -> crate::utils::errors::Result<Self> {
        let threshold_checker = ThresholdChecker::new(
            config.cpu_threshold,
            config.memory_threshold,
            config.disk_threshold,
        );
        
        let notifier = NotificationManager::new(config.desktop_notifications)?;
        
        Ok(Self {
            config,
            threshold_checker,
            notifier,
            last_alerts: Arc::new(Mutex::new(std::collections::HashMap::new())),
            active: false,
        })
    }
    
    /// Démarre la surveillance
    pub fn start_monitoring(&mut self) -> crate::utils::errors::Result<()> {
        self.active = true;
        
        println!("{} Service de monitoring démarré", "🚀".green());
        println!("{} Alertes configurées : CPU>{}%, MEM>{}%, DISK>{}%",
            "🔔".yellow(),
            self.config.cpu_threshold,
            self.config.memory_threshold,
            self.config.disk_threshold
        );
        
        let system_collector = SystemCollector::new();
        let cpu_collector = CpuCollector::new(system_collector.clone());
        let memory_collector = MemoryCollector::new(system_collector.clone());
        let disk_collector = DiskCollector::new(system_collector);
        
        // Boucle de surveillance
        while self.active {
            self.check_all(&cpu_collector, &memory_collector, &disk_collector)?;
            std::thread::sleep(Duration::from_secs(5));
        }
        
        Ok(())
    }
    
    /// Arrête la surveillance
    pub fn stop_monitoring(&mut self) {
        self.active = false;
        println!("{} Service de monitoring arrêté", "🛑".red());
    }
    
    /// Vérifie tous les seuils
    fn check_all(
        &self,
        cpu_collector: &CpuCollector,
        memory_collector: &MemoryCollector,
        disk_collector: &DiskCollector,
    ) -> crate::utils::errors::Result<()> {
        // Vérifie le CPU
        if let Ok(cpu_metrics) = cpu_collector.collect() {
            if let Some(alert) = self.check_cpu(&cpu_metrics) {
                self.send_alert(alert)?;
            }
        }
        
        // Vérifie la mémoire
        if let Ok(mem_metrics) = memory_collector.collect() {
            if let Some(alert) = self.check_memory(&mem_metrics) {
                self.send_alert(alert)?;
            }
        }
        
        // Vérifie les disques
        if let Ok(disk_metrics) = disk_collector.collect() {
            for disk in &disk_metrics.disks {
                if let Some(alert) = self.check_disk(disk) {
                    self.send_alert(alert)?;
                }
            }
        }
        
        Ok(())
    }
    
    /// Vérifie le seuil CPU
    fn check_cpu(&self, metrics: &CpuMetrics) -> Option<AlertEvent> {
        if metrics.global_usage >= self.config.cpu_threshold {
            let level = if metrics.global_usage >= 95.0 {
                AlertLevel::Critical
            } else {
                AlertLevel::Warning
            };
            
            Some(AlertEvent {
                alert_type: AlertType::CpuHigh,
                level,
                message: format!("CPU à {:.1}% (seuil: {}%)", 
                    metrics.global_usage, 
                    self.config.cpu_threshold
                ),
                timestamp: crate::utils::current_timestamp(),
                value: Some(metrics.global_usage),
                threshold: Some(self.config.cpu_threshold),
            })
        } else {
            None
        }
    }
    
    /// Vérifie le seuil mémoire
    fn check_memory(&self, metrics: &MemoryMetrics) -> Option<AlertEvent> {
        if metrics.usage_percent >= self.config.memory_threshold {
            let level = if metrics.usage_percent >= 95.0 {
                AlertLevel::Critical
            } else {
                AlertLevel::Warning
            };
            
            Some(AlertEvent {
                alert_type: AlertType::MemoryHigh,
                level,
                message: format!("Mémoire à {:.1}% ({} utilisés sur {})",
                    metrics.usage_percent,
                    metrics.format_used(),
                    metrics.format_total()
                ),
                timestamp: crate::utils::current_timestamp(),
                value: Some(metrics.usage_percent),
                threshold: Some(self.config.memory_threshold),
            })
        } else {
            None
        }
    }
    
    /// Vérifie le seuil disque
    fn check_disk(&self, disk: &crate::collectors::disk::DiskInfo) -> Option<AlertEvent> {
        if disk.usage_percent >= self.config.disk_threshold {
            let level = if disk.usage_percent >= 98.0 {
                AlertLevel::Critical
            } else {
                AlertLevel::Warning
            };
            
            Some(AlertEvent {
                alert_type: AlertType::DiskFull,
                level,
                message: format!("Disque {} à {:.1}% ({} utilisés sur {})",
                    disk.mount_point,
                    disk.usage_percent,
                    disk.format_used(),
                    disk.format_total()
                ),
                timestamp: crate::utils::current_timestamp(),
                value: Some(disk.usage_percent),
                threshold: Some(self.config.disk_threshold),
            })
        } else {
            None
        }
    }
    
    /// Envoie une alerte (avec rate limiting)
    fn send_alert(&self, alert: AlertEvent) -> crate::utils::errors::Result<()> {
        // Vérifie le cooldown
        let mut last_alerts = self.last_alerts.lock().unwrap();
        let now = Instant::now();
        let cooldown = Duration::from_secs(self.config.cooldown_seconds);
        
        if let Some(last_time) = last_alerts.get(&alert.alert_type) {
            if now.duration_since(*last_time) < cooldown {
                return Ok(()); // Ignore l'alerte (cooldown)
            }
        }
        
        // Met à jour le timestamp
        last_alerts.insert(alert.alert_type, now);
        drop(last_alerts);
        
        // Affiche dans la console
        self.print_alert(&alert);
        
        // Envoie la notification desktop
        self.notifier.notify(&alert)?;
        
        Ok(())
    }
    
    /// Affiche une alerte dans la console
    fn print_alert(&self, alert: &AlertEvent) {
        let color = match alert.level {
            AlertLevel::Info => colored::Color::Blue,
            AlertLevel::Warning => colored::Color::Yellow,
            AlertLevel::Critical => colored::Color::Red,
        };
        
        println!("\n{} {} {} - {}",
            alert.level.emoji(),
            alert.level.as_str().color(color).bold(),
            alert.timestamp.dimmed(),
            alert.message
        );
        
        if let (Some(value), Some(threshold)) = (alert.value, alert.threshold) {
            println!("   Valeur: {:.1}% | Seuil: {:.1}%", value, threshold);
        }
    }
    
    /// Vérifie si une alerte peut être envoyée (pas de cooldown)
    pub fn can_send(&self, alert_type: AlertType) -> bool {
        let last_alerts = self.last_alerts.lock().unwrap();
        let now = Instant::now();
        let cooldown = Duration::from_secs(self.config.cooldown_seconds);
        
        if let Some(last_time) = last_alerts.get(&alert_type) {
            now.duration_since(*last_time) >= cooldown
        } else {
            true
        }
    }
}

/// Lance le mode daemon
pub fn run_daemon(config: AlertConfig) -> crate::utils::errors::Result<()> {
    use std::sync::atomic::{AtomicBool, Ordering};
    use std::sync::Arc;
    
    let running = Arc::new(AtomicBool::new(true));
    let r = running.clone();
    
    // Gestion du signal d'arrêt
    ctrlc::set_handler(move || {
        r.store(false, Ordering::SeqCst);
    }).expect("Erreur lors de la configuration du gestionnaire Ctrl+C");
    
    let mut alert_manager = AlertManager::new(config)?;
    
    println!("{} Mode daemon activé (PID: {})", "👻".cyan(), std::process::id());
    
    // Exécute la surveillance dans un thread séparé
    let handle = std::thread::spawn(move || {
        alert_manager.start_monitoring().unwrap();
    });
    
    // Attend le signal d'arrêt
    while running.load(Ordering::SeqCst) {
        std::thread::sleep(Duration::from_millis(100));
    }
    
    println!("\n{} Arrêt du daemon...", "🛑".yellow());
    
    handle.join().unwrap();
    
    Ok(())
}
