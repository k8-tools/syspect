//! Gestion des seuils d'alerte
//! 
//! Fournit des structures pour définir et vérifier les seuils
//! de différentes métriques système.

use crate::utils::errors::Result;

/// Seuils configurables pour les alertes
#[derive(Debug, Clone)]
pub struct Thresholds {
    /// Seuil CPU (pourcentage)
    pub cpu: f32,
    
    /// Seuil mémoire (pourcentage)
    pub memory: f32,
    
    /// Seuil disque (pourcentage)
    pub disk: f32,
    
    /// Seuil swap (pourcentage, optionnel)
    pub swap: Option<f32>,
    
    /// Seuil load average (optionnel)
    pub load_average: Option<f32>,
    
    /// Seuil nombre de processus zombies
    pub zombie_processes: Option<usize>,
    
    /// Seuil erreurs réseau par minute
    pub network_errors: Option<u64>,
}

impl Default for Thresholds {
    fn default() -> Self {
        Self {
            cpu: 80.0,
            memory: 90.0,
            disk: 90.0,
            swap: Some(50.0),
            load_average: None,
            zombie_processes: Some(10),
            network_errors: Some(100),
        }
    }
}

impl Thresholds {
    /// Crée de nouveaux seuils avec les valeurs par défaut
    pub fn new() -> Self {
        Self::default()
    }
    
    /// Crée des seuils personnalisés
    pub fn with_values(cpu: f32, memory: f32, disk: f32) -> Self {
        Self {
            cpu,
            memory,
            disk,
            ..Default::default()
        }
    }
    
    /// Définit le seuil CPU
    pub fn cpu(mut self, threshold: f32) -> Self {
        self.cpu = threshold.clamp(0.0, 100.0);
        self
    }
    
    /// Définit le seuil mémoire
    pub fn memory(mut self, threshold: f32) -> Self {
        self.memory = threshold.clamp(0.0, 100.0);
        self
    }
    
    /// Définit le seuil disque
    pub fn disk(mut self, threshold: f32) -> Self {
        self.disk = threshold.clamp(0.0, 100.0);
        self
    }
    
    /// Définit le seuil swap
    pub fn swap(mut self, threshold: f32) -> Self {
        self.swap = Some(threshold.clamp(0.0, 100.0));
        self
    }
    
    /// Vérifie si une valeur CPU dépasse le seuil
    pub fn check_cpu(&self, value: f32) -> ThresholdStatus {
        self.check_value(value, self.cpu, "CPU")
    }
    
    /// Vérifie si une valeur mémoire dépasse le seuil
    pub fn check_memory(&self, value: f32) -> ThresholdStatus {
        self.check_value(value, self.memory, "Mémoire")
    }
    
    /// Vérifie si une valeur disque dépasse le seuil
    pub fn check_disk(&self, value: f32) -> ThresholdStatus {
        self.check_value(value, self.disk, "Disque")
    }
    
    /// Vérifie si une valeur swap dépasse le seuil
    pub fn check_swap(&self, value: f32) -> ThresholdStatus {
        if let Some(threshold) = self.swap {
            self.check_value(value, threshold, "Swap")
        } else {
            ThresholdStatus::Ok
        }
    }
    
    /// Vérifie une valeur générique contre un seuil
    fn check_value(&self, value: f32, threshold: f32, name: &str) -> ThresholdStatus {
        let warning_threshold = threshold * 0.8; // 80% du seuil critique = warning
        
        if value >= threshold {
            ThresholdStatus::Exceeded {
                name: name.to_string(),
                value,
                threshold,
                severity: Severity::Critical,
            }
        } else if value >= warning_threshold {
            ThresholdStatus::Warning {
                name: name.to_string(),
                value,
                threshold: warning_threshold,
                recommended: threshold,
            }
        } else {
            ThresholdStatus::Ok
        }
    }
    
    /// Retourne un résumé des seuils configurés
    pub fn summary(&self) -> String {
        format!(
            "Seuils configurés - CPU: {}%, Mémoire: {}%, Disque: {}%",
            self.cpu, self.memory, self.disk
        )
    }
}

/// Statut d'un seuil
#[derive(Debug, Clone)]
pub enum ThresholdStatus {
    /// Valeur normale
    Ok,
    
    /// Avertissement (approche du seuil)
    Warning {
        name: String,
        value: f32,
        threshold: f32,
        recommended: f32,
    },
    
    /// Seuil dépassé
    Exceeded {
        name: String,
        value: f32,
        threshold: f32,
        severity: Severity,
    },
}

impl ThresholdStatus {
    /// Vérifie si le statut est OK
    pub fn is_ok(&self) -> bool {
        matches!(self, ThresholdStatus::Ok)
    }
    
    /// Vérifie si c'est un avertissement
    pub fn is_warning(&self) -> bool {
        matches!(self, ThresholdStatus::Warning { .. })
    }
    
    /// Vérifie si le seuil est dépassé
    pub fn is_exceeded(&self) -> bool {
        matches!(self, ThresholdStatus::Exceeded { .. })
    }
    
    /// Retourne le niveau de sévérité
    pub fn severity(&self) -> Severity {
        match self {
            ThresholdStatus::Ok => Severity::None,
            ThresholdStatus::Warning { .. } => Severity::Warning,
            ThresholdStatus::Exceeded { severity, .. } => *severity,
        }
    }
    
    /// Formate le statut pour l'affichage
    pub fn format(&self) -> String {
        match self {
            ThresholdStatus::Ok => "✅ OK".green().to_string(),
            ThresholdStatus::Warning { name, value, recommended, .. } => {
                format!("⚠️  {} à {:.1}% (recommandé: <{:.1}%)", 
                    name, value, recommended).yellow().to_string()
            }
            ThresholdStatus::Exceeded { name, value, threshold, severity } => {
                let emoji = match severity {
                    Severity::Low => "⚡",
                    Severity::Medium => "🔥",
                    Severity::High => "🚨",
                    Severity::Critical => "💥",
                    _ => "❌",
                };
                format!("{} {} à {:.1}% (seuil: {:.1}%)", 
                    emoji, name, value, threshold).red().bold().to_string()
            }
        }
    }
}

/// Niveau de sévérité
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Severity {
    None,
    Low,
    Medium,
    Warning,
    High,
    Critical,
}

impl Severity {
    pub fn emoji(&self) -> &'static str {
        match self {
            Severity::None => "✅",
            Severity::Low => "ℹ️",
            Severity::Medium => "⚡",
            Severity::Warning => "⚠️",
            Severity::High => "🔥",
            Severity::Critical => "🚨",
        }
    }
    
    pub fn color(&self) -> colored::Color {
        match self {
            Severity::None => colored::Color::Green,
            Severity::Low => colored::Color::Blue,
            Severity::Medium => colored::Color::Cyan,
            Severity::Warning => colored::Color::Yellow,
            Severity::High => colored::Color::Red,
            Severity::Critical => colored::Color::BrightRed,
        }
    }
}

/// Vérificateur de seuils actif
pub struct ThresholdChecker {
    thresholds: Thresholds,
    history: std::collections::HashMap<String, Vec<f32>>,
    max_history: usize,
}

impl ThresholdChecker {
    /// Crée un nouveau vérificateur
    pub fn new(cpu: f32, memory: f32, disk: f32) -> Self {
        Self {
            thresholds: Thresholds::with_values(cpu, memory, disk),
            history: std::collections::HashMap::new(),
            max_history: 60, // Garde 60 dernières valeurs
        }
    }
    
    /// Vérifie une métrique et enregistre l'historique
    pub fn check(&mut self, name: &str, value: f32) -> ThresholdStatus {
        // Enregistre dans l'historique
        let entry = self.history.entry(name.to_string()).or_default();
        entry.push(value);
        if entry.len() > self.max_history {
            entry.remove(0);
        }
        
        // Vérifie le seuil approprié
        match name {
            "cpu" => self.thresholds.check_cpu(value),
            "memory" => self.thresholds.check_memory(value),
            "disk" => self.thresholds.check_disk(value),
            "swap" => self.thresholds.check_swap(value),
            _ => {
                // Pour les métriques sans seuil défini, utilise une logique générique
                if value > 90.0 {
                    ThresholdStatus::Exceeded {
                        name: name.to_string(),
                        value,
                        threshold: 90.0,
                        severity: Severity::High,
                    }
                } else {
                    ThresholdStatus::Ok
                }
            }
        }
    }
    
    /// Retourne la moyenne d'une métrique sur l'historique
    pub fn average(&self, name: &str) -> Option<f32> {
        self.history.get(name).map(|values| {
            if values.is_empty() {
                0.0
            } else {
                values.iter().sum::<f32>() / values.len() as f32
            }
        })
    }
    
    /// Retourne la tendance (en hausse, en baisse, stable)
    pub fn trend(&self, name: &str) -> Trend {
        if let Some(values) = self.history.get(name) {
            if values.len() < 2 {
                return Trend::Stable;
            }
            
            let recent: f32 = values.iter().rev().take(5).sum::<f32>() / 5.0f32.min(values.len() as f32);
            let older: f32 = values.iter().rev().skip(5).take(5).sum::<f32>() / 5.0f32.min((values.len().saturating_sub(5)) as f32);
            
            let diff = recent - older;
            let threshold = older * 0.1; // 10% de variation
            
            if diff > threshold {
                Trend::Increasing
            } else if diff < -threshold {
                Trend::Decreasing
            } else {
                Trend::Stable
            }
        } else {
            Trend::Stable
        }
    }
    
    /// Retourne les seuils configurés
    pub fn thresholds(&self) -> &Thresholds {
        &self.thresholds
    }
}

/// Tendance d'une métrique
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Trend {
    Increasing,
    Decreasing,
    Stable,
}

impl Trend {
    pub fn emoji(&self) -> &'static str {
        match self {
            Trend::Increasing => "📈",
            Trend::Decreasing => "📉",
            Trend::Stable => "➡️",
        }
    }
    
    pub fn arrow(&self) -> &'static str {
        match self {
            Trend::Increasing => "↑",
            Trend::Decreasing => "↓",
            Trend::Stable => "→",
        }
    }
}

use colored::Colorize;
