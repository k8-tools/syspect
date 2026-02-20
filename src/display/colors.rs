//! Gestion des couleurs pour syspect
//! 
//! Fournit des utilitaires pour colorer la sortie console
//! de manière cohérente.

use colored::{Color, ColoredString, Colorize};

/// Palette de couleurs pour l'application
pub struct ColorTheme {
    pub primary: Color,
    pub secondary: Color,
    pub success: Color,
    pub warning: Color,
    pub error: Color,
    pub info: Color,
    pub muted: Color,
}

impl Default for ColorTheme {
    fn default() -> Self {
        Self {
            primary: Color::Cyan,
            secondary: Color::Blue,
            success: Color::Green,
            warning: Color::Yellow,
            error: Color::Red,
            info: Color::BrightBlue,
            muted: Color::BrightBlack,
        }
    }
}

impl ColorTheme {
    /// Thème sombre (par défaut)
    pub fn dark() -> Self {
        Self::default()
    }
    
    /// Thème clair
    pub fn light() -> Self {
        Self {
            primary: Color::Blue,
            secondary: Color::Cyan,
            success: Color::Green,
            warning: Color::Yellow,
            error: Color::Red,
            info: Color::Blue,
            muted: Color::Black,
        }
    }
    
    /// Thème haute visibilité
    pub fn high_contrast() -> Self {
        Self {
            primary: Color::White,
            secondary: Color::BrightWhite,
            success: Color::BrightGreen,
            warning: Color::BrightYellow,
            error: Color::BrightRed,
            info: Color::BrightCyan,
            muted: Color::White,
        }
    }
}

/// Applique une couleur selon le niveau d'utilisation
pub fn color_by_usage(usage: f32) -> Color {
    match usage {
        u if u < 30.0 => Color::Green,
        u if u < 70.0 => Color::Yellow,
        u if u < 90.0 => Color::BrightYellow,
        _ => Color::Red,
    }
}

/// Applique une couleur selon l'état d'un processus
pub fn color_by_status(status: &str) -> Color {
    match status.to_lowercase().as_str() {
        "running" => Color::Green,
        "sleeping" => Color::Blue,
        "stopped" => Color::Yellow,
        "zombie" => Color::Red,
        "dead" => Color::BrightRed,
        _ => Color::White,
    }
}

/// Colorise un pourcentage
pub fn colorize_percentage(value: f32) -> ColoredString {
    let color = color_by_usage(value);
    format!("{:.1}%", value).color(color)
}

/// Colorise une taille en bytes
pub fn colorize_bytes(bytes: u64) -> ColoredString {
    let formatted = crate::utils::format_bytes(bytes);
    
    // Colorise selon la taille
    let color = match bytes {
        b if b < 1024 * 1024 => Color::Green,        // < 1 MB
        b if b < 1024 * 1024 * 100 => Color::Yellow, // < 100 MB
        b if b < 1024 * 1024 * 1024 => Color::BrightYellow, // < 1 GB
        _ => Color::Red,                             // >= 1 GB
    };
    
    formatted.color(color)
}

/// Colorise un PID
pub fn colorize_pid(pid: u32) -> ColoredString {
    match pid {
        p if p < 100 => pid.to_string().bright_red().bold(),      // Processus système critique
        p if p < 1000 => pid.to_string().yellow(),                // Processus système
        _ => pid.to_string().normal(),
    }
}

/// Colorise un nom de processus
pub fn colorize_process_name(name: &str) -> ColoredString {
    use crate::utils::helpers::get_icon_for_type;
    
    let icon = get_icon_for_type(name);
    format!("{} {}", icon, name).cyan().bold()
}

/// Colorise un nom d'utilisateur
pub fn colorize_user(user: &str) -> ColoredString {
    match user {
        "root" => user.red().bold(),
        "system" => user.yellow(),
        _ => user.normal(),
    }
}

/// Retourne une barre de progression colorée
pub fn colored_bar(percentage: f32, width: usize) -> String {
    let filled = ((percentage / 100.0) * width as f32) as usize;
    let filled = filled.min(width);
    let empty = width - filled;
    
    let color = color_by_usage(percentage);
    
    let filled_char = "█".to_string().color(color);
    let empty_char = "░".dimmed();
    
    format!("{}{}", 
        filled_char.to_string().repeat(filled),
        empty_char.to_string().repeat(empty)
    )
}

/// Styles de texte prédéfinis
pub mod styles {
    use super::*;
    
    pub fn header(text: impl AsRef<str>) -> ColoredString {
        text.as_ref().bold().underline().color(Color::Cyan)
    }
    
    pub fn label(text: impl AsRef<str>) -> ColoredString {
        text.as_ref().dimmed()
    }
    
    pub fn value(text: impl AsRef<str>) -> ColoredString {
        text.as_ref().normal()
    }
    
    pub fn success(text: impl AsRef<str>) -> ColoredString {
        text.as_ref().green()
    }
    
    pub fn error(text: impl AsRef<str>) -> ColoredString {
        text.as_ref().red()
    }
    
    pub fn warning(text: impl AsRef<str>) -> ColoredString {
        text.as_ref().yellow()
    }
    
    pub fn info(text: impl AsRef<str>) -> ColoredString {
        text.as_ref().blue()
    }
}

/// Désactive les couleurs (pour la redirection)
pub fn disable_colors() {
    colored::control::set_override(false);
}

/// Active les couleurs
pub fn enable_colors() {
    colored::control::set_override(true);
}

/// Vérifie si les couleurs sont supportées
pub fn colors_enabled() -> bool {
    colored::control::SHOULD_COLORIZE.should_colorize()
}
