//! Fonctions utilitaires diverses

use std::collections::HashMap;

/// Parse une chaîne de filtres au format "clé=valeur,clé2=valeur2"
pub fn parse_filter_string(filter: &str) -> HashMap<String, String> {
    let mut result = HashMap::new();
    
    for part in filter.split(',') {
        if let Some((key, value)) = part.split_once('=') {
            result.insert(key.trim().to_string(), value.trim().to_string());
        }
    }
    
    result
}

/// Tronque une chaîne si elle dépasse la longueur maximale
pub fn truncate_string(s: &str, max_len: usize) -> String {
    if s.len() <= max_len {
        s.to_string()
    } else {
        format!("{}...", &s[..max_len.saturating_sub(3)])
    }
}

/// Convertit un état de processus en chaîne lisible
pub fn format_process_state(state: &str) -> String {
    match state {
        "Running" => "▶ Running".to_string(),
        "Sleeping" => "💤 Sleeping".to_string(),
        "Stopped" => "⏹ Stopped".to_string(),
        "Zombie" => "💀 Zombie".to_string(),
        "Dead" => "☠️ Dead".to_string(),
        _ => format!("❓ {}", state),
    }
}

/// Formate une durée en secondes en format lisible
pub fn format_uptime(seconds: u64) -> String {
    let days = seconds / 86400;
    let hours = (seconds % 86400) / 3600;
    let minutes = (seconds % 3600) / 60;
    let secs = seconds % 60;
    
    if days > 0 {
        format!("{}j {}h {}m {}s", days, hours, minutes, secs)
    } else if hours > 0 {
        format!("{}h {}m {}s", hours, minutes, secs)
    } else if minutes > 0 {
        format!("{}m {}s", minutes, secs)
    } else {
        format!("{}s", secs)
    }
}

/// Vérifie si une valeur dépasse un seuil
pub fn check_threshold(value: f32, threshold: f32) -> bool {
    value >= threshold
}

/// Génère un identifiant unique simple
pub fn generate_id() -> String {
    use std::time::{SystemTime, UNIX_EPOCH};
    let timestamp = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_millis();
    format!("syspect-{}", timestamp)
}

/// Retourne une icône selon le type de fichier/processus
pub fn get_icon_for_type(name: &str) -> &'static str {
    match name.to_lowercase().as_str() {
        n if n.contains("firefox") || n.contains("chrome") || n.contains("browser") => "🌐",
        n if n.contains("code") || n.contains("vim") || n.contains("emacs") || n.contains("nano") => "📝",
        n if n.contains("terminal") || n.contains("bash") || n.contains("zsh") || n.contains("fish") => "💻",
        n if n.contains("rust") || n.contains("cargo") || n.contains("rustc") => "🦀",
        n if n.contains("python") || n.contains("python3") => "🐍",
        n if n.contains("node") || n.contains("npm") => "🟢",
        n if n.contains("docker") || n.contains("containerd") => "🐳",
        n if n.contains("systemd") || n.contains("init") => "⚙️",
        n if n.contains("ssh") || n.contains("sshd") => "🔐",
        n if n.contains("mysql") || n.contains("postgres") || n.contains("mongo") => "🗄️",
        _ => "📦",
    }
}
