//! Gestionnaire de notifications pour syspect
//! 
//! Fournit des fonctionnalités pour envoyer des notifications
//! sur le bureau et dans la console.

use super::{AlertEvent, AlertLevel};
use crate::utils::errors::{Result, SyspectError};
use notify_rust::Notification;

/// Gestionnaire de notifications
pub struct NotificationManager {
    desktop_enabled: bool,
    sound_enabled: bool,
    console_enabled: bool,
}

impl NotificationManager {
    /// Crée un nouveau gestionnaire de notifications
    pub fn new(desktop_enabled: bool) -> Result<Self> {
        Ok(Self {
            desktop_enabled,
            sound_enabled: false, // Désactivé par défaut
            console_enabled: true,  // Toujours activé
        })
    }
    
    /// Active/désactive les notifications desktop
    pub fn set_desktop_enabled(&mut self, enabled: bool) {
        self.desktop_enabled = enabled;
    }
    
    /// Active/désactive le son
    pub fn set_sound_enabled(&mut self, enabled: bool) {
        self.sound_enabled = enabled;
    }
    
    /// Envoie une notification
    pub fn notify(&self, alert: &AlertEvent) -> Result<()> {
        // Notification console (toujours)
        if self.console_enabled {
            self.notify_console(alert);
        }
        
        // Notification desktop
        if self.desktop_enabled {
            self.notify_desktop(alert)?;
        }
        
        // Son (optionnel)
        if self.sound_enabled {
            self.play_sound(alert);
        }
        
        Ok(())
    }
    
    /// Notification dans la console
    fn notify_console(&self, alert: &AlertEvent) {
        use colored::Colorize;
        
        let icon = alert.level.emoji();
        let level_str = match alert.level {
            AlertLevel::Info => "INFO".blue(),
            AlertLevel::Warning => "WARNING".yellow().bold(),
            AlertLevel::Critical => "CRITICAL".red().bold(),
        };
        
        eprintln!("\n{} [{}] {} - {}",
            icon,
            level_str,
            alert.timestamp.dimmed(),
            alert.message
        );
        
        // Beep pour les alertes critiques
        if alert.level == AlertLevel::Critical {
            eprint!("\x07"); // Bell character
        }
    }
    
    /// Notification sur le bureau
    fn notify_desktop(&self, alert: &AlertEvent) -> Result<()> {
        let urgency = match alert.level {
            AlertLevel::Info => notify_rust::Urgency::Low,
            AlertLevel::Warning => notify_rust::Urgency::Normal,
            AlertLevel::Critical => notify_rust::Urgency::Critical,
        };
        
        let icon = match alert.alert_type {
            super::AlertType::CpuHigh => "cpu",
            super::AlertType::MemoryHigh => "memory",
            super::AlertType::DiskFull => "drive-harddisk",
            super::AlertType::ProcessZombie => "process-stop",
            super::AlertType::NetworkError => "network-error",
        };
        
        Notification::new()
            .summary(&format!("Syspect Alert: {}", alert.alert_type))
            .body(&alert.message)
            .icon(icon)
            .urgency(urgency)
            .timeout(match alert.level {
                AlertLevel::Info => notify_rust::Timeout::Milliseconds(5000),
                AlertLevel::Warning => notify_rust::Timeout::Milliseconds(10000),
                AlertLevel::Critical => notify_rust::Timeout::Never,
            })
            .show()
            .map_err(|e| SyspectError::SystemError(std::io::Error::new(
                std::io::ErrorKind::Other,
                format!("Erreur de notification: {}", e)
            )))?;
        
        Ok(())
    }
    
    /// Joue un son d'alerte (simplifié)
    fn play_sound(&self, alert: &AlertEvent) {
        // Sur Linux, pourrait utiliser paplay ou aplay
        // Pour l'instant, juste un beep console
        match alert.level {
            AlertLevel::Critical => eprint!("\x07\x07\x07"), // Triple beep
            AlertLevel::Warning => eprint!("\x07"),           // Simple beep
            _ => {}
        }
    }
    
    /// Envoie une notification de test
    pub fn send_test(&self) -> Result<()> {
        let test_alert = AlertEvent {
            alert_type: super::AlertType::CpuHigh,
            level: AlertLevel::Info,
            message: "Ceci est une notification de test".to_string(),
            timestamp: crate::utils::current_timestamp(),
            value: Some(50.0),
            threshold: Some(80.0),
        };
        
        self.notify(&test_alert)
    }
    
    /// Envoie une notification personnalisée
    pub fn send_custom(
        &self,
        title: &str,
        message: &str,
        level: AlertLevel,
    ) -> Result<()> {
        let alert = AlertEvent {
            alert_type: super::AlertType::CpuHigh, // Type générique
            level,
            message: format!("{}: {}", title, message),
            timestamp: crate::utils::current_timestamp(),
            value: None,
            threshold: None,
        };
        
        self.notify(&alert)
    }
}

/// Notifications de type "toast" (courtes et discrètes)
pub struct ToastNotifier;

impl ToastNotifier {
    /// Affiche un toast dans la console
    pub fn show(message: &str, duration_ms: u64) {
        use colored::Colorize;
        
        let line = format!("─").repeat(message.len() + 4);
        println!("\n┌{}┐", line);
        println!("│  {}  │", message.cyan().bold());
        println!("└{}┘", line);
        
        if duration_ms > 0 {
            std::thread::sleep(std::time::Duration::from_millis(duration_ms));
        }
    }
    
    /// Affiche un succès
    pub fn success(message: &str) {
        use colored::Colorize;
        Self::show(&format!("✅ {}", message.green()), 0);
    }
    
    /// Affiche une erreur
    pub fn error(message: &str) {
        use colored::Colorize;
        Self::show(&format!("❌ {}", message.red()), 0);
    }
    
    /// Affiche un avertissement
    pub fn warning(message: &str) {
        use colored::Colorize;
        Self::show(&format!("⚠️  {}", message.yellow()), 0);
    }
    
    /// Affiche une info
    pub fn info(message: &str) {
        use colored::Colorize;
        Self::show(&format!("ℹ️  {}", message.blue()), 0);
    }
}
