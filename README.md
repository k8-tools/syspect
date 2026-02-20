# 🔍 syspect

**syspect** est un outil CLI en Rust pour la surveillance et l'analyse des performances système en temps réel.

![Version](https://img.shields.io/badge/version-0.1.0-blue)
![Rust](https://img.shields.io/badge/rust-2021-orange)
![License](https://img.shields.io/badge/license-MIT-green)

## ✨ Fonctionnalités

- 📊 **Surveillance des processus** - Liste, filtre et tri des processus par CPU, mémoire, PID
- 🖥️ **Interface TUI interactive** - Mode `top` avec navigation au clavier et graphiques en temps réel
- 💾 **Analyse des disques** - Utilisation, espace libre, alertes sur seuils
- 🌐 **Monitoring réseau** - Débit, interfaces, connexions actives
- 🔍 **Détails des processus** - Arborescence, fichiers ouverts, variables d'environnement
- 📈 **Rapports** - Export JSON, CSV, tableaux formatés
- 🚨 **Alertes système** - Notifications sur dépassement de seuils (CPU, mémoire, disque)
- 🎨 **Affichage coloré** - Barres de progression, indicateurs visuels, thèmes

## 🚀 Installation

### Prérequis

- Rust 1.70+ et Cargo
- Linux, macOS ou Windows

### Compilation

```bash
# Cloner le repository
git clone https://github.com/syspect/syspect.git
cd syspect

# Compiler en mode release
cargo build --release

# L'executable se trouve dans target/release/syspect
```

### Installation locale

```bash
cargo install --path .
```

## 📖 Utilisation

### Commandes principales

#### `ps` - Liste des processus

```bash
# Liste simple triée par CPU
syspect ps

# Tri par mémoire avec filtre
syspect ps --sort mem --filter firefox

# Mode surveillance continue (rafraîchissement auto)
syspect ps --watch
```

#### `top` - Surveillance interactive

```bash
# Interface TUI complète (type htop)
syspect top

# Avec intervalle personnalisé
syspect top --interval 5
```

#### `disk` - Analyse des disques

```bash
# Tous les disques
syspect disk

# Disque spécifique avec alerte à 90%
syspect disk --mount / --alert 90

# Tailles lisibles (KB, MB, GB)
syspect disk --human
```

#### `net` - Monitoring réseau

```bash
# Toutes les interfaces
syspect net

# Interface spécifique avec débit
syspect net --interface eth0 --bandwidth

# Avec connexions actives
syspect net --connections
```

#### `process` - Détails d'un processus

```bash
# Informations de base
syspect process 1234

# Avec arborescence complète
syspect process 1234 --tree

# Variables d'environnement et fichiers ouverts
syspect process 1234 --env --files
```

#### `report` - Génération de rapports

```bash
# Rapport texte dans la console
syspect report

# Export JSON
syspect report --format json --output system.json

# Export CSV
syspect report --format csv --output system.csv
```

#### `alert` - Surveillance avec alertes

```bash
# Surveillance avec seuils personnalisés
syspect alert --cpu 80 --mem 90

# Mode daemon (arrière-plan)
syspect alert --daemon --cpu 75 --mem 85
```

## 🎨 Exemples de sortie

### Liste des processus

```
📋 Liste des processus
47 processus trouvés

┌────────┬────────────────┬────────┬────────┬────────────┬────────┐
│  PID   │ Nom            │   CPU% │   MEM% │ Utilisateur│ État   │
├────────┼────────────────┼────────┼────────┼────────────┼────────┤
│  1234  │ 🌐 firefox     │  25.3% │  12.1% │ alice      │ ▶      │
│  5678  │ 📝 code        │  18.7% │  24.3% │ alice      │ ▶      │
│  9012  │ 🦀 rustc       │  12.1% │   8.4% │ alice      │ ▶      │
└────────┴────────────────┴────────┴────────┴────────────┴────────┘
```

### Analyse disque

```
💾 Analyse des disques

✅ /dev/sda1 (/) - SSD (ext4)
  ████████████████░░░░░░░░░░░░░░ 45.2% 120GB / 267GB

⚠️  /dev/sda2 (/home) - SSD (ext4)
  ██████████████████████████████░ 92.1% 890GB / 967GB
  ALERTE: Seuil de 90% dépassé!
```

### Rapport système

```
╔══════════════════════════════════════════════════════════════════╗
║                    SYSTÈME REPORT - syspect v0.1.0                ║
╚══════════════════════════════════════════════════════════════════╝

🔲 PROCESSEUR
  Modèle: AMD Ryzen 9 5900X
  Cœurs: 12 physiques, 24 logiques
  Utilisation: 15.3% ███░░░░░░░░░░░░░░░░░

🧠 MÉMOIRE
  Total: 32GB
  Utilisée: 8.2GB / 32GB (25.6%)
  ██████░░░░░░░░░░░░░░░░░░░░░░░░░░
```

## ⚙️ Configuration

Le fichier de configuration se trouve dans `~/.config/syspect/config.toml` :

```toml
[general]
refresh_interval = 2
output_format = "table"
enable_colors = true

[alerts]
cpu_threshold = 80.0
memory_threshold = 90.0
disk_threshold = 90.0
desktop_notifications = true
cooldown_seconds = 300

[display]
process_count = 20
size_unit = "human"
color_theme = "default"

[collectors]
include_system_processes = false
history_size = 100
```

## 🛠️ Architecture

```
syspect/
├── src/
│   ├── main.rs           # Point d'entrée CLI
│   ├── lib.rs            # Bibliothèque publique
│   ├── app.rs            # Orchestration
│   ├── collectors/       # Collecte des métriques
│   │   ├── cpu.rs
│   │   ├── memory.rs
│   │   ├── disk.rs
│   │   ├── network.rs
│   │   └── process.rs
│   ├── display/          # Affichage
│   │   ├── table.rs
│   │   ├── tui.rs
│   │   ├── colors.rs
│   │   └── widgets.rs
│   ├── alerts/           # Système d'alertes
│   │   ├── thresholds.rs
│   │   └── notifier.rs
│   ├── exporters/        # Export de données
│   │   ├── json.rs
│   │   ├── csv.rs
│   │   └── report.rs
│   ├── watchers/         # Surveillance continue
│   │   ├── continuous.rs
│   │   └── interval.rs
│   └── utils/            # Utilitaires
│       ├── errors.rs
│       ├── config.rs
│       └── helpers.rs
```

## 📦 Dépendances principales

- **clap** - Parsing des arguments CLI
- **sysinfo** - Métriques système cross-platform
- **ratatui** + **crossterm** - Interface TUI
- **colored** - Couleurs dans la console
- **serde** + **serde_json** - Sérialisation
- **notify-rust** - Notifications desktop
- **anyhow** + **thiserror** - Gestion d'erreurs

## 🧪 Tests

```bash
# Tests unitaires
cargo test

# Tests avec couverture
cargo tarpaulin --out Html

# Benchmark
cargo bench
```

## 🤝 Contribution

Les contributions sont les bienvenues !

1. Fork le projet
2. Créez une branche (`git checkout -b feature/AmazingFeature`)
3. Committez vos changements (`git commit -m 'Add some AmazingFeature'`)
4. Push vers la branche (`git push origin feature/AmazingFeature`)
5. Ouvrez une Pull Request

## 📝 License

Distribué sous licence MIT. Voir `LICENSE` pour plus d'informations.

## 🙏 Remerciements

- [sysinfo](https://github.com/GuillaumeGomez/sysinfo) - Bibliothèque de métriques système
- [ratatui](https://github.com/ratatui-org/ratatui) - Framework TUI
- [clap](https://github.com/clap-rs/clap) - Parser d'arguments

---

<p align="center">
  Fait avec ❤️ en Rust
</p>
