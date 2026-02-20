//! Collecte de métriques à intervalles réguliers
//! 
//! Fournit des fonctionnalités pour collecter des métriques
//! à des intervalles spécifiques et les stocker.

use super::{WatchConfig, WatchState};
use crate::collectors::{
    SystemCollector,
    cpu::CpuCollector,
    memory::MemoryCollector,
    disk::DiskCollector,
    network::NetworkCollector,
    process::ProcessCollector,
};
use crate::exporters::{SystemSnapshot, ExportFormat};
use colored::Colorize;
use std::path::Path;
use std::time::{Duration, Instant};

/// Collecte périodique avec export
pub struct IntervalCollector {
    config: WatchConfig,
    collector: SystemCollector,
    start_time: Instant,
    samples: Vec<SystemSnapshot>,
}

impl IntervalCollector {
    /// Crée un nouveau collecteur à intervalles
    pub fn new(config: WatchConfig) -> Self {
        Self {
            config,
            collector: SystemCollector::new(),
            start_time: Instant::now(),
            samples: Vec::new(),
        }
    }
    
    /// Exécute la collecte pendant une durée spécifiée
    pub fn collect_for_duration(
        &mut self,
        duration: Duration,
        export_path: Option<&Path>,
        format: ExportFormat,
    ) -> crate::utils::errors::Result<Vec<SystemSnapshot>> {
        println!("{} Collecte démarrée pour {:?}", "▶".green(), duration);
        println!("{} Intervalle: {:?}", "ℹ️".blue(), self.config.mode.refresh_interval());
        
        let interval = self.config.mode.refresh_interval();
        let mut elapsed = Duration::from_secs(0);
        
        while elapsed < duration {
            let start = Instant::now();
            
            // Capture un snapshot
            match SystemSnapshot::capture() {
                Ok(snapshot) => {
                    self.samples.push(snapshot);
                    print!("{} Sample #{} collecté\n", "✓".green(), self.samples.len());
                }
                Err(e) => {
                    eprintln!("{} Erreur de collecte: {}", "❌".red(), e);
                }
            }
            
            // Attend l'intervalle
            let wait_time = interval.saturating_sub(start.elapsed());
            std::thread::sleep(wait_time);
            
            elapsed = self.start_time.elapsed();
        }
        
        println!("{} {} échantillons collectés", "✓".green(), self.samples.len());
        
        // Exporte si un chemin est fourni
        if let Some(path) = export_path {
            self.export_samples(path, format)?;
        }
        
        Ok(self.samples.clone())
    }
    
    /// Collecte un nombre spécifique d'échantillons
    pub fn collect_n_samples(
        &mut self,
        n: usize,
        export_path: Option<&Path>,
        format: ExportFormat,
    ) -> crate::utils::errors::Result<Vec<SystemSnapshot>> {
        println!("{} Collecte de {} échantillons", "▶".green(), n);
        
        for i in 0..n {
            match SystemSnapshot::capture() {
                Ok(snapshot) => {
                    self.samples.push(snapshot);
                    print!("{} Sample {}/{} collecté\r", "✓".green(), i + 1, n);
                }
                Err(e) => {
                    eprintln!("\n{} Erreur: {}", "❌".red(), e);
                }
            }
            
            if i < n - 1 {
                std::thread::sleep(self.config.mode.refresh_interval());
            }
        }
        
        println!("\n{} Collecte terminée", "✓".green());
        
        if let Some(path) = export_path {
            self.export_samples(path, format)?;
        }
        
        Ok(self.samples.clone())
    }
    
    /// Exporte les échantillons collectés
    fn export_samples(
        &self,
        base_path: &Path,
        format: ExportFormat,
    ) -> crate::utils::errors::Result<()> {
        use std::fs;
        
        // Crée le répertoire si nécessaire
        if let Some(parent) = base_path.parent() {
            fs::create_dir_all(parent)?;
        }
        
        match format {
            ExportFormat::Json => {
                // Exporte chaque sample dans un fichier séparé
                for (i, sample) in self.samples.iter().enumerate() {
                    let filename = format!("sample_{:04}.json", i);
                    let path = base_path.join(&filename);
                    let json = serde_json::to_string_pretty(sample)?;
                    fs::write(&path, json)?;
                }
                
                // Crée aussi un fichier agrégé
                let aggregated = serde_json::to_string_pretty(&self.samples)?;
                let agg_path = base_path.join("all_samples.json");
                fs::write(&agg_path, aggregated)?;
                
                println!("{} Exporté vers {} ({} fichiers)", 
                    "✓".green(), base_path.display(), self.samples.len() + 1);
            }
            ExportFormat::Csv => {
                // Exporte en CSV avec un fichier par type de métrique
                let exporter = crate::exporters::csv::CsvExporter::new();
                
                for (i, sample) in self.samples.iter().enumerate() {
                    let filename = format!("sample_{:04}.csv", i);
                    let path = base_path.join(&filename);
                    let file = std::fs::File::create(&path)?;
                    exporter.export_summary(sample, file)?;
                }
                
                println!("{} Exporté vers {} ({} fichiers)", 
                    "✓".green(), base_path.display(), self.samples.len());
            }
            _ => {
                return Err(crate::utils::errors::SyspectError::ExportError(
                    format!("Format {:?} non supporté pour l'export multiple", format)
                ));
            }
        }
        
        Ok(())
    }
    
    /// Calcule les statistiques sur les échantillons
    pub fn compute_statistics(&self) -> IntervalStatistics {
        if self.samples.is_empty() {
            return IntervalStatistics::default();
        }
        
        let cpu_values: Vec<f32> = self.samples.iter()
            .map(|s| s.cpu.global_usage)
            .collect();
        
        let memory_values: Vec<f32> = self.samples.iter()
            .map(|s| s.memory.usage_percent)
            .collect();
        
        IntervalStatistics {
            sample_count: self.samples.len(),
            duration_seconds: self.start_time.elapsed().as_secs(),
            cpu: MetricStatistics::compute(&cpu_values),
            memory: MetricStatistics::compute(&memory_values),
        }
    }
    
    /// Retourne les échantillons collectés
    pub fn samples(&self) -> &[SystemSnapshot] {
        &self.samples
    }
}

/// Statistiques calculées sur un intervalle
#[derive(Debug, Default)]
pub struct IntervalStatistics {
    pub sample_count: usize,
    pub duration_seconds: u64,
    pub cpu: MetricStatistics,
    pub memory: MetricStatistics,
}

impl IntervalStatistics {
    /// Affiche les statistiques
    pub fn print(&self) {
        println!("\n{}", "📊 STATISTIQUES".bold().underline());
        println!("  Échantillons: {} sur {} secondes",
            self.sample_count, self.duration_seconds);
        
        println!("\n  CPU:");
        self.cpu.print("    ");
        
        println!("\n  Mémoire:");
        self.memory.print("    ");
    }
}

/// Statistiques pour une métrique
#[derive(Debug, Default)]
pub struct MetricStatistics {
    pub min: f32,
    pub max: f32,
    pub avg: f32,
    pub median: f32,
    pub std_dev: f32,
}

impl MetricStatistics {
    /// Calcule les statistiques sur un ensemble de valeurs
    pub fn compute(values: &[f32]) -> Self {
        if values.is_empty() {
            return Self::default();
        }
        
        let min = values.iter().fold(f32::INFINITY, |a, &b| a.min(b));
        let max = values.iter().fold(f32::NEG_INFINITY, |a, &b| a.max(b));
        let avg = values.iter().sum::<f32>() / values.len() as f32;
        
        // Médiane
        let mut sorted = values.to_vec();
        sorted.sort_by(|a, b| a.partial_cmp(b).unwrap());
        let median = if sorted.len() % 2 == 0 {
            (sorted[sorted.len() / 2 - 1] + sorted[sorted.len() / 2]) / 2.0
        } else {
            sorted[sorted.len() / 2]
        };
        
        // Écart-type
        let variance = values.iter()
            .map(|&x| (x - avg).powi(2))
            .sum::<f32>() / values.len() as f32;
        let std_dev = variance.sqrt();
        
        Self {
            min,
            max,
            avg,
            median,
            std_dev,
        }
    }
    
    /// Affiche les statistiques avec indentation
    pub fn print(&self, indent: &str) {
        println!("{}Min: {:.2}% | Max: {:.2}% | Moy: {:.2}% | Méd: {:.2}% | σ: {:.2}",
            indent, self.min, self.max, self.avg, self.median, self.std_dev);
    }
}

/// Collecte des métriques pour une durée donnée et retourne un résumé
pub fn collect_summary(
    duration: Duration,
    interval: Duration,
) -> crate::utils::errors::Result<IntervalStatistics> {
    let config = WatchConfig {
        mode: if interval < Duration::from_secs(1) {
            super::WatchMode::Realtime
        } else {
            super::WatchMode::Standard
        },
        max_iterations: Some((duration.as_secs() / interval.as_secs()) as usize),
        ..Default::default()
    };
    
    let mut collector = IntervalCollector::new(config);
    collector.collect_for_duration(duration, None, ExportFormat::Json)?;
    
    Ok(collector.compute_statistics())
}

/// Benchmark simple du système
pub fn benchmark(duration: Duration) -> crate::utils::errors::Result<()> {
    println!("{} Benchmark système sur {:?}", "🏃".cyan(), duration);
    
    let start = Instant::now();
    let mut iterations = 0;
    
    let system_collector = SystemCollector::new();
    let cpu_collector = CpuCollector::new(system_collector.clone());
    let memory_collector = MemoryCollector::new(system_collector);
    
    let mut cpu_samples = Vec::new();
    let mut memory_samples = Vec::new();
    
    while start.elapsed() < duration {
        let _ = cpu_collector.collect().map(|c| cpu_samples.push(c.global_usage));
        let _ = memory_collector.collect().map(|m| memory_samples.push(m.usage_percent));
        iterations += 1;
    }
    
    let elapsed = start.elapsed();
    let samples_per_sec = iterations as f64 / elapsed.as_secs_f64();
    
    println!("{} {} itérations en {:?} ({:.1} samples/sec)",
        "✓".green(), iterations, elapsed, samples_per_sec);
    
    if !cpu_samples.is_empty() {
        let cpu_stats = MetricStatistics::compute(&cpu_samples);
        println!("\n  CPU durant le benchmark:");
        cpu_stats.print("    ");
    }
    
    if !memory_samples.is_empty() {
        let mem_stats = MetricStatistics::compute(&memory_samples);
        println!("\n  Mémoire durant le benchmark:");
        mem_stats.print("    ");
    }
    
    Ok(())
}
