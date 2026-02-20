//! Module d'affichage pour syspect
//! 
//! Fournit des outils pour afficher les métriques de manière formatée
//! et colorée dans la console.

pub mod table;
pub mod tui;
pub mod colors;
pub mod widgets;

use colored::Colorize;

/// Trait pour les éléments affichables
pub trait Displayable {
    /// Affiche l'élément dans la console
    fn display(&self);
    
    /// Retourne une représentation formatée
    fn format(&self) -> String;
}

/// Niveau d'importance pour la coloration
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Importance {
    Info,
    Success,
    Warning,
    Error,
    Critical,
}

impl Importance {
    /// Applique la couleur appropriée à un texte
    pub fn colorize(&self, text: impl AsRef<str>) -> String {
        match self {
            Importance::Info => text.as_ref().blue().to_string(),
            Importance::Success => text.as_ref().green().to_string(),
            Importance::Warning => text.as_ref().yellow().to_string(),
            Importance::Error => text.as_ref().red().to_string(),
            Importance::Critical => text.as_ref().red().bold().to_string(),
        }
    }
    
    /// Retourne l'emoji associé
    pub fn emoji(&self) -> &'static str {
        match self {
            Importance::Info => "ℹ️",
            Importance::Success => "✅",
            Importance::Warning => "⚠️",
            Importance::Error => "❌",
            Importance::Critical => "🚨",
        }
    }
}

/// Formate un titre de section
pub fn format_section_title(title: &str) -> String {
    format!("\n{}\n{}\n", 
        title.bold().underline(),
        "─".repeat(title.len()).dimmed()
    )
}

/// Formate une paire clé-valeur
pub fn format_key_value(key: &str, value: impl AsRef<str>) -> String {
    format!("{}: {}", key.dimmed(), value.as_ref())
}

/// Affiche une bannière de l'application
pub fn print_banner() {
    let banner = r#"
   _____ __  ______  ________  __________ ___________
  / ___// / / / __ \/_  __/ / / / ____/ //_/ ____/   |
  \__ \/ /_/ / /_/ / / / / /_/ / __/ / ,< / /   / /| |
 ___/ / __  / ____/ / / / __  / /___/ /| / /___/ ___ |
/____/_/ /_/_/     /_/ /_/ /_/_____/_/ |_\____/_/  |_|"#;
    
    println!("{}", banner.cyan().bold());
    println!("{}\n", "  v0.1.0 - Outil d'inspection système".dimmed());
}

/// Affiche un message d'aide rapide
pub fn print_quick_help() {
    println!("{}", "Utilisation:".bold());
    println!("  syspect {}        - Liste des processus", "ps".green());
    println!("  syspect {}       - Surveillance interactive", "top".green());
    println!("  syspect {}      - Analyse des disques", "disk".green());
    println!("  syspect {}       - Monitoring réseau", "net".green());
    println!("  syspect {} <pid> - Détails d'un processus", "process".green());
    println!("  syspect {}     - Générer un rapport", "report".green());
    println!("  syspect {}     - Configuration des alertes", "alert".green());
    println!();
    println!("{} pour plus d'informations", "syspect --help".cyan());
}
