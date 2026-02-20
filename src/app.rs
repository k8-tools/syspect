//! Application principale syspect
//! 
//! Orchestration des différents modules et gestion des commandes.

use crate::collectors::{
    SystemCollector,
    cpu::CpuCollector,
    memory::MemoryCollector,
    disk::DiskCollector,
    network::NetworkCollector,
    process::{ProcessCollector, ProcessSortBy, ProcessFilter},
};
use crate::display::table::process_table;
use crate::exporters::{SystemSnapshot, ExportFormat, export_snapshot};
use crate::utils::config::Config;
use crate::utils::errors::Result;
use colored::Colorize;

/// Application syspect principale
pub struct App {
    config: Config,
    system_collector: SystemCollector,
}

impl App {
    /// Crée une nouvelle application
    pub fn new() -> Result<Self> {
        let config = Config::load()?;
        let system_collector = SystemCollector::new();
        
        Ok(Self {
            config,
            system_collector,
        })
    }
    
    /// Exécute la commande ps
    pub fn run_ps(&self, sort: Option<String>, filter: Option<String>, watch: bool) -> Result<()> {
        use crate::watchers::{WatchConfig, continuous::watch_processes};
        
        let sort_by = match sort.as_deref() {
            Some("cpu") => ProcessSortBy::CpuUsage,
            Some("mem") | Some("memory") => ProcessSortBy::MemoryUsage,
            Some("pid") => ProcessSortBy::Pid,
            Some("name") => ProcessSortBy::Name,
            _ => ProcessSortBy::CpuUsage,
        };
        
        if watch {
            let config = WatchConfig::realtime();
            watch_processes(config, sort_by)?;
        } else {
            let process_collector = ProcessCollector::new(self.system_collector.clone());
            
            let proc_filter = ProcessFilter {
                name_contains: filter,
                user: None,
                min_cpu: None,
                min_memory: None,
                exclude_system: false,
            };
            
            let metrics = process_collector.collect_filtered(&proc_filter, sort_by)?;
            
            println!("{}", "📋 Liste des processus".bold().underline());
            println!("{} processus trouvés\n", metrics.total_count);
            
            let table = process_table(&metrics.processes);
            println!("{}", table.render());
        }
        
        Ok(())
    }
    
    /// Exécute la commande top
    pub fn run_top(&self, interval: Option<u64>, count: Option<usize>) -> Result<()> {
        use crate::display::tui::run_tui;
        
        // Pour l'instant, utilise l'interface TUI complète
        // Pourrait aussi utiliser watch_processes avec une config spéciale
        run_tui()?;
        
        Ok(())
    }
    
    /// Exécute la commande disk
    pub fn run_disk(&self, mount: Option<String>, human: bool, alert: Option<f32>) -> Result<()> {
        let disk_collector = DiskCollector::new(self.system_collector.clone());
        let metrics = disk_collector.collect()?;
        
        println!("{}", "💾 Analyse des disques".bold().underline());
        println!();
        
        let disks_to_show = if let Some(mount_path) = mount {
            vec![disk_collector.collect_for_mount(&mount_path)?]
        } else {
            metrics.disks
        };
        
        for disk in disks_to_show {
            let status_icon = if disk.check_threshold(alert.unwrap_or(90.0)) {
                "🚨".red()
            } else if disk.usage_percent > 70.0 {
                "⚠️".yellow()
            } else {
                "✅".green()
            };
            
            println!("{} {} ({}) - {} ({})",
                status_icon,
                disk.name.cyan().bold(),
                disk.mount_point,
                disk.disk_type,
                disk.file_system
            );
            
            let bar = crate::display::widgets::ProgressBar::new(disk.usage_percent, 100.0)
                .width(30);
            
            if human {
                println!("  {} {} utilisés / {} total",
                    bar.render(),
                    disk.format_used(),
                    disk.format_total()
                );
            } else {
                println!("  {} {} bytes / {} bytes",
                    bar.render(),
                    disk.used_space,
                    disk.total_space
                );
            }
            
            if let Some(threshold) = alert {
                if disk.check_threshold(threshold) {
                    println!("  {} ALERTE: Seuil de {}% dépassé!", 
                        "⚠️".red().bold(), threshold);
                }
            }
            
            println!();
        }
        
        Ok(())
    }
    
    /// Exécute la commande net
    pub fn run_net(&self, interface: Option<String>, connections: bool, bandwidth: bool) -> Result<()> {
        let network_collector = NetworkCollector::new(self.system_collector.clone());
        
        println!("{}", "🌐 Monitoring réseau".bold().underline());
        println!();
        
        if let Some(iface_name) = interface {
            let iface = network_collector.collect_for_interface(&iface_name)?;
            
            println!("{} {} ({})\n",
                "📡".cyan(),
                iface.name.bold(),
                iface.mac_address
            );
            
            println!("  Adresses IP: {}", iface.ip_addresses.join(", "));
            println!("  État: {}", if iface.is_up { "✅ UP".green() } else { "❌ DOWN".red() });
            println!("  MTU: {} bytes", iface.mtu);
            println!();
            
            println!("  Débit total:");
            println!("    Reçu: {} ({} paquets)", 
                iface.format_received(), 
                iface.packets_received);
            println!("    Envoyé: {} ({} paquets)", 
                iface.format_transmitted(),
                iface.packets_transmitted);
            
            if bandwidth {
                println!("\n  Débit instantané:");
                println!("    ↓ {}/s", iface.format_received_per_sec());
                println!("    ↑ {}/s", iface.format_transmitted_per_sec());
            }
            
            if iface.errors_in > 0 || iface.errors_out > 0 {
                println!("\n  {} Erreurs: {} entrée, {} sortie",
                    "⚠️".yellow(),
                    iface.errors_in,
                    iface.errors_out);
            }
        } else {
            let net_metrics = network_collector.collect()?;
            
            println!("{} Interfaces réseau:\n", "📡".cyan());
            
            for iface in &net_metrics.interfaces {
                let status = if iface.is_up {
                    format!("{} {} ↑{} ↓{}", 
                        "✅".green(),
                        iface.name.cyan(),
                        iface.format_transmitted_per_sec(),
                        iface.format_received_per_sec()
                    )
                } else {
                    format!("{} {} (down)", "❌".red(), iface.name)
                };
                
                println!("  {}", status);
            }
            
            println!("\n{} Débit global:", "📊".cyan());
            println!("  Total reçu: {}", crate::utils::format_bytes(net_metrics.total_received));
            println!("  Total envoyé: {}", crate::utils::format_bytes(net_metrics.total_transmitted));
            
            if bandwidth {
                println!("\n  Débit actuel:");
                println!("    ↓ {}/s", crate::utils::format_bytes(net_metrics.received_per_sec));
                println!("    ↑ {}/s", crate::utils::format_bytes(net_metrics.transmitted_per_sec));
            }
        }
        
        if connections {
            let net_metrics = network_collector.collect()?;
            println!("\n{} Connexions actives: {}", "🔗".cyan(), 
                net_metrics.active_connections);
        }
        
        Ok(())
    }
    
    /// Exécute la commande process
    pub fn run_process(&self, pid: u32, tree: bool, files: bool, env: bool) -> Result<()> {
        let process_collector = ProcessCollector::new(self.system_collector.clone());
        let proc = process_collector.collect_for_pid(pid)?;
        
        println!("{}", "⚙️  Détails du processus".bold().underline());
        println!();
        
        // En-tête
        println!("{} {} (PID: {})\n",
            proc.icon(),
            proc.name.cyan().bold(),
            pid
        );
        
        // Informations générales
        println!("{} Informations générales", "📋".blue());
        println!("  Commande: {}", proc.command.dimmed());
        println!("  Exécutable: {}", proc.exe);
        println!("  Répertoire: {}", proc.cwd);
        println!("  Utilisateur: {}", crate::display::colors::colorize_user(&proc.user));
        println!("  Parent PID: {}", proc.parent_pid.map(|p| p.to_string()).unwrap_or_else(|| "N/A".to_string()));
        println!();
        
        // Ressources
        println!("{} Utilisation des ressources", "📊".blue());
        println!("  CPU: {} {} ({} threads)",
            crate::display::colors::colorize_percentage(proc.cpu_usage),
            crate::display::colors::colored_bar(proc.cpu_usage, 20),
            proc.threads
        );
        println!("  Mémoire: {} ({:.1}%)",
            proc.format_memory(),
            proc.memory_percent
        );
        println!("  Priorité: {}", proc.priority);
        println!("  Temps d'exécution: {}", proc.format_runtime());
        println!();
        
        // État
        println!("{} État: {}", "🔄".blue(), 
            crate::utils::helpers::format_process_state(&proc.status.to_string()));
        
        // Arborescence
        if tree {
            println!("\n{} Arborescence:", "🌳".blue());
            match process_collector.get_process_tree(pid) {
                Ok(tree) => {
                    self.print_tree(&tree, 0);
                }
                Err(e) => {
                    println!("  Impossible de charger l'arborescence: {}", e);
                }
            }
        }
        
        // Variables d'environnement
        if env {
            println!("\n{} Variables d'environnement:", "🔧".blue());
            for (key, value) in &proc.environment {
                println!("  {}={}", key.green(), value);
            }
        }
        
        // Fichiers ouverts (simplifié)
        if files {
            println!("\n{} Fichiers ouverts: {}", "📁".blue(), proc.open_files);
            println!("  (Nécessite des privilèges élevés pour plus de détails)");
        }
        
        Ok(())
    }
    
    fn print_tree(&self, node: &crate::collectors::process::ProcessTreeNode, depth: usize) {
        let indent = "  ".repeat(depth);
        let proc = &node.process;
        
        println!("{}└─ {} {} (PID: {}, CPU: {:.1}%)",
            indent,
            proc.icon(),
            proc.name,
            proc.pid,
            proc.cpu_usage
        );
        
        for child in &node.children {
            self.print_tree(child, depth + 1);
        }
    }
    
    /// Exécute la commande report
    pub fn run_report(&self, format: Option<String>, output: Option<String>) -> Result<()> {
        let export_format = match format.as_deref() {
            Some("json") => ExportFormat::Json,
            Some("csv") => ExportFormat::Csv,
            Some("table") | Some("txt") | Some("text") => ExportFormat::Table,
            _ => ExportFormat::Table,
        };
        
        println!("{} Génération du rapport...", "📊".cyan());
        
        let snapshot = SystemSnapshot::capture()?;
        
        let result = if let Some(path_str) = output {
            let path = std::path::Path::new(&path_str);
            export_snapshot(&snapshot, export_format, Some(path))?;
            format!("Rapport sauvegardé: {}", path.display())
        } else {
            export_snapshot(&snapshot, export_format, None)?
        };
        
        println!("{} {}", "✅".green(), result);
        
        // Affiche un résumé
        println!("\n{} Résumé:", "📋".cyan());
        println!("  CPU moyen: {:.1}%", snapshot.cpu.global_usage);
        println!("  Mémoire: {} / {} ({:.1}%)",
            snapshot.memory.format_used(),
            snapshot.memory.format_total(),
            snapshot.memory.usage_percent
        );
        println!("  Processus: {} ({} en cours)",
            snapshot.processes.total_count,
            snapshot.processes.running_count
        );
        
        Ok(())
    }
    
    /// Exécute la commande alert
    pub fn run_alert(&self, cpu: Option<f32>, mem: Option<f32>, daemon: bool) -> Result<()> {
        use crate::alerts::{AlertManager, run_daemon};
        use crate::utils::config::AlertConfig;
        
        let config = AlertConfig {
            cpu_threshold: cpu.unwrap_or(self.config.alerts.cpu_threshold),
            memory_threshold: mem.unwrap_or(self.config.alerts.memory_threshold),
            disk_threshold: self.config.alerts.disk_threshold,
            desktop_notifications: self.config.alerts.desktop_notifications,
            cooldown_seconds: self.config.alerts.cooldown_seconds,
        };
        
        if daemon {
            run_daemon(config)?;
        } else {
            let mut alert_manager = AlertManager::new(config)?;
            alert_manager.start_monitoring()?;
        }
        
        Ok(())
    }
}

impl Default for App {
    fn default() -> Self {
        Self::new().expect("Failed to create App")
    }
}
