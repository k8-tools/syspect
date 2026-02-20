//! syspect - Outil d'inspection et de monitoring système en temps réel
//! 
//! Point d'entrée principal de l'application CLI.

use clap::{Parser, Subcommand};
use colored::Colorize;

mod app;
mod collectors;
mod display;
mod alerts;
mod exporters;
mod watchers;
mod utils;

use app::App;
use display::{print_banner, print_quick_help};

/// syspect - Outil de surveillance système
#[derive(Parser)]
#[command(name = "syspect")]
#[command(about = "Outil d'inspection et de monitoring système en temps réel")]
#[command(version = "0.1.0")]
struct Cli {
    /// Active le mode verbeux
    #[arg(short, long, global = true)]
    verbose: bool,
    
    /// Désactive les couleurs
    #[arg(long, global = true)]
    no_color: bool,
    
    /// Commande à exécuter
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    /// Liste les processus en cours
    Ps {
        /// Tri des processus (cpu, mem, pid, name)
        #[arg(short, long)]
        sort: Option<String>,
        
        /// Filtre par nom
        #[arg(short, long)]
        filter: Option<String>,
        
        /// Mode surveillance continue
        #[arg(short, long)]
        watch: bool,
    },
    
    /// Surveillance interactive des processus (interface TUI)
    Top {
        /// Intervalle de rafraîchissement en secondes
        #[arg(short, long)]
        interval: Option<u64>,
        
        /// Nombre d'affichages avant arrêt
        #[arg(short, long)]
        count: Option<usize>,
    },
    
    /// Analyse de l'utilisation disque
    Disk {
        /// Point de montage spécifique
        #[arg(short, long)]
        mount: Option<String>,
        
        /// Affiche les tailles en format lisible
        #[arg(short, long)]
        human: bool,
        
        /// Seuil d'alerte en pourcentage
        #[arg(short, long)]
        alert: Option<f32>,
    },
    
    /// Monitoring réseau
    Net {
        /// Interface spécifique
        #[arg(short, long)]
        interface: Option<String>,
        
        /// Affiche les connexions actives
        #[arg(short, long)]
        connections: bool,
        
        /// Affiche le débit en direct
        #[arg(short, long)]
        bandwidth: bool,
    },
    
    /// Analyse détaillée d'un processus
    Process {
        /// PID du processus
        pid: u32,
        
        /// Affiche l'arborescence des processus enfants
        #[arg(short, long)]
        tree: bool,
        
        /// Affiche les fichiers ouverts
        #[arg(short, long)]
        files: bool,
        
        /// Affiche les variables d'environnement
        #[arg(short, long)]
        env: bool,
    },
    
    /// Génère un rapport complet
    Report {
        /// Format de sortie (json, csv, table)
        #[arg(short, long)]
        format: Option<String>,
        
        /// Fichier de sortie
        #[arg(short, long)]
        output: Option<String>,
    },
    
    /// Configuration d'alertes système
    Alert {
        /// Seuil d'alerte CPU
        #[arg(short, long)]
        cpu: Option<f32>,
        
        /// Seuil d'alerte mémoire
        #[arg(short, long)]
        mem: Option<f32>,
        
        /// Mode daemon (arrière-plan)
        #[arg(short, long)]
        daemon: bool,
    },
}

fn main() {
    let cli = Cli::parse();
    
    // Gestion des couleurs
    if cli.no_color {
        colored::control::set_override(false);
    }
    
    // Affiche la bannière pour certaines commandes
    match &cli.command {
        Commands::Ps { .. } | Commands::Top { .. } | Commands::Report { .. } => {
            print_banner();
        }
        _ => {}
    }
    
    // Initialise le logging si mode verbeux
    if cli.verbose {
        tracing_subscriber::fmt::init();
    }
    
    // Crée l'application
    let mut app = match App::new() {
        Ok(app) => app,
        Err(e) => {
            eprintln!("{} Erreur d'initialisation: {}", "❌".red(), e);
            std::process::exit(1);
        }
    };
    
    // Exécute la commande
    let result = match cli.command {
        Commands::Ps { sort, filter, watch } => {
            app.run_ps(sort, filter, watch)
        }
        Commands::Top { interval, count } => {
            app.run_top(interval, count)
        }
        Commands::Disk { mount, human, alert } => {
            app.run_disk(mount, human, alert)
        }
        Commands::Net { interface, connections, bandwidth } => {
            app.run_net(interface, connections, bandwidth)
        }
        Commands::Process { pid, tree, files, env } => {
            app.run_process(pid, tree, files, env)
        }
        Commands::Report { format, output } => {
            app.run_report(format, output)
        }
        Commands::Alert { cpu, mem, daemon } => {
            app.run_alert(cpu, mem, daemon)
        }
    };
    
    // Gestion des erreurs
    if let Err(e) = result {
        eprintln!("{} Erreur: {}", "❌".red(), e);
        std::process::exit(1);
    }
}
