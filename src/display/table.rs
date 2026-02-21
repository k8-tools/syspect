//! Affichage tabulaire pour syspect
//! 
//! Fournit des outils pour créer des tables formatées avec bordures
//! et alignement automatique.

use colored::Colorize;
use std::fmt::Display;

/// Style de bordure pour les tables
#[derive(Debug, Clone, Copy)]
pub enum BorderStyle {
    Simple,    // ─ │ ┌ ┐ └ ┘ ├ ┤ ┬ ┴ ┼
    Double,    // ═ ║ ╔ ╗ ╚ ╝ ╠ ╣ ╦ ╩ ╬
    Rounded,   // ─ │ ╭ ╮ ╰ ╯ ├ ┤ ┬ ┴ ┼
    Minimal,   // - | + + + + + + + + +
    None,      // Pas de bordure
}

/// Alignement des cellules
#[derive(Debug, Clone, Copy)]
pub enum Alignment {
    Left,
    Center,
    Right,
}

/// Cellule d'une table
#[derive(Debug, Clone)]
pub struct Cell {
    pub content: String,
    pub alignment: Alignment,
    pub color: Option<colored::Color>,
    pub bold: bool,
}

impl Cell {
    pub fn new(content: impl Display) -> Self {
        Self {
            content: content.to_string(),
            alignment: Alignment::Left,
            color: None,
            bold: false,
        }
    }
    
    pub fn aligned(mut self, alignment: Alignment) -> Self {
        self.alignment = alignment;
        self
    }
    
    pub fn colored(mut self, color: colored::Color) -> Self {
        self.color = Some(color);
        self
    }
    
    pub fn bold(mut self) -> Self {
        self.bold = true;
        self
    }
    
    pub fn right(self) -> Self {
        self.aligned(Alignment::Right)
    }
    
    pub fn center(self) -> Self {
        self.aligned(Alignment::Center)
    }
    
    fn format(&self, width: usize) -> String {
        let content = if self.bold {
            self.content.bold().to_string()
        } else {
            self.content.clone()
        };
        
        let content = if let Some(color) = self.color {
            content.color(color).to_string()
        } else {
            content
        };
        
        match self.alignment {
            Alignment::Left => format!("{:<width$}", content, width = width),
            Alignment::Center => format!("{:^width$}", content, width = width),
            Alignment::Right => format!("{:>width$}", content, width = width),
        }
    }
}

/// Table formatée
pub struct Table {
    headers: Vec<Cell>,
    rows: Vec<Vec<Cell>>,
    border_style: BorderStyle,
    padding: usize,
    column_widths: Vec<usize>,
}

impl Table {
    /// Crée une nouvelle table
    pub fn new(headers: Vec<Cell>) -> Self {
        let column_widths = headers.iter().map(|h| h.content.len()).collect();
        
        Self {
            headers,
            rows: Vec::new(),
            border_style: BorderStyle::Simple,
            padding: 1,
            column_widths,
        }
    }
    
    /// Définit le style de bordure
    pub fn with_border_style(mut self, style: BorderStyle) -> Self {
        self.border_style = style;
        self
    }
    
    /// Définit le padding
    pub fn with_padding(mut self, padding: usize) -> Self {
        self.padding = padding;
        self
    }
    
    /// Ajoute une ligne
    pub fn add_row(&mut self, cells: Vec<Cell>) {
        // Met à jour les largeurs de colonnes
        for (i, cell) in cells.iter().enumerate() {
            if i < self.column_widths.len() {
                self.column_widths[i] = self.column_widths[i].max(cell.content.len());
            }
        }
        
        self.rows.push(cells);
    }
    
    /// Ajoute une ligne de séparation
    pub fn add_separator(&mut self) {
        // Les séparateurs sont gérés automatiquement
    }
    
    /// Rend la table en chaîne de caractères
    pub fn render(&self) -> String {
        let mut result = String::new();
        
        // Bordure supérieure
        result.push_str(&self.render_horizontal_line(true));
        result.push('\n');
        
        // En-têtes
        result.push_str(&self.render_row(&self.headers, true));
        result.push('\n');
        
        // Séparateur
        result.push_str(&self.render_horizontal_line(false));
        result.push('\n');
        
        // Lignes
        for (i, row) in self.rows.iter().enumerate() {
            result.push_str(&self.render_row(row, false));
            if i < self.rows.len() - 1 {
                result.push('\n');
            }
        }
        
        // Bordure inférieure
        if !self.rows.is_empty() {
            result.push('\n');
            result.push_str(&self.render_horizontal_line(true));
        }
        
        result
    }
    
    fn render_horizontal_line(&self, is_edge: bool) -> String {
        let chars = self.get_border_chars();
        let mut line = String::new();
        
        line.push(if is_edge { chars.top_left } else { chars.middle_left });
        
        for (i, width) in self.column_widths.iter().enumerate() {
            line.push_str(&chars.horizontal.to_string().repeat(width + self.padding * 2));
            
            if i < self.column_widths.len() - 1 {
                line.push(if is_edge { chars.top_cross } else { chars.middle_cross });
            }
        }
        
        line.push(if is_edge { chars.top_right } else { chars.middle_right });
        
        line
    }
    
    fn render_row(&self, cells: &[Cell], _is_header: bool) -> String {
        let chars = self.get_border_chars();
        let mut line = String::new();
        
        line.push(chars.vertical);
        
        for (i, cell) in cells.iter().enumerate() {
            if i < self.column_widths.len() {
                let width = self.column_widths[i];
                let padding = " ".repeat(self.padding);
                line.push_str(&padding);
                line.push_str(&cell.format(width));
                line.push_str(&padding);
            }
            
            line.push(chars.vertical);
        }
        
        line
    }
    
    fn get_border_chars(&self) -> BorderChars {
        match self.border_style {
            BorderStyle::Simple => BorderChars {
                horizontal: '─',
                vertical: '│',
                top_left: '┌',
                top_right: '┐',
                bottom_left: '└',
                bottom_right: '┘',
                middle_left: '├',
                middle_right: '┤',
                top_cross: '┬',
                bottom_cross: '┴',
                middle_cross: '┼',
            },
            BorderStyle::Double => BorderChars {
                horizontal: '═',
                vertical: '║',
                top_left: '╔',
                top_right: '╗',
                bottom_left: '╚',
                bottom_right: '╝',
                middle_left: '╠',
                middle_right: '╣',
                top_cross: '╦',
                bottom_cross: '╩',
                middle_cross: '╬',
            },
            BorderStyle::Rounded => BorderChars {
                horizontal: '─',
                vertical: '│',
                top_left: '╭',
                top_right: '╮',
                bottom_left: '╰',
                bottom_right: '╯',
                middle_left: '├',
                middle_right: '┤',
                top_cross: '┬',
                bottom_cross: '┴',
                middle_cross: '┼',
            },
            BorderStyle::Minimal => BorderChars {
                horizontal: '-',
                vertical: '|',
                top_left: '+',
                top_right: '+',
                bottom_left: '+',
                bottom_right: '+',
                middle_left: '+',
                middle_right: '+',
                top_cross: '+',
                bottom_cross: '+',
                middle_cross: '+',
            },
            BorderStyle::None => BorderChars {
                horizontal: ' ',
                vertical: ' ',
                top_left: ' ',
                top_right: ' ',
                bottom_left: ' ',
                bottom_right: ' ',
                middle_left: ' ',
                middle_right: ' ',
                top_cross: ' ',
                bottom_cross: ' ',
                middle_cross: ' ',
            },
        }
    }
}

struct BorderChars {
    horizontal: char,
    vertical: char,
    top_left: char,
    top_right: char,
    bottom_left: char,
    bottom_right: char,
    middle_left: char,
    middle_right: char,
    top_cross: char,
    bottom_cross: char,
    middle_cross: char,
}

impl Display for Table {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.render())
    }
}

/// Crée une table simple avec des en-têtes
pub fn simple_table(headers: &[&str], rows: &[Vec<String>]) -> Table {
    let header_cells: Vec<Cell> = headers.iter()
        .map(|h| Cell::new(*h).bold())
        .collect();
    
    let mut table = Table::new(header_cells);
    
    for row in rows {
        let cells: Vec<Cell> = row.iter().map(|c| Cell::new(c)).collect();
        table.add_row(cells);
    }
    
    table
}

/// Crée une table de processus
pub fn process_table(processes: &[crate::collectors::process::ProcessMetrics]) -> Table {
    let headers = vec![
        Cell::new("PID").bold().center(),
        Cell::new("Nom").bold(),
        Cell::new("CPU%").bold().right(),
        Cell::new("MEM%").bold().right(),
        Cell::new("Utilisateur").bold(),
        Cell::new("État").bold(),
    ];
    
    let mut table = Table::new(headers).with_border_style(BorderStyle::Simple);
    
    for proc in processes.iter().take(20) { // Limite à 20 processus
        use crate::display::colors::*;
        
        let cells = vec![
            Cell::new(colorize_pid(proc.pid)).center(),
            Cell::new(colorize_process_name(&proc.name)),
            Cell::new(colorize_percentage(proc.cpu_usage)).right(),
            Cell::new(colorize_percentage(proc.memory_percent)).right(),
            Cell::new(colorize_user(&proc.user)),
            Cell::new(format_process_status(&proc.status)).center(),
        ];
        
        table.add_row(cells);
    }
    
    table
}

fn format_process_status(status: &crate::collectors::process::ProcessStatus) -> String {
    use colored::Colorize;
    
    match status {
        crate::collectors::process::ProcessStatus::Running => "▶ Running".green().to_string(),
        crate::collectors::process::ProcessStatus::Sleeping => "💤 Sleeping".blue().to_string(),
        crate::collectors::process::ProcessStatus::Stopped => "⏹ Stopped".yellow().to_string(),
        crate::collectors::process::ProcessStatus::Zombie => "💀 Zombie".red().to_string(),
        crate::collectors::process::ProcessStatus::Dead => "☠️ Dead".bright_red().to_string(),
        crate::collectors::process::ProcessStatus::Unknown(s) => format!("❓ {}", s),
    }
}
