//! Module de surveillance continue pour syspect
//! 
//! Fournit des fonctionnalités pour surveiller le système
//! en continu avec des intervalles configurables.

pub mod continuous;
pub mod interval;

use crate::collectors::SystemCollector;
use colored::Colorize;
use std::time::Duration;

/// Type de surveillance
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WatchMode {
    /// Surveillance en temps réel (rafraîchissement rapide)
    Realtime,
    
    /// Surveillance standard (intervalle configurable)
    Standard,
    
    /// Surveillance économique (rafraîchissement lent)
    Eco,
}

impl WatchMode {
    /// Retourne l'intervalle de rafraîchissement
    pub fn refresh_interval(&self) -> Duration {
        match self {
            WatchMode::Realtime => Duration::from_millis(500),
            WatchMode::Standard => Duration::from_secs(2),
            WatchMode::Eco => Duration::from_secs(10),
        }
    }
    
    /// Description du mode
    pub fn description(&self) -> &'static str {
        match self {
            WatchMode::Realtime => "Temps réel (500ms)",
            WatchMode::Standard => "Standard (2s)",
            WatchMode::Eco => "Économique (10s)",
        }
    }
}

/// Configuration de surveillance
#[derive(Debug, Clone)]
pub struct WatchConfig {
    /// Mode de surveillance
    pub mode: WatchMode,
    
    /// Nombre maximum d'itérations (None = infini)
    pub max_iterations: Option<usize>,
    
    /// Afficher l'en-tête à chaque rafraîchissement
    pub show_header: bool,
    
    /// Formater les valeurs pour l'humain
    pub human_readable: bool,
    
    /// Filtre de processus
    pub process_filter: Option<String>,
    
    /// Seuil d'alerte CPU
    pub cpu_alert_threshold: Option<f32>,
    
    /// Seuil d'alerte mémoire
    pub memory_alert_threshold: Option<f32>,
}

impl Default for WatchConfig {
    fn default() -> Self {
        Self {
            mode: WatchMode::Standard,
            max_iterations: None,
            show_header: true,
            human_readable: true,
            process_filter: None,
            cpu_alert_threshold: None,
            memory_alert_threshold: None,
        }
    }
}

impl WatchConfig {
    /// Crée une configuration pour le mode temps réel
    pub fn realtime() -> Self {
        Self {
            mode: WatchMode::Realtime,
            ..Default::default()
        }
    }
    
    /// Crée une configuration pour le mode économique
    pub fn eco() -> Self {
        Self {
            mode: WatchMode::Eco,
            ..Default::default()
        }
    }
    
    /// Définit le nombre maximum d'itérations
    pub fn with_max_iterations(mut self, count: usize) -> Self {
        self.max_iterations = Some(count);
        self
    }
    
    /// Définit le filtre de processus
    pub fn with_filter(mut self, filter: impl Into<String>) -> Self {
        self.process_filter = Some(filter.into());
        self
    }
    
    /// Active les alertes CPU
    pub fn with_cpu_alert(mut self, threshold: f32) -> Self {
        self.cpu_alert_threshold = Some(threshold);
        self
    }
    
    /// Active les alertes mémoire
    pub fn with_memory_alert(mut self, threshold: f32) -> Self {
        self.memory_alert_threshold = Some(threshold);
        self
    }
}

/// État de la surveillance
#[derive(Debug)]
pub struct WatchState {
    /// Nombre d'itérations effectuées
    pub iteration: usize,
    
    /// Collecteur système
    pub collector: SystemCollector,
    
    /// Historique des métriques CPU
    pub cpu_history: Vec<f32>,
    
    /// Historique des métriques mémoire
    pub memory_history: Vec<f32>,
    
    /// Dernière alerte CPU
    pub last_cpu_alert: Option<std::time::Instant>,
    
    /// Dernière alerte mémoire
    pub last_memory_alert: Option<std::time::Instant>,
}

impl WatchState {
    /// Crée un nouvel état
    pub fn new(collector: SystemCollector) -> Self {
        Self {
            iteration: 0,
            collector,
            cpu_history: Vec::with_capacity(100),
            memory_history: Vec::with_capacity(100),
            last_cpu_alert: None,
            last_memory_alert: None,
        }
    }
    
    /// Incrémente le compteur d'itérations
    pub fn increment(&mut self) {
        self.iteration += 1;
    }
    
    /// Vérifie si la limite d'itérations est atteinte
    pub fn should_stop(&self, max: Option<usize>) -> bool {
        if let Some(max) = max {
            self.iteration >= max
        } else {
            false
        }
    }
    
    /// Ajoute une valeur à l'historique CPU
    pub fn add_cpu_sample(&mut self, value: f32) {
        self.cpu_history.push(value);
        if self.cpu_history.len() > 100 {
            self.cpu_history.remove(0);
        }
    }
    
    /// Ajoute une valeur à l'historique mémoire
    pub fn add_memory_sample(&mut self, value: f32) {
        self.memory_history.push(value);
        if self.memory_history.len() > 100 {
            self.memory_history.remove(0);
        }
    }
    
    /// Calcule la moyenne CPU sur l'historique
    pub fn cpu_average(&self) -> f32 {
        if self.cpu_history.is_empty() {
            0.0
        } else {
            self.cpu_history.iter().sum::<f32>() / self.cpu_history.len() as f32
        }
    }
    
    /// Calcule la moyenne mémoire sur l'historique
    pub fn memory_average(&self) -> f32 {
        if self.memory_history.is_empty() {
            0.0
        } else {
            self.memory_history.iter().sum::<f32>() / self.memory_history.len() as f32
        }
    }
}

/// Callback pour les événements de surveillance
pub trait WatchCallback {
    /// Appelé à chaque itération
    fn on_tick(&mut self, state: &WatchState);
    
    /// Appelé lors d'une alerte
    fn on_alert(&mut self, alert_type: &str, message: &str);
    
    /// Appelé à l'arrêt
    fn on_stop(&mut self, state: &WatchState);
}

/// Callback par défaut (affichage console)
pub struct ConsoleCallback;

impl WatchCallback for ConsoleCallback {
    fn on_tick(&mut self, _state: &WatchState) {
        // Affichage géré par le watcher spécifique
    }
    
    fn on_alert(&mut self, alert_type: &str, message: &str) {
        use colored::Colorize;
        eprintln!("\n{} {}: {}", "🚨".red(), alert_type.red().bold(), message);
    }
    
    fn on_stop(&mut self, state: &WatchState) {
        println!("\n{} Surveillance terminée après {} itérations", 
            "✓".green(), state.iteration);
    }
}
