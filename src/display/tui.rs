//! Interface TUI interactive pour syspect
//! 
//! Fournit une interface utilisateur en mode texte interactive
//! pour la surveillance en temps réel, similaire à htop.

use crate::collectors::{
    process::{ProcessCollector, ProcessMetrics, ProcessSortBy, ProcessFilter},
    SystemCollector,
};
use crate::display::colors;

use crossterm::{
    event::{self, DisableMouseCapture, EnableMouseCapture, Event, KeyCode, KeyEventKind},
    execute,
    terminal::{disable_raw_mode, enable_raw_mode, EnterAlternateScreen, LeaveAlternateScreen},
};
use ratatui::{
    backend::CrosstermBackend,
    layout::{Alignment, Constraint, Direction, Layout, Rect},
    style::{Color, Modifier, Style},
    widgets::{
        Block, Borders, Cell, Clear, Paragraph, Row, Sparkline, Table,
    },
    Frame, Terminal,
};
use std::{
    io,
    time::{Duration, Instant},
};

/// État de l'application TUI
pub struct App {
    /// Collecteur de processus
    process_collector: ProcessCollector,
    
    /// Liste des processus affichés
    processes: Vec<ProcessMetrics>,
    
    /// Index du processus sélectionné
    selected_index: usize,
    
    /// Mode de tri actuel
    sort_by: ProcessSortBy,
    
    /// Filtre de recherche
    filter: Option<String>,
    
    /// Indique si l'application doit quitter
    should_quit: bool,
    
    /// Dernier rafraîchissement
    last_refresh: Instant,
    
    /// Intervalle de rafraîchissement
    refresh_interval: Duration,
    
    /// Historique CPU pour le graphique
    cpu_history: Vec<u64>,
    
    /// Historique mémoire pour le graphique
    memory_history: Vec<u64>,
    
    /// Mode actuel (normal, aide, confirmation)
    mode: AppMode,
    
    /// Message de confirmation
    confirm_message: Option<String>,
    
    /// Action à confirmer
    confirm_action: Option<Box<dyn FnOnce()>>,
}

#[derive(Debug, Clone, Copy, PartialEq)]
enum AppMode {
    Normal,
    Help,
    Confirm,
}

impl App {
    /// Crée une nouvelle application TUI
    pub fn new() -> crate::utils::errors::Result<Self> {
        let system_collector = SystemCollector::new();
        let process_collector = ProcessCollector::new(system_collector);
        
        Ok(Self {
            process_collector,
            processes: Vec::new(),
            selected_index: 0,
            sort_by: ProcessSortBy::CpuUsage,
            filter: None,
            should_quit: false,
            last_refresh: Instant::now(),
            refresh_interval: Duration::from_secs(2),
            cpu_history: vec![0; 60],
            memory_history: vec![0; 60],
            mode: AppMode::Normal,
            confirm_message: None,
            confirm_action: None,
        })
    }
    
    /// Rafraîchit les données
    fn refresh(&mut self) {
        let filter = ProcessFilter {
            name_contains: self.filter.clone(),
            user: None,
            min_cpu: None,
            min_memory: None,
            exclude_system: false,
        };
        
        if let Ok(metrics) = self.process_collector.collect_filtered(&filter, self.sort_by) {
            self.processes = metrics.processes;
            
            // Met à jour l'historique
            let total_cpu = metrics.total_cpu_usage as u64;
            self.cpu_history.push(total_cpu);
            if self.cpu_history.len() > 60 {
                self.cpu_history.remove(0);
            }
            
            let total_mem = (metrics.total_memory_bytes / 1024 / 1024) as u64; // En MB
            self.memory_history.push(total_mem);
            if self.memory_history.len() > 60 {
                self.memory_history.remove(0);
            }
        }
        
        // Assure que l'index sélectionné est valide
        if self.selected_index >= self.processes.len() {
            self.selected_index = self.processes.len().saturating_sub(1);
        }
        
        self.last_refresh = Instant::now();
    }
    
    /// Gère les événements clavier
    fn handle_event(&mut self, key: KeyCode) {
        match self.mode {
            AppMode::Normal => self.handle_normal_mode(key),
            AppMode::Help => self.handle_help_mode(key),
            AppMode::Confirm => self.handle_confirm_mode(key),
        }
    }
    
    fn handle_normal_mode(&mut self, key: KeyCode) {
        match key {
            KeyCode::Char('q') | KeyCode::Esc => {
                self.should_quit = true;
            }
            KeyCode::Char('h') | KeyCode::F(1) => {
                self.mode = AppMode::Help;
            }
            KeyCode::Up | KeyCode::Char('k') => {
                if self.selected_index > 0 {
                    self.selected_index -= 1;
                }
            }
            KeyCode::Down | KeyCode::Char('j') => {
                if self.selected_index + 1 < self.processes.len() {
                    self.selected_index += 1;
                }
            }
            KeyCode::Char('s') => {
                // Change le mode de tri
                self.sort_by = match self.sort_by {
                    ProcessSortBy::CpuUsage => ProcessSortBy::MemoryUsage,
                    ProcessSortBy::MemoryUsage => ProcessSortBy::Pid,
                    ProcessSortBy::Pid => ProcessSortBy::Name,
                    ProcessSortBy::Name => ProcessSortBy::Runtime,
                    ProcessSortBy::Runtime => ProcessSortBy::CpuUsage,
                };
                self.refresh();
            }
            KeyCode::Char('/') => {
                // Active le filtre (simplifié)
                self.filter = Some("firefox".to_string()); // Exemple
                self.refresh();
            }
            KeyCode::Char('k') => {
                // Demande confirmation pour tuer le processus
                if let Some(proc) = self.processes.get(self.selected_index) {
                    self.confirm_message = Some(format!(
                        "Tuer le processus {} (PID {}) ? [o/n]",
                        proc.name, proc.pid
                    ));
                    let pid = proc.pid;
                    self.confirm_action = Some(Box::new(move || {
                        // Action de suppression
                        let _ = nix::sys::signal::kill(
                            nix::unistd::Pid::from_raw(pid as i32),
                            nix::sys::signal::Signal::SIGTERM,
                        );
                    }));
                    self.mode = AppMode::Confirm;
                }
            }
            KeyCode::Char(' ') => {
                self.refresh();
            }
            _ => {}
        }
    }
    
    fn handle_help_mode(&mut self, key: KeyCode) {
        match key {
            KeyCode::Char('q') | KeyCode::Esc | KeyCode::F(1) | KeyCode::Char('h') => {
                self.mode = AppMode::Normal;
            }
            _ => {}
        }
    }
    
    fn handle_confirm_mode(&mut self, key: KeyCode) {
        match key {
            KeyCode::Char('o') | KeyCode::Char('y') => {
                if let Some(action) = self.confirm_action.take() {
                    action();
                }
                self.mode = AppMode::Normal;
                self.confirm_message = None;
            }
            KeyCode::Char('n') | KeyCode::Esc => {
                self.mode = AppMode::Normal;
                self.confirm_message = None;
                self.confirm_action = None;
            }
            _ => {}
        }
    }
    
    /// Dessine l'interface
    fn draw(&self, frame: &mut Frame) {
        let chunks = Layout::default()
            .direction(Direction::Vertical)
            .margin(1)
            .constraints([
                Constraint::Length(3),  // En-tête
                Constraint::Length(8),  // Graphiques
                Constraint::Min(10),    // Liste des processus
                Constraint::Length(3),  // Barre de statut
            ])
            .split(frame.size());
        
        // En-tête
        self.draw_header(frame, chunks[0]);
        
        // Graphiques
        self.draw_charts(frame, chunks[1]);
        
        // Liste des processus
        self.draw_process_list(frame, chunks[2]);
        
        // Barre de statut
        self.draw_status_bar(frame, chunks[3]);
        
        // Overlay selon le mode
        match self.mode {
            AppMode::Help => self.draw_help_overlay(frame),
            AppMode::Confirm => self.draw_confirm_overlay(frame),
            _ => {}
        }
    }
    
    fn draw_header(&self, frame: &mut Frame, area: Rect) {
        let header = Paragraph::new("syspect v0.1.0 - Monitoring interactif")
            .style(Style::default().fg(Color::Cyan).add_modifier(Modifier::BOLD))
            .alignment(Alignment::Center)
            .block(Block::default().borders(Borders::ALL).border_style(Style::default().fg(Color::Cyan)));
        
        frame.render_widget(header, area);
    }
    
    fn draw_charts(&self, frame: &mut Frame, area: Rect) {
        let chunks = Layout::default()
            .direction(Direction::Horizontal)
            .constraints([Constraint::Percentage(50), Constraint::Percentage(50)])
            .split(area);
        
        // Graphique CPU
        let cpu_sparkline = Sparkline::default()
            .data(&self.cpu_history)
            .max(100)
            .style(Style::default().fg(Color::Yellow))
            .block(Block::default().title("CPU %").borders(Borders::ALL));
        
        frame.render_widget(cpu_sparkline, chunks[0]);
        
        // Graphique Mémoire
        let mem_sparkline = Sparkline::default()
            .data(&self.memory_history)
            .style(Style::default().fg(Color::Green))
            .block(Block::default().title("Mémoire (MB)").borders(Borders::ALL));
        
        frame.render_widget(mem_sparkline, chunks[1]);
    }
    
    fn draw_process_list(&self, frame: &mut Frame, area: Rect) {
        let header_cells = ["PID", "Nom", "CPU%", "MEM%", "Utilisateur", "Temps"]
            .iter()
            .map(|h| Cell::from(*h).style(Style::default().fg(Color::Yellow).add_modifier(Modifier::BOLD)));
        
        let header = Row::new(header_cells)
            .style(Style::default().bg(Color::Blue))
            .height(1);
        
        let rows = self.processes.iter().enumerate().map(|(i, p)| {
            let style = if i == self.selected_index {
                Style::default().bg(Color::DarkGray).add_modifier(Modifier::BOLD)
            } else {
                Style::default()
            };
            
            let cells = vec![
                Cell::from(format!("{}", p.pid)),
                Cell::from(p.name.clone()),
                Cell::from(format!("{:.1}", p.cpu_usage)),
                Cell::from(format!("{:.1}", p.memory_percent)),
                Cell::from(p.user.clone()),
                Cell::from(p.format_runtime()),
            ];
            
            Row::new(cells).style(style)
        });
        
        let table = Table::new(rows)
            .header(header)
            .block(Block::default().title("Processus").borders(Borders::ALL))
            .widths(&[
                Constraint::Length(8),
                Constraint::Min(20),
                Constraint::Length(8),
                Constraint::Length(8),
                Constraint::Length(12),
                Constraint::Length(12),
            ]);
        
        frame.render_widget(table, area);
    }
    
    fn draw_status_bar(&self, frame: &mut Frame, area: Rect) {
        let help_text = "[↑/↓] Navigation  [s] Trier  [k] Tuer  [/] Filtrer  [h] Aide  [q] Quitter";
        
        let status = Paragraph::new(help_text)
            .style(Style::default().fg(Color::White).bg(Color::Black))
            .alignment(Alignment::Center);
        
        frame.render_widget(status, area);
    }
    
    fn draw_help_overlay(&self, frame: &mut Frame) {
        let area = centered_rect(60, 70, frame.size());
        
        let help_text = r#"
Raccourcis clavier:
─────────────────
↑/↓ ou j/k    Navigation
s               Changer le tri
/               Filtrer
k               Tuer processus
Espace          Rafraîchir
h/F1            Aide
q/Esc           Quitter

Tri disponible:
──────────────
CPU%, Mémoire%, PID, Nom, Temps
        "#;
        
        let paragraph = Paragraph::new(help_text)
            .block(Block::default().title("Aide").borders(Borders::ALL).border_style(Style::default().fg(Color::Cyan)))
            .alignment(Alignment::Left);
        
        frame.render_widget(Clear, area);
        frame.render_widget(paragraph, area);
    }
    
    fn draw_confirm_overlay(&self, frame: &mut Frame) {
        if let Some(ref message) = self.confirm_message {
            let area = centered_rect(50, 20, frame.size());
            
            let text = Paragraph::new(message.as_str())
                .block(Block::default().title("Confirmation").borders(Borders::ALL).border_style(Style::default().fg(Color::Red)))
                .alignment(Alignment::Center);
            
            frame.render_widget(Clear, area);
            frame.render_widget(text, area);
        }
    }
}

/// Exécute l'interface TUI
pub fn run_tui() -> crate::utils::errors::Result<()> {
    // Configuration du terminal
    enable_raw_mode()?;
    let mut stdout = io::stdout();
    execute!(stdout, EnterAlternateScreen, EnableMouseCapture)?;
    
    let backend = CrosstermBackend::new(stdout);
    let mut terminal = Terminal::new(backend)?;
    
    // Crée l'application
    let mut app = App::new()?;
    app.refresh();
    
    let mut last_tick = Instant::now();
    let tick_rate = Duration::from_millis(250);
    
    // Boucle principale
    loop {
        // Dessine l'interface
        terminal.draw(|f| app.draw(f))?;
        
        // Gestion du temps
        let timeout = tick_rate
            .checked_sub(last_tick.elapsed())
            .unwrap_or_else(|| Duration::from_secs(0));
        
        // Gestion des événements
        if crossterm::event::poll(timeout)? {
            if let Event::Key(key) = event::read()? {
                if key.kind == KeyEventKind::Press {
                    app.handle_event(key.code);
                }
            }
        }
        
        // Rafraîchissement périodique
        if last_tick.elapsed() >= app.refresh_interval {
            app.refresh();
            last_tick = Instant::now();
        }
        
        // Vérifie si on doit quitter
        if app.should_quit {
            break;
        }
    }
    
    // Restauration du terminal
    disable_raw_mode()?;
    execute!(
        terminal.backend_mut(),
        LeaveAlternateScreen,
        DisableMouseCapture
    )?;
    terminal.show_cursor()?;
    
    Ok(())
}

/// Calcule un rectangle centré
fn centered_rect(percent_x: u16, percent_y: u16, r: Rect) -> Rect {
    let popup_layout = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Percentage((100 - percent_y) / 2),
            Constraint::Percentage(percent_y),
            Constraint::Percentage((100 - percent_y) / 2),
        ])
        .split(r);
    
    Layout::default()
        .direction(Direction::Horizontal)
        .constraints([
            Constraint::Percentage((100 - percent_x) / 2),
            Constraint::Percentage(percent_x),
            Constraint::Percentage((100 - percent_x) / 2),
        ])
        .split(popup_layout[1])[1]
}
