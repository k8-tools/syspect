//! Collecteur de métriques processus
//! 
//! Fournit des informations détaillées sur les processus en cours d'exécution.

use super::{Collector, SystemCollector};
use crate::utils::errors::{Result, SyspectError};
use serde::{Deserialize, Serialize};
use sysinfo::{Pid, Users, User};

/// Métriques d'un processus
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProcessMetrics {
    /// PID du processus
    pub pid: u32,
    
    /// Nom du processus
    pub name: String,
    
    /// Ligne de commande complète
    pub command: String,
    
    /// Chemin de l'exécutable
    pub exe: String,
    
    /// Répertoire de travail
    pub cwd: String,
    
    /// Utilisateur propriétaire
    pub user: String,
    
    /// Utilisation CPU (pourcentage)
    pub cpu_usage: f32,
    
    /// Utilisation mémoire (en octets)
    pub memory_bytes: u64,
    
    /// Pourcentage de mémoire utilisée
    pub memory_percent: f32,
    
    /// État du processus
    pub status: ProcessStatus,
    
    /// Temps d'exécution (en secondes depuis le démarrage)
    pub runtime_seconds: u64,
    
    /// PID du processus parent
    pub parent_pid: Option<u32>,
    
    /// Nombre de threads
    pub threads: usize,
    
    /// Priorité (nice value)
    pub priority: i32,
    
    /// Descripteurs de fichiers ouverts (approximatif)
    pub open_files: usize,
    
    /// Variables d'environnement
    pub environment: Vec<(String, String)>,
}

/// État d'un processus
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum ProcessStatus {
    Running,
    Sleeping,
    Stopped,
    Zombie,
    Dead,
    Unknown(String),
}

impl std::fmt::Display for ProcessStatus {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            ProcessStatus::Running => write!(f, "Running"),
            ProcessStatus::Sleeping => write!(f, "Sleeping"),
            ProcessStatus::Stopped => write!(f, "Stopped"),
            ProcessStatus::Zombie => write!(f, "Zombie"),
            ProcessStatus::Dead => write!(f, "Dead"),
            ProcessStatus::Unknown(s) => write!(f, "{}", s),
        }
    }
}

impl ProcessMetrics {
    /// Formate l'utilisation mémoire
    pub fn format_memory(&self) -> String {
        crate::utils::format_bytes(self.memory_bytes)
    }
    
    /// Formate le temps d'exécution
    pub fn format_runtime(&self) -> String {
        crate::utils::helpers::format_uptime(self.runtime_seconds)
    }
    
    /// Retourne une barre de progression pour le CPU
    pub fn cpu_bar(&self, width: usize) -> String {
        crate::utils::format_percentage_bar(self.cpu_usage, width)
    }
    
    /// Retourne une barre de progression pour la mémoire
    pub fn memory_bar(&self, width: usize) -> String {
        crate::utils::format_percentage_bar(self.memory_percent, width)
    }
    
    /// Vérifie si c'est un processus système
    pub fn is_system_process(&self) -> bool {
        self.user == "root" || self.user == "SYSTEM" || self.pid < 1000
    }
    
    /// Récupère l'icône associée au processus
    pub fn icon(&self) -> &'static str {
        crate::utils::helpers::get_icon_for_type(&self.name)
    }
}

/// Métriques de tous les processus
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProcessesMetrics {
    /// Liste des processus
    pub processes: Vec<ProcessMetrics>,
    
    /// Nombre total de processus
    pub total_count: usize,
    
    /// Nombre de processus en cours d'exécution
    pub running_count: usize,
    
    /// Nombre de processus en sommeil
    pub sleeping_count: usize,
    
    /// Nombre de zombies
    pub zombie_count: usize,
    
    /// Utilisation CPU totale par tous les processus
    pub total_cpu_usage: f32,
    
    /// Utilisation mémoire totale
    pub total_memory_bytes: u64,
}

/// Options de tri pour les processus
#[derive(Debug, Clone, Copy)]
pub enum ProcessSortBy {
    Pid,
    Name,
    CpuUsage,
    MemoryUsage,
    Runtime,
}

/// Options de filtrage
#[derive(Debug, Clone)]
pub struct ProcessFilter {
    pub name_contains: Option<String>,
    pub user: Option<String>,
    pub min_cpu: Option<f32>,
    pub min_memory: Option<u64>,
    pub exclude_system: bool,
}

/// Collecteur de processus
pub struct ProcessCollector {
    system_collector: SystemCollector,
}

impl ProcessCollector {
    pub fn new(system_collector: SystemCollector) -> Self {
        Self { system_collector }
    }
    
    /// Collecte les métriques de tous les processus
    pub fn collect(&self) -> Result<ProcessesMetrics> {
        self.system_collector.refresh_processes();
        
        self.system_collector.with_system(|system| {
            let mut processes = Vec::new();
            let mut running_count = 0usize;
            let mut sleeping_count = 0usize;
            let mut zombie_count = 0usize;
            let mut total_cpu = 0.0f32;
            let mut total_memory = 0u64;
            
            // Get users list for lookup
            let users = Users::new_with_refreshed_list();
            
            for (pid, process) in system.processes() {
                let pid_u32 = pid.as_u32();
                
                let status = match process.status() {
                    sysinfo::ProcessStatus::Run => {
                        running_count += 1;
                        ProcessStatus::Running
                    },
                    sysinfo::ProcessStatus::Sleep => {
                        sleeping_count += 1;
                        ProcessStatus::Sleeping
                    },
                    sysinfo::ProcessStatus::Stop => ProcessStatus::Stopped,
                    sysinfo::ProcessStatus::Zombie => {
                        zombie_count += 1;
                        ProcessStatus::Zombie
                    },
                    sysinfo::ProcessStatus::Dead => ProcessStatus::Dead,
                    _ => ProcessStatus::Unknown(format!("{:?}", process.status())),
                };
                
                let memory = process.memory();
                let cpu = process.cpu_usage();
                
                total_cpu += cpu;
                total_memory += memory;
                
                // Get user name from uid
                let user_name = match process.user_id() {
                    Some(uid) => {
                        users.iter()
                            .find(|u: &&User| u.id() == uid)
                            .map(|u| u.name().to_string())
                            .unwrap_or_else(|| "unknown".to_string())
                    },
                    None => "unknown".to_string(),
                };
                
                let proc_metrics = ProcessMetrics {
                    pid: pid_u32,
                    name: process.name().to_string(),
                    command: process.cmd().join(" "),
                    exe: process.exe().map(|p| p.to_string_lossy().to_string()).unwrap_or_default(),
                    cwd: process.cwd().map(|p| p.to_string_lossy().to_string()).unwrap_or_default(),
                    user: user_name,
                    cpu_usage: cpu,
                    memory_bytes: memory,
                    memory_percent: 0.0, // Calculé plus tard
                    status,
                    runtime_seconds: process.run_time(),
                    parent_pid: process.parent().map(|p| p.as_u32()),
                    threads: 1, // sysinfo 0.30 doesn't expose thread count per process easily
                    priority: 0, // sysinfo 0.30 doesn't expose priority easily
                    open_files: 0, // Nécessite des appels système supplémentaires
                    environment: process.environ()
                        .iter()
                        .filter_map(|e: &String| {
                            e.split_once('=').map(|(k, v): (&str, &str)| (k.to_string(), v.to_string()))
                        })
                        .collect(),
                };
                
                processes.push(proc_metrics);
            }
            
            // Calcule les pourcentages de mémoire
            let total_system_memory = system.total_memory();
            for proc in &mut processes {
                if total_system_memory > 0 {
                    proc.memory_percent = (proc.memory_bytes as f32 / total_system_memory as f32) * 100.0;
                }
            }
            
            Ok(ProcessesMetrics {
                total_count: processes.len(),
                running_count,
                sleeping_count,
                zombie_count,
                processes,
                total_cpu_usage: total_cpu,
                total_memory_bytes: total_memory,
            })
        }).unwrap_or_else(|| Err(SyspectError::CollectionError(
            "Impossible d'accéder aux processus".to_string()
        )))
    }
    
    /// Collecte les métriques pour un PID spécifique
    pub fn collect_for_pid(&self, pid: u32) -> Result<ProcessMetrics> {
        self.system_collector.refresh_processes();
        
        self.system_collector.with_system(|system| {
            let sys_pid = Pid::from_u32(pid);
            
            // Get users list for lookup
            let users = Users::new_with_refreshed_list();
            
            system.process(sys_pid)
                .ok_or_else(|| SyspectError::ProcessNotFound(pid))
                .map(|process| {
                    let memory = process.memory();
                    let total_memory = system.total_memory();
                    
                    // Get user name from uid
                    let user_name = match process.user_id() {
                        Some(uid) => {
                            users.iter()
                                .find(|u: &&User| u.id() == uid)
                                .map(|u| u.name().to_string())
                                .unwrap_or_else(|| "unknown".to_string())
                        },
                        None => "unknown".to_string(),
                    };
                    
                    ProcessMetrics {
                        pid,
                        name: process.name().to_string(),
                        command: process.cmd().join(" "),
                        exe: process.exe().map(|p| p.to_string_lossy().to_string()).unwrap_or_default(),
                        cwd: process.cwd().map(|p| p.to_string_lossy().to_string()).unwrap_or_default(),
                        user: user_name,
                        cpu_usage: process.cpu_usage(),
                        memory_bytes: memory,
                        memory_percent: if total_memory > 0 {
                            (memory as f32 / total_memory as f32) * 100.0
                        } else {
                            0.0
                        },
                        status: match process.status() {
                            sysinfo::ProcessStatus::Run => ProcessStatus::Running,
                            sysinfo::ProcessStatus::Sleep => ProcessStatus::Sleeping,
                            sysinfo::ProcessStatus::Stop => ProcessStatus::Stopped,
                            sysinfo::ProcessStatus::Zombie => ProcessStatus::Zombie,
                            sysinfo::ProcessStatus::Dead => ProcessStatus::Dead,
                            _ => ProcessStatus::Unknown(format!("{:?}", process.status())),
                        },
                        runtime_seconds: process.run_time(),
                        parent_pid: process.parent().map(|p| p.as_u32()),
                        threads: 1, // sysinfo 0.30 doesn't expose thread count per process easily
                        priority: 0, // sysinfo 0.30 doesn't expose priority easily
                        open_files: 0,
                        environment: process.environ()
                            .iter()
                            .filter_map(|e: &String| {
                                e.split_once('=').map(|(k, v)| (k.to_string(), v.to_string()))
                            })
                            .collect(),
                    }
                })
        }).unwrap_or_else(|| Err(SyspectError::CollectionError(
            "Impossible d'accéder au système".to_string()
        )))
    }
    
    /// Filtre et trie les processus
    pub fn collect_filtered(&self, filter: &ProcessFilter, sort_by: ProcessSortBy) -> Result<ProcessesMetrics> {
        let mut metrics = self.collect()?;
        
        // Applique les filtres
        if let Some(name) = &filter.name_contains {
            let name_lower = name.to_lowercase();
            metrics.processes.retain(|p| p.name.to_lowercase().contains(&name_lower));
        }
        
        if let Some(user) = &filter.user {
            metrics.processes.retain(|p| p.user == *user);
        }
        
        if let Some(min_cpu) = filter.min_cpu {
            metrics.processes.retain(|p| p.cpu_usage >= min_cpu);
        }
        
        if let Some(min_mem) = filter.min_memory {
            metrics.processes.retain(|p| p.memory_bytes >= min_mem);
        }
        
        if filter.exclude_system {
            metrics.processes.retain(|p| !p.is_system_process());
        }
        
        // Trie les processus
        match sort_by {
            ProcessSortBy::Pid => {
                metrics.processes.sort_by_key(|p| p.pid);
            },
            ProcessSortBy::Name => {
                metrics.processes.sort_by(|a, b| a.name.cmp(&b.name));
            },
            ProcessSortBy::CpuUsage => {
                metrics.processes.sort_by(|a, b| b.cpu_usage.partial_cmp(&a.cpu_usage).unwrap());
            },
            ProcessSortBy::MemoryUsage => {
                metrics.processes.sort_by(|a, b| b.memory_bytes.cmp(&a.memory_bytes));
            },
            ProcessSortBy::Runtime => {
                metrics.processes.sort_by(|a, b| b.runtime_seconds.cmp(&a.runtime_seconds));
            },
        }
        
        metrics.total_count = metrics.processes.len();
        Ok(metrics)
    }
    
    /// Récupère les processus enfants d'un PID
    pub fn get_children(&self, parent_pid: u32) -> Result<Vec<ProcessMetrics>> {
        let metrics = self.collect()?;
        
        Ok(metrics.processes.into_iter()
            .filter(|p| p.parent_pid == Some(parent_pid))
            .collect())
    }
    
    /// Construit l'arborescence des processus
    pub fn get_process_tree(&self, root_pid: u32) -> Result<ProcessTreeNode> {
        let process = self.collect_for_pid(root_pid)?;
        
        let children = self.get_children(root_pid)?;
        let mut child_nodes = Vec::new();
        
        for child in children {
            child_nodes.push(self.build_tree_recursive(child.pid)?);
        }
        
        Ok(ProcessTreeNode {
            process,
            children: child_nodes,
        })
    }
    
    fn build_tree_recursive(&self, pid: u32) -> Result<ProcessTreeNode> {
        let process = self.collect_for_pid(pid)?;
        let children = self.get_children(pid)?;
        
        let mut child_nodes = Vec::new();
        for child in children {
            if let Ok(node) = self.build_tree_recursive(child.pid) {
                child_nodes.push(node);
            }
        }
        
        Ok(ProcessTreeNode {
            process,
            children: child_nodes,
        })
    }
    
    /// Tue un processus (envoie SIGTERM)
    pub fn kill_process(&self, pid: u32, force: bool) -> Result<()> {
        use nix::sys::signal::{kill, Signal};
        use nix::unistd::Pid as NixPid;
        
        let signal = if force { Signal::SIGKILL } else { Signal::SIGTERM };
        
        kill(NixPid::from_raw(pid as i32), signal)
            .map_err(|e| SyspectError::SystemError(std::io::Error::new(
                std::io::ErrorKind::Other,
                format!("Impossible de tuer le processus {}: {}", pid, e)
            )))?;
        
        Ok(())
    }
}

/// Nœud d'un arbre de processus
#[derive(Debug, Clone)]
pub struct ProcessTreeNode {
    pub process: ProcessMetrics,
    pub children: Vec<ProcessTreeNode>,
}

impl Collector for ProcessCollector {
    type Data = ProcessesMetrics;
    
    fn collect(&self) -> Result<Self::Data> {
        self.collect()
    }
    
    fn is_available() -> bool {
        true // Processus toujours disponibles
    }
}
