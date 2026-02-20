//! Surveillance continue en temps réel
//! 
//! Fournit des fonctionnalités pour surveiller le système
//! avec affichage en temps réel et gestion des alertes.

use super::{WatchConfig, WatchState};
use crate::collectors::{
    SystemCollector,
    cpu::CpuCollector,
    memory::MemoryCollector,
    process::{ProcessCollector, ProcessSortBy, ProcessFilter},
};
use crate::display::table::{Table, Cell, BorderStyle};
use crate::display::colors;
use colored::Colorize;
use crossterm::{
    cursor,
    terminal::{Clear, ClearType},
    ExecutableCommand,
};
use std::io::{self, Write};
use std::time::Duration;

/// Surveille les processus en temps réel avec affichage console
pub fn watch_processes(
    config: WatchConfig,
    sort_by: ProcessSortBy,
) -> crate::utils::errors::Result<()> {
    let system_collector = SystemCollector::new();
    let process_collector = ProcessCollector::new(system_collector.clone());
    let cpu_collector = CpuCollector::new(system_collector.clone());
    let memory_collector = MemoryCollector::new(system_collector.clone());
    
    let mut state = WatchState::new(system_collector);
    let interval = config.mode.refresh_interval();
    
    println!("{} Surveillance des processus démarrée", "▶".green());
    println!("{} Mode: {} | Intervalle: {:?}",
        "ℹ️".blue(),
        config.mode.description(),
        interval
    );
    println!("{} Appuyez sur Ctrl+C pour arrêter\n", "⚠️".yellow());
    
    let mut stdout = io::stdout();
    
    loop {
        state.increment();
        
        // Efface l'écran (sauf la première fois)
        if state.iteration > 1 {
            stdout.execute(cursor::MoveTo(0, 4))?;
            stdout.execute(Clear(ClearType::FromCursorDown))?;
        }
        
        // Collecte les métriques
        let filter = ProcessFilter {
            name_contains: config.process_filter.clone(),
            user: None,
            min_cpu: None,
            min_memory: None,
            exclude_system: false,
        };
        
        let processes = process_collector.collect_filtered(&filter, sort_by)?;
        let cpu = cpu_collector.collect()?;
        let memory = memory_collector.collect()?;
        
        // Met à jour l'historique
        state.add_cpu_sample(cpu.global_usage);
        state.add_memory_sample(memory.usage_percent);
        
        // Affiche l'en-tête
        if config.show_header {
            print_header(&cpu, &memory, &state);
        }
        
        // Affiche la liste des processus
        print_process_table(&processes.processes, 20);
        
        // Vérifie les alertes
        if let Some(threshold) = config.cpu_alert_threshold {
            if cpu.global_usage >= threshold {
                println!("\n{} ALERTE CPU: {:.1}% (seuil: {:.1}%)",
                    "🚨".red().bold(),
                    cpu.global_usage,
                    threshold
                );
            }
        }
        
        if let Some(threshold) = config.memory_alert_threshold {
            if memory.usage_percent >= threshold {
                println!("\n{} ALERTE MÉMOIRE: {:.1}% (seuil: {:.1}%)",
                    "🚨".red().bold(),
                    memory.usage_percent,
                    threshold
                );
            }
        }
        
        stdout.flush()?;
        
        // Vérifie si on doit s'arrêter
        if state.should_stop(config.max_iterations) {
            break;
        }
        
        // Attend l'intervalle
        std::thread::sleep(interval);
    }
    
    println!("\n{} Surveillance terminée", "✓".green());
    Ok(())
}

/// Surveille les métriques système globales
pub fn watch_system(config: WatchConfig) -> crate::utils::errors::Result<()> {
    let system_collector = SystemCollector::new();
    let cpu_collector = CpuCollector::new(system_collector.clone());
    let memory_collector = MemoryCollector::new(system_collector.clone());
    let disk_collector = crate::collectors::disk::DiskCollector::new(system_collector.clone());
    let network_collector = crate::collectors::network::NetworkCollector::new(system_collector.clone());
    
    let mut state = WatchState::new(system_collector);
    let interval = config.mode.refresh_interval();
    
    println!("{} Surveillance système démarrée", "▶".green());
    println!("{} Appuyez sur Ctrl+C pour arrêter\n", "⚠️".yellow());
    
    let mut stdout = io::stdout();
    
    loop {
        state.increment();
        
        // Efface l'écran
        if state.iteration > 1 {
            stdout.execute(cursor::MoveTo(0, 2))?;
            stdout.execute(Clear(ClearType::FromCursorDown))?;
        }
        
        // Collecte les métriques
        let cpu = cpu_collector.collect()?;
        let memory = memory_collector.collect()?;
        let disk = disk_collector.collect()?;
        let network = network_collector.collect()?;
        
        // Met à jour l'historique
        state.add_cpu_sample(cpu.global_usage);
        state.add_memory_sample(memory.usage_percent);
        
        // Affiche les métriques
        print_system_metrics(&cpu, &memory, &disk, &network, &state);
        
        stdout.flush()?;
        
        if state.should_stop(config.max_iterations) {
            break;
        }
        
        std::thread::sleep(interval);
    }
    
    println!("\n{} Surveillance terminée", "✓".green());
    Ok(())
}

fn print_header(cpu: &crate::collectors::cpu::CpuMetrics, 
               memory: &crate::collectors::memory::MemoryMetrics,
               state: &WatchState) {
    println!("{} syspect v0.1.0 | {} | Itération: {}",
        "⚡".cyan(),
        crate::utils::current_timestamp().dimmed(),
        state.iteration
    );
    
    println!("CPU: {} {} | MEM: {} {} | Moyennes: CPU {:.1}% MEM {:.1}%\n",
        colors::colorize_percentage(cpu.global_usage),
        crate::display::widgets::ProgressBar::new(cpu.global_usage, 100.0)
            .width(15)
            .render(),
        colors::colorize_percentage(memory.usage_percent),
        crate::display::widgets::ProgressBar::new(memory.usage_percent, 100.0)
            .width(15)
            .render(),
        state.cpu_average(),
        state.memory_average()
    );
}

fn print_process_table(processes: &[crate::collectors::process::ProcessMetrics], limit: usize) {
    let mut table = Table::new(vec![
        Cell::new("PID").bold().center(),
        Cell::new("Nom").bold(),
        Cell::new("CPU%").bold().right(),
        Cell::new("MEM%").bold().right(),
        Cell::new("Utilisateur").bold(),
        Cell::new("État").bold().center(),
    ]).with_border_style(BorderStyle::Simple);
    
    for proc in processes.iter().take(limit) {
        let status_str = match proc.status {
            crate::collectors::process::ProcessStatus::Running => "▶".green(),
            crate::collectors::process::ProcessStatus::Sleeping => "💤".blue(),
            crate::collectors::process::ProcessStatus::Stopped => "⏹".yellow(),
            crate::collectors::process::ProcessStatus::Zombie => "💀".red(),
            _ => "❓".normal(),
        };
        
        table.add_row(vec![
            Cell::new(&colors::colorize_pid(proc.pid)).center(),
            Cell::new(&colors::colorize_process_name(&proc.name)),
            Cell::new(&colors::colorize_percentage(proc.cpu_usage)).right(),
            Cell::new(&colors::colorize_percentage(proc.memory_percent)).right(),
            Cell::new(&colors::colorize_user(&proc.user)),
            Cell::new(&status_str.to_string()).center(),
        ]);
    }
    
    println!("{}", table.render());
    println!("{} processus affichés sur {}\n", 
        processes.len().min(limit),
        processes.len()
    );
}

fn print_system_metrics(
    cpu: &crate::collectors::cpu::CpuMetrics,
    memory: &crate::collectors::memory::MemoryMetrics,
    disk: &crate::collectors::disk::DiskMetrics,
    network: &crate::collectors::network::NetworkMetrics,
    state: &WatchState,
) {
    // CPU
    println!("{}\n  Global: {} {} ({} cœurs)\n  Moyenne: {:.1}% | Tendance: {}\n",
        "🔲 CPU".bold().underline(),
        colors::colorize_percentage(cpu.global_usage),
        crate::display::colors::colored_bar(cpu.global_usage, 20),
        cpu.logical_cores,
        state.cpu_average(),
        if state.cpu_history.len() >= 2 {
            let last = state.cpu_history[state.cpu_history.len() - 1];
            let prev = state.cpu_history[state.cpu_history.len() - 2];
            if last > prev { "📈" } else if last < prev { "📉" } else { "➡️" }
        } else { "➡️" }
    );
    
    // Mémoire
        println!("{}\n  Utilisée: {} / {} ({:.1}%)\n  {}\n  Swap: {:.1}%\n",
        "🧠 MÉMOIRE".bold().underline(),
        memory.format_used(),
        memory.format_total(),
        memory.usage_percent,
        crate::display::colors::colored_bar(memory.usage_percent, 30),
        memory.swap.usage_percent
    );

    
    // Disques
    println!("{}", "💾 DISQUES".bold().underline());
    for d in &disk.disks {
        let icon = if d.is_system_disk { "🏠" } else { "💾" };
        println!("  {} {} ({}): {} {} / {}",
            icon,
            d.name,
            d.mount_point,
            crate::display::colors::colored_bar(d.usage_percent, 15),
            d.format_used(),
            d.format_total()
        );
    }
    
    // Réseau
    println!("\n{}\n  ↓ {}/s | ↑ {}/s | Total: ↓{} ↑{}\n",
        "🌐 RÉSEAU".bold().underline(),
        crate::utils::format_bytes(network.received_per_sec),
        crate::utils::format_bytes(network.transmitted_per_sec),
        crate::utils::format_bytes(network.total_received),
        crate::utils::format_bytes(network.total_transmitted)
    );
}

/// Surveille un processus spécifique
pub fn watch_process(pid: u32, config: WatchConfig) -> crate::utils::errors::Result<()> {
    let system_collector = SystemCollector::new();
    let process_collector = ProcessCollector::new(system_collector);
    
    println!("{} Surveillance du processus {} démarrée", "▶".green(), pid);
    println!("{} Appuyez sur Ctrl+C pour arrêter\n", "⚠️".yellow());
    
    let interval = config.mode.refresh_interval();
    let mut iteration = 0;
    
    loop {
        iteration += 1;
        
        match process_collector.collect_for_pid(pid) {
            Ok(proc) => {
                println!("{} Itération {} - {}", 
                    "⚡".cyan(), 
                    iteration,
                    crate::utils::current_timestamp().dimmed()
                );
                println!("  Nom: {} | PID: {} | PPID: {:?}",
                    proc.name.cyan().bold(),
                    proc.pid,
                    proc.parent_pid
                );
                println!("  CPU: {} {} | MEM: {} ({:.1}%)",
                    colors::colorize_percentage(proc.cpu_usage),
                    crate::display::colors::colored_bar(proc.cpu_usage, 15),
                    proc.format_memory(),
                    proc.memory_percent
                );
                println!("  Temps d'exécution: {} | Threads: {} | Priorité: {}\n",
                    proc.format_runtime(),
                    proc.threads,
                    proc.priority
                );
            }
            Err(e) => {
                println!("{} Erreur: {}", "❌".red(), e);
                break;
            }
        }
        
        if let Some(max) = config.max_iterations {
            if iteration >= max {
                break;
            }
        }
        
        std::thread::sleep(interval);
    }
    
    Ok(())
}
