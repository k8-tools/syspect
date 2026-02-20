# Corrections des erreurs de compilation syspect

## Fichiers à corriger:

### 1. Utils
- [ ] src/utils/errors.rs - Ajouter From<anyhow::Error>
- [ ] src/utils/helpers.rs - Vérifier format_uptime

### 2. Collecteurs
- [ ] src/collectors/mod.rs - Corriger refresh_cpu_all()
- [ ] src/collectors/network.rs - API sysinfo 0.30
- [ ] src/collectors/process.rs - API sysinfo 0.30

### 3. Affichage
- [ ] src/display/widgets.rs - Corriger boucle for ligne 379
- [ ] src/display/tui.rs - Supprimer generic Frame<B>
- [ ] src/display/colors.rs - Vérifier colored_bar

### 4. Alerts
- [ ] src/alerts/mod.rs - Ajouter use colored::Colorize
- [ ] src/alerts/thresholds.rs - Corriger Severity::Warning

### 5. Watchers
- [ ] src/watchers/mod.rs - Ajouter Debug sur SystemCollector, colored::Colorize
- [ ] src/watchers/continuous.rs - Corriger format string et clones
- [ ] src/watchers/interval.rs - Ajouter colored::Colorize

### 6. App et Exporters
- [ ] src/app.rs - Corriger WatchConfig, metrics scope, colored_bar
- [ ] src/exporters/mod.rs - Corriger méthodes associées System
- [ ] src/exporters/csv.rs - Corriger conversions d'erreurs
- [ ] src/exporters/report.rs - Corriger format_uptime

## Progression: 0/15 fichiers corrigés
