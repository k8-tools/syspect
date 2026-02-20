//! Gestion de la configuration utilisateur
//! 
//! Ce module gère le chargement et la sauvegarde de la configuration
//! dans ~/.config/syspect/config.toml

use serde::{Deserialize, Serialize};
use std::path::PathBuf;
use anyhow::{Result, Context};

/// Configuration principale de syspect
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Config {
    /// Configuration générale
    pub general: GeneralConfig,
    
    /// Configuration des alertes
    pub alerts: AlertConfig,
    
    /// Configuration de l'affichage
    pub display: DisplayConfig,
    
    /// Configuration des collecteurs
    pub collectors: CollectorConfig,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GeneralConfig {
    /// Intervalle de rafraîchissement par défaut (en secondes)
    #[serde(default = "default_refresh_interval")]
    pub refresh_interval: u64,
    
    /// Format de sortie par défaut
    #[serde(default = "default_output_format")]
    pub output_format: String,
    
    /// Activer les couleurs
    #[serde(default = "default_true")]
    pub enable_colors: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AlertConfig {
    /// Seuil d'alerte CPU (pourcentage)
    #[serde(default = "default_cpu_threshold")]
    pub cpu_threshold: f32,
    
    /// Seuil d'alerte mémoire (pourcentage)
    #[serde(default = "default_mem_threshold")]
    pub memory_threshold: f32,
    
    /// Seuil d'alerte disque (pourcentage)
    #[serde(default = "default_disk_threshold")]
    pub disk_threshold: f32,
    
    /// Activer les notifications desktop
    #[serde(default = "default_true")]
    pub desktop_notifications: bool,
    
    /// Délai entre les alertes (en secondes)
    #[serde(default = "default_alert_cooldown")]
    pub cooldown_seconds: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DisplayConfig {
    /// Nombre de processus à afficher par défaut
    #[serde(default = "default_process_count")]
    pub process_count: usize,
    
    /// Unité de taille (bytes, human)
    #[serde(default = "default_size_unit")]
    pub size_unit: String,
    
    /// Thème de couleur
    #[serde(default = "default_color_theme")]
    pub color_theme: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CollectorConfig {
    /// Inclure les processus système
    #[serde(default = "default_false")]
    pub include_system_processes: bool,
    
    /// Historique des métriques (nombre de points)
    #[serde(default = "default_history_size")]
    pub history_size: usize,
}

// Valeurs par défaut
fn default_refresh_interval() -> u64 { 2 }
fn default_output_format() -> String { "table".to_string() }
fn default_true() -> bool { true }
fn default_false() -> bool { false }
fn default_cpu_threshold() -> f32 { 80.0 }
fn default_mem_threshold() -> f32 { 90.0 }
fn default_disk_threshold() -> f32 { 90.0 }
fn default_alert_cooldown() -> u64 { 300 }
fn default_process_count() -> usize { 20 }
fn default_size_unit() -> String { "human".to_string() }
fn default_color_theme() -> String { "default".to_string() }
fn default_history_size() -> usize { 100 }

impl Default for Config {
    fn default() -> Self {
        Self {
            general: GeneralConfig {
                refresh_interval: default_refresh_interval(),
                output_format: default_output_format(),
                enable_colors: default_true(),
            },
            alerts: AlertConfig {
                cpu_threshold: default_cpu_threshold(),
                memory_threshold: default_mem_threshold(),
                disk_threshold: default_disk_threshold(),
                desktop_notifications: default_true(),
                cooldown_seconds: default_alert_cooldown(),
            },
            display: DisplayConfig {
                process_count: default_process_count(),
                size_unit: default_size_unit(),
                color_theme: default_color_theme(),
            },
            collectors: CollectorConfig {
                include_system_processes: default_false(),
                history_size: default_history_size(),
            },
        }
    }
}

impl Config {
    /// Charge la configuration depuis le fichier
    pub fn load() -> Result<Self> {
        let config_path = Self::config_path()?;
        
        if !config_path.exists() {
            tracing::info!("Fichier de configuration non trouvé, utilisation des valeurs par défaut");
            let config = Self::default();
            config.save()?; // Crée le fichier avec les valeurs par défaut
            return Ok(config);
        }
        
        let content = std::fs::read_to_string(&config_path)
            .with_context(|| format!("Impossible de lire {}", config_path.display()))?;
        
        let config: Config = toml::from_str(&content)
            .with_context(|| "Erreur de parsing du fichier de configuration")?;
        
        Ok(config)
    }
    
    /// Sauvegarde la configuration dans le fichier
    pub fn save(&self) -> Result<()> {
        let config_path = Self::config_path()?;
        
        // Crée le répertoire de configuration s'il n'existe pas
        if let Some(parent) = config_path.parent() {
            std::fs::create_dir_all(parent)
                .with_context(|| format!("Impossible de créer {}", parent.display()))?;
        }
        
        let content = toml::to_string_pretty(self)
            .with_context(|| "Erreur de sérialisation de la configuration")?;
        
        std::fs::write(&config_path, content)
            .with_context(|| format!("Impossible d'écrire {}", config_path.display()))?;
        
        Ok(())
    }
    
    /// Retourne le chemin du fichier de configuration
    pub fn config_path() -> Result<PathBuf> {
        let config_dir = dirs::config_dir()
            .context("Impossible de trouver le répertoire de configuration")?;
        
        Ok(config_dir.join("syspect").join("config.toml"))
    }
    
    /// Crée une nouvelle configuration avec des valeurs personnalisées
    pub fn with_custom_values(
        cpu_threshold: Option<f32>,
        memory_threshold: Option<f32>,
        refresh_interval: Option<u64>,
    ) -> Self {
        let mut config = Self::default();
        
        if let Some(threshold) = cpu_threshold {
            config.alerts.cpu_threshold = threshold;
        }
        
        if let Some(threshold) = memory_threshold {
            config.alerts.memory_threshold = threshold;
        }
        
        if let Some(interval) = refresh_interval {
            config.general.refresh_interval = interval;
        }
        
        config
    }
}
