//! Générateur de rapports pour syspect
//! 
//! Fournit des fonctionnalités pour créer des rapports complets
//! et formatés du système.

use super::{Exporter, SystemSnapshot};
use crate::utils::errors::{Result, SyspectError};
use crate::display::table::{Table, Cell, BorderStyle};
use colored::Colorize;
use std::fs;
use std::io::Write;
use std::path::Path;

/// Générateur de rapports textuels
pub struct ReportGenerator;

impl ReportGenerator {
    /// Crée un nouveau générateur
    pub fn new() -> Self {
        Self
    }
    
    /// Génère un rapport complet en texte
    pub fn generate_text_report(&self, snapshot: &SystemSnapshot) -> String {
        let mut report = String::new();
        
        // En-tête
        report.push_str(&self.format_header(snapshot));
        
        // Section CPU
        report.push_str(&self.format_cpu_section(&snapshot.cpu));
        
        // Section Mémoire
        report.push_str(&self.format_memory_section(&snapshot.memory));
        
        // Section Disque
        report.push_str(&self.format_disk_section(&snapshot.disk));
        
        // Section Réseau
        report.push_str(&self.format_network_section(&snapshot.network));
        
        // Section Processus
        report.push_str(&self.format_process_section(&snapshot.processes));
        
        // Pied de page
        report.push_str(&self.format_footer());
        
        report
    }
    
    fn format_header(&self, snapshot: &SystemSnapshot) -> String {
        format!(r#"
╔══════════════════════════════════════════════════════════════════╗
║                    SYSTÈME REPORT - syspect v0.1.0                ║
╚══════════════════════════════════════════════════════════════════╝

Généré le: {}
Hôte: {}
Plateforme: {}
Uptime: {}

"#,
            snapshot.timestamp.bright_cyan(),
            snapshot.hostname.bright_green(),
            snapshot.platform,
            crate::utils::format_uptime(snapshot.uptime_seconds)
        )
    }
    
    fn format_cpu_section(&self, cpu: &crate::collectors::cpu::CpuMetrics) -> String {
        let mut section = format!("\n{}\n", "🔲 PROCESSEUR".bold().underline());
        
        section.push_str(&format!("  Modèle: {}\n", cpu.brand.bright_white()));
        section.push_str(&format!("  Cœurs: {} physiques, {} logiques\n", 
            cpu.physical_cores, cpu.logical_cores));
        section.push_str(&format!("  Utilisation: {} {}\n", 
            crate::display::colors::colorize_percentage(cpu.global_usage),
            crate::display::widgets::ProgressBar::new(cpu.global_usage, 100.0)
                .width(20)
                .render()
        ));
        
        if let Some((load1, load5, load15)) = cpu.load_average {
            section.push_str(&format!("  Charge: {:.2} (1m) | {:.2} (5m) | {:.2} (15m)\n",
                load1, load5, load15));
        }
        
        // Top 5 cœurs par utilisation
        let mut cores: Vec<_> = cpu.core_usage.iter().collect();
        cores.sort_by(|a, b| b.usage_percent.partial_cmp(&a.usage_percent).unwrap());
        
        section.push_str(&format!("\n  {} cœurs les plus actifs:\n", "Top".dimmed()));
        for core in cores.iter().take(5) {
            section.push_str(&format!("    Cœur {}: {:.1}%\n", 
                core.core_id, core.usage_percent));
        }
        
        section.push('\n');
        section
    }
    
    fn format_memory_section(&self, memory: &crate::collectors::memory::MemoryMetrics) -> String {
        let mut section = format!("\n{}\n", "🧠 MÉMOIRE".bold().underline());
        
        section.push_str(&format!("  Total: {}\n", memory.format_total().bright_white()));
        section.push_str(&format!("  Utilisée: {} ({:.1}%)\n", 
            memory.format_used(),
            memory.usage_percent
        ));
        section.push_str(&format!("  Disponible: {}\n", memory.format_available().bright_green()));
        
        section.push_str(&format!("  {}\n", 
            crate::display::widgets::ProgressBar::new(memory.usage_percent, 100.0)
                .width(30)
                .render()
        ));
        
        // Swap
        section.push_str(&format!("\n  Swap: {} / {} ({:.1}%)\n",
            crate::utils::format_bytes(memory.swap.used),
            crate::utils::format_bytes(memory.swap.total),
            memory.swap.usage_percent
        ));
        
        if memory.swap_pressure() {
            section.push_str(&format!("  {}\n", "⚠️  Pression sur le swap détectée!".yellow().bold()));
        }
        
        section.push('\n');
        section
    }
    
    fn format_disk_section(&self, disk: &crate::collectors::disk::DiskMetrics) -> String {
        let mut section = format!("\n{}\n", "💾 DISQUES".bold().underline());
        
        section.push_str(&format!("  Utilisation globale: {:.1}%\n", disk.global_usage_percent));
        section.push_str(&format!("  Total: {} | Utilisé: {} | Libre: {}\n\n",
            crate::utils::format_bytes(disk.total_space),
            crate::utils::format_bytes(disk.used_space),
            crate::utils::format_bytes(disk.free_space)
        ));
        
        // Tableau des disques
        let mut table = Table::new(vec![
            Cell::new("Disque").bold(),
            Cell::new("Point de montage").bold(),
            Cell::new("Type").bold(),
            Cell::new("Utilisé").bold().right(),
            Cell::new("Total").bold().right(),
            Cell::new("%").bold().right(),
        ]).with_border_style(BorderStyle::Simple);
        
        for d in &disk.disks {
            let usage_color = if d.usage_percent > 90.0 {
                "red"
            } else if d.usage_percent > 70.0 {
                "yellow"
            } else {
                "green"
            };
            
            table.add_row(vec![
                Cell::new(&d.name),
                Cell::new(&d.mount_point),
                Cell::new(&d.disk_type.to_string()),
                Cell::new(&d.format_used()).right(),
                Cell::new(&d.format_total()).right(),
                Cell::new(&format!("{:.1}%", d.usage_percent)).right(),
            ]);
        }
        
        section.push_str(&table.render());
        section.push('\n');
        section
    }
    
    fn format_network_section(&self, network: &crate::collectors::network::NetworkMetrics) -> String {
        let mut section = format!("\n{}\n", "🌐 RÉSEAU".bold().underline());
        
        section.push_str(&format!("  Total reçu: {}\n", 
            crate::utils::format_bytes(network.total_received)));
        section.push_str(&format!("  Total envoyé: {}\n",
            crate::utils::format_bytes(network.total_transmitted)));
        section.push_str(&format!("  Débit actuel: ↓{}/s ↑{}/s\n\n",
            crate::utils::format_bytes(network.received_per_sec),
            crate::utils::format_bytes(network.transmitted_per_sec)
        ));
        
        // Interfaces
        let mut table = Table::new(vec![
            Cell::new("Interface").bold(),
            Cell::new("Adresse MAC").bold(),
            Cell::new("Reçu").bold().right(),
            Cell::new("Envoyé").bold().right(),
            Cell::new("État").bold().center(),
        ]).with_border_style(BorderStyle::Simple);
        
        for iface in &network.interfaces {
            let status = if iface.is_up {
                "✅ UP".green()
            } else {
                "❌ DOWN".red()
            };
            
            table.add_row(vec![
                Cell::new(&iface.name),
                Cell::new(&iface.mac_address),
                Cell::new(&iface.format_received()).right(),
                Cell::new(&iface.format_transmitted()).right(),
                Cell::new(&status).center(),
            ]);
        }
        
        section.push_str(&table.render());
        section.push('\n');
        section
    }
    
    fn format_process_section(&self, processes: &crate::collectors::process::ProcessesMetrics) -> String {
        let mut section = format!("\n{}\n", "⚙️  PROCESSUS".bold().underline());
        
        section.push_str(&format!("  Total: {} | En cours: {} | En sommeil: {} | Zombies: {}\n\n",
            processes.total_count,
            processes.running_count,
            processes.sleeping_count,
            processes.zombie_count
        ));
        
        // Top 10 processus par CPU
        section.push_str(&format!("  {}\n", "Top 10 par utilisation CPU:".dimmed()));
        
        let mut table = Table::new(vec![
            Cell::new("PID").bold(),
            Cell::new("Nom").bold(),
            Cell::new("CPU%").bold().right(),
            Cell::new("MEM%").bold().right(),
            Cell::new("Utilisateur").bold(),
            Cell::new("Temps").bold(),
        ]).with_border_style(BorderStyle::Simple);
        
        for proc in processes.processes.iter().take(10) {
            table.add_row(vec![
                Cell::new(&proc.pid.to_string()),
                Cell::new(&proc.name),
                Cell::new(&format!("{:.1}", proc.cpu_usage)).right(),
                Cell::new(&format!("{:.1}", proc.memory_percent)).right(),
                Cell::new(&proc.user),
                Cell::new(&proc.format_runtime()),
            ]);
        }
        
        section.push_str(&table.render());
        section.push('\n');
        section
    }
    
    fn format_footer(&self) -> String {
        format!("\n{}\n{}\n",
            "─".repeat(68).dimmed(),
            "Rapport généré par syspect - https://github.com/syspect/syspect".dimmed()
        )
    }
}

impl Default for ReportGenerator {
    fn default() -> Self {
        Self::new()
    }
}

/// Exporteur de tableaux (format texte)
pub struct TableExporter;

impl TableExporter {
    pub fn new() -> Self {
        Self
    }
}

impl Default for TableExporter {
    fn default() -> Self {
        Self::new()
    }
}

impl Exporter for TableExporter {
    fn export_to_file(&self, snapshot: &SystemSnapshot, path: &Path) -> Result<()> {
        let generator = ReportGenerator::new();
        let report = generator.generate_text_report(snapshot);
        
        fs::write(path, report)
            .map_err(|e| SyspectError::SystemError(e))?;
        
        Ok(())
    }
    
    fn export_to_string(&self, snapshot: &SystemSnapshot) -> Result<String> {
        let generator = ReportGenerator::new();
        Ok(generator.generate_text_report(snapshot))
    }
    
    fn mime_type(&self) -> &'static str {
        "text/plain"
    }
    
    fn file_extension(&self) -> &'static str {
        "txt"
    }
}

/// Génère un rapport et l'affiche dans la console
pub fn print_report(snapshot: &SystemSnapshot) {
    let generator = ReportGenerator::new();
    println!("{}", generator.generate_text_report(snapshot));
}

/// Génère un rapport de comparaison entre deux snapshots
pub fn generate_comparison_report(
    before: &SystemSnapshot,
    after: &SystemSnapshot,
) -> String {
    let mut report = String::new();
    
    report.push_str(&format!("\n{}\n", "📊 COMPARAISON".bold().underline()));
    
    // Comparaison CPU
    let cpu_diff = after.cpu.global_usage - before.cpu.global_usage;
    let cpu_trend = if cpu_diff > 5.0 {
        "📈".to_string()
    } else if cpu_diff < -5.0 {
        "📉".to_string()
    } else {
        "➡️".to_string()
    };
    
    report.push_str(&format!("  CPU: {:.1}% → {:.1}% ({} {:+.1}%) {}\n",
        before.cpu.global_usage,
        after.cpu.global_usage,
        cpu_trend,
        cpu_diff,
        if cpu_diff.abs() > 10.0 { "⚠️".yellow() } else { "".normal() }
    ));
    
    // Comparaison mémoire
    let mem_diff = after.memory.usage_percent - before.memory.usage_percent;
    report.push_str(&format!("  Mémoire: {:.1}% → {:.1}% ({:+.1}%)\n",
        before.memory.usage_percent,
        after.memory.usage_percent,
        mem_diff
    ));
    
    report
}
