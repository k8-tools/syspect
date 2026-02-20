//! Widgets d'affichage pour syspect
//! 
//! Fournit des widgets réutilisables comme des barres de progression,
//! des graphiques ASCII, et des indicateurs visuels.

use colored::Colorize;

/// Barre de progression horizontale
pub struct ProgressBar {
    value: f32,
    max: f32,
    width: usize,
    filled_char: char,
    empty_char: char,
    color_thresholds: Vec<(f32, colored::Color)>,
}

impl ProgressBar {
    /// Crée une nouvelle barre de progression
    pub fn new(value: f32, max: f32) -> Self {
        Self {
            value: value.min(max),
            max,
            width: 20,
            filled_char: '█',
            empty_char: '░',
            color_thresholds: vec![
                (30.0, colored::Color::Green),
                (70.0, colored::Color::Yellow),
                (90.0, colored::Color::Red),
            ],
        }
    }
    
    /// Définit la largeur
    pub fn width(mut self, width: usize) -> Self {
        self.width = width;
        self
    }
    
    /// Définit les caractères
    pub fn chars(mut self, filled: char, empty: char) -> Self {
        self.filled_char = filled;
        self.empty_char = empty;
        self
    }
    
    /// Définit les seuils de couleur
    pub fn thresholds(mut self, thresholds: Vec<(f32, colored::Color)>) -> Self {
        self.color_thresholds = thresholds;
        self
    }
    
    /// Rend la barre
    pub fn render(&self) -> String {
        let percentage = if self.max > 0.0 {
            (self.value / self.max) * 100.0
        } else {
            0.0
        };
        
        let filled = ((percentage / 100.0) * self.width as f32) as usize;
        let filled = filled.min(self.width);
        let empty = self.width - filled;
        
        let color = self.get_color(percentage);
        
        let filled_str = self.filled_char.to_string()
            .repeat(filled)
            .color(color);
        let empty_str = self.empty_char.to_string()
            .repeat(empty)
            .dimmed();
        
        format!("{}{} {:5.1}%", filled_str, empty_str, percentage)
    }
    
    fn get_color(&self, percentage: f32) -> colored::Color {
        for (threshold, color) in &self.color_thresholds {
            if percentage < *threshold {
                return *color;
            }
        }
        self.color_thresholds.last()
            .map(|(_, c)| *c)
            .unwrap_or(colored::Color::White)
    }
}

/// Graphique ASCII (sparkline)
pub struct Sparkline {
    data: Vec<f32>,
    width: usize,
    height: usize,
    min: f32,
    max: f32,
}

impl Sparkline {
    /// Crée un nouveau sparkline
    pub fn new(data: Vec<f32>) -> Self {
        let max_val = data.iter().copied().fold(0.0f32, f32::max);
        Self {
            data,
            width: 40,
            height: 4,
            min: 0.0,
            max: max_val.max(1.0),
        }
    }
    
    /// Définit les dimensions
    pub fn dimensions(mut self, width: usize, height: usize) -> Self {
        self.width = width;
        self.height = height;
        self
    }
    
    /// Définit l'échelle
    pub fn scale(mut self, min: f32, max: f32) -> Self {
        self.min = min;
        self.max = max;
        self
    }
    
    /// Rend le graphique
    pub fn render(&self) -> String {
        if self.data.is_empty() || self.width == 0 || self.height == 0 {
            return String::new();
        }
        
        let chars = ['▁', '▂', '▃', '▄', '▅', '▆', '▇', '█'];
        let range = self.max - self.min;
        
        // Échantillonne les données pour la largeur
        let step = self.data.len() as f32 / self.width as f32;
        let sampled: Vec<f32> = (0..self.width)
            .map(|i| {
                let idx = (i as f32 * step) as usize;
                self.data.get(idx).copied().unwrap_or(0.0)
            })
            .collect();
        
        // Convertit en caractères
        let line: String = sampled.iter()
            .map(|&v| {
                let normalized = if range > 0.0 {
                    ((v - self.min) / range).clamp(0.0, 1.0)
                } else {
                    0.0
                };
                let idx = (normalized * (chars.len() - 1) as f32) as usize;
                chars[idx]
            })
            .collect();
        
        // Colorise selon la valeur moyenne
        let avg = sampled.iter().sum::<f32>() / sampled.len() as f32;
        let color = if avg < self.max * 0.3 {
            colored::Color::Green
        } else if avg < self.max * 0.7 {
            colored::Color::Yellow
        } else {
            colored::Color::Red
        };
        
        line.color(color).to_string()
    }
}

/// Indicateur de statut (LED)
pub struct StatusIndicator {
    status: Status,
    size: IndicatorSize,
}

#[derive(Debug, Clone, Copy)]
pub enum Status {
    Ok,
    Warning,
    Error,
    Unknown,
}

#[derive(Debug, Clone, Copy)]
pub enum IndicatorSize {
    Small,  // ●
    Medium, // ⬤
    Large,  // 🟢
}

impl StatusIndicator {
    /// Crée un nouvel indicateur
    pub fn new(status: Status) -> Self {
        Self {
            status,
            size: IndicatorSize::Medium,
        }
    }
    
    /// Définit la taille
    pub fn size(mut self, size: IndicatorSize) -> Self {
        self.size = size;
        self
    }
    
    /// Rend l'indicateur
    pub fn render(&self) -> String {
        let (symbol, color) = match (self.status, self.size) {
            (Status::Ok, IndicatorSize::Small) => ("●", colored::Color::Green),
            (Status::Ok, IndicatorSize::Medium) => ("⬤", colored::Color::Green),
            (Status::Ok, IndicatorSize::Large) => ("🟢", colored::Color::Green),
            (Status::Warning, IndicatorSize::Small) => ("●", colored::Color::Yellow),
            (Status::Warning, IndicatorSize::Medium) => ("⬤", colored::Color::Yellow),
            (Status::Warning, IndicatorSize::Large) => ("🟡", colored::Color::Yellow),
            (Status::Error, IndicatorSize::Small) => ("●", colored::Color::Red),
            (Status::Error, IndicatorSize::Medium) => ("⬤", colored::Color::Red),
            (Status::Error, IndicatorSize::Large) => ("🔴", colored::Color::Red),
            (Status::Unknown, _) => ("○", colored::Color::White),
        };
        
        symbol.color(color).to_string()
    }
}

/// Jauge circulaire simplifiée (en ASCII)
pub struct Gauge {
    value: f32,
    max: f32,
    radius: usize,
}

impl Gauge {
    /// Crée une nouvelle jauge
    pub fn new(value: f32, max: f32) -> Self {
        Self {
            value: value.min(max),
            max,
            radius: 5,
        }
    }
    
    /// Définit le rayon
    pub fn radius(mut self, radius: usize) -> Self {
        self.radius = radius.max(3);
        self
    }
    
    /// Rend la jauge
    pub fn render(&self) -> String {
        let percentage = if self.max > 0.0 {
            (self.value / self.max) * 100.0
        } else {
            0.0
        };
        
        let color = if percentage < 30.0 {
            colored::Color::Green
        } else if percentage < 70.0 {
            colored::Color::Yellow
        } else {
            colored::Color::Red
        };
        
        // Simplifié : juste un pourcentage avec couleur
        format!("{:>5.1}%", percentage).color(color).bold().to_string()
    }
}

/// Histogramme horizontal
pub struct Histogram {
    data: Vec<(String, f32)>,
    width: usize,
    bar_char: char,
}

impl Histogram {
    /// Crée un nouvel histogramme
    pub fn new(data: Vec<(String, f32)>) -> Self {
        Self {
            data,
            width: 30,
            bar_char: '█',
        }
    }
    
    /// Définit la largeur
    pub fn width(mut self, width: usize) -> Self {
        self.width = width;
        self
    }
    
    /// Rend l'histogramme
    pub fn render(&self) -> String {
        if self.data.is_empty() {
            return String::new();
        }
        
        let max_val = self.data.iter()
            .map(|(_, v)| *v)
            .fold(0.0f32, f32::max)
            .max(1.0);
        
        let max_label_len = self.data.iter()
            .map(|(l, _)| l.len())
            .max()
            .unwrap_or(0);
        
        let mut lines = Vec::new();
        
        for (label, value) in &self.data {
            let bar_len = ((*value / max_val) * self.width as f32) as usize;
            let bar = self.bar_char.to_string().repeat(bar_len);
            
            let color = if *value < max_val * 0.3 {
                colored::Color::Green
            } else if *value < max_val * 0.7 {
                colored::Color::Yellow
            } else {
                colored::Color::Red
            };
            
            let line = format!(
                "{:>width$} │{} {:>6.1}%",
                label,
                bar.color(color),
                (*value / max_val) * 100.0,
                width = max_label_len
            );
            
            lines.push(line);
        }
        
        lines.join("\n")
    }
}

/// Panneau d'information
pub struct InfoPanel {
    title: String,
    items: Vec<(String, String)>,
    width: usize,
}

impl InfoPanel {
    /// Crée un nouveau panneau
    pub fn new(title: impl Into<String>) -> Self {
        Self {
            title: title.into(),
            items: Vec::new(),
            width: 40,
        }
    }
    
    /// Ajoute un élément
    pub fn add_item(mut self, label: impl Into<String>, value: impl Into<String>) -> Self {
        self.items.push((label.into(), value.into()));
        self
    }
    
    /// Définit la largeur
    pub fn width(mut self, width: usize) -> Self {
        self.width = width;
        self
    }
    
    /// Rend le panneau
    pub fn render(&self) -> String {
        let mut lines = Vec::new();
        
        // Titre
        let title_line = format!("┌─ {} {}─┐", 
            self.title,
            "─".repeat(self.width.saturating_sub(self.title.len() + 4))
        );
        lines.push(title_line.cyan().bold().to_string());
        
        // Contenu
        for (label, value) in &self.items {
            let line = format!("│ {:<label_width$} : {:<value_width$} │",
                label.dimmed(),
                value,
                label_width = self.width / 2 - 2,
                value_width = self.width / 2 - 1
            );
            lines.push(line);
        }
        
        // Bordure inférieure
        let bottom = format!("└{}┘", "─".repeat(self.width));
        lines.push(bottom.cyan().to_string());
        
        lines.join("\n")
    }
}

/// Fonctions utilitaires pour créer rapidement des widgets
pub mod quick {
    use super::*;
    
    /// Crée une barre de progression simple
    pub fn bar(value: f32, max: f32) -> String {
        ProgressBar::new(value, max).render()
    }
    
    /// Crée un indicateur de statut
    pub fn status(ok: bool) -> String {
        let indicator = if ok {
            StatusIndicator::new(Status::Ok)
        } else {
            StatusIndicator::new(Status::Error)
        };
        indicator.render()
    }
    
    /// Crée un sparkline
    pub fn spark(data: Vec<f32>) -> String {
        Sparkline::new(data).render()
    }
}
