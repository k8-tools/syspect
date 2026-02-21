# Commandes disponibles dans syspect

## Commandes principales

### `ps` - Liste des processus
```bash
syspect ps [OPTIONS]
```
Options :
- `-s, --sort <SORT>` - Tri des processus (cpu, mem, pid, name)
- `-f, --filter <FILTER>` - Filtre par nom
- `-w, --watch` - Mode surveillance continue
- `-v, --verbose` - Mode verbeux
- `--no-color` - Désactive les couleurs

### `top` - Interface TUI interactive
```bash
syspect top [OPTIONS]
```
Options :
- `-i, --interval <INTERVAL>` - Intervalle de rafraîchissement en secondes
- `-c, --count <COUNT>` - Nombre d'affichages avant arrêt
- `-v, --verbose` - Mode verbeux
- `--no-color` - Désactive les couleurs

### `disk` - Analyse des disques
```bash
syspect disk [OPTIONS]
```
Options :
- `-m, --mount <MOUNT>` - Point de montage spécifique
- `-H, --human` - Affiche les tailles en format lisible
- `-a, --alert <ALERT>` - Seuil d'alerte en pourcentage
- `-v, --verbose` - Mode verbeux
- `--no-color` - Désactive les couleurs

### `net` - Monitoring réseau
```bash
syspect net [OPTIONS]
```
Options :
- `-i, --interface <INTERFACE>` - Interface spécifique
- `-c, --connections` - Affiche les connexions actives
- `-b, --bandwidth` - Affiche le débit en direct
- `-v, --verbose` - Mode verbeux
- `--no-color` - Désactive les couleurs

### `process` - Détails d'un processus
```bash
syspect process <PID> [OPTIONS]
```
Arguments :
- `<PID>` - PID du processus

Options :
- `-t, --tree` - Affiche l'arborescence des processus enfants
- `-f, --files` - Affiche les fichiers ouverts
- `-e, --env` - Affiche les variables d'environnement
- `-v, --verbose` - Mode verbeux
- `--no-color` - Désactive les couleurs

### `report` - Génération de rapports
```bash
syspect report [OPTIONS]
```
Options :
- `-f, --format <FORMAT>` - Format de sortie (json, csv, table)
- `-o, --output <OUTPUT>` - Fichier de sortie
- `-v, --verbose` - Mode verbeux
- `--no-color` - Désactive les couleurs

### `alert` - Configuration d'alertes
```bash
syspect alert [OPTIONS]
```
Options :
- `-c, --cpu <CPU>` - Seuil d'alerte CPU
- `-m, --mem <MEM>` - Seuil d'alerte mémoire
- `-d, --daemon` - Mode daemon (arrière-plan)
- `-v, --verbose` - Mode verbeux
- `--no-color` - Désactive les couleurs

## Options globales
- `-v, --verbose` - Active le mode verbeux
- `--no-color` - Désactive les couleurs
- `-h, --help` - Affiche l'aide
- `-V, --version` - Affiche la version

## Exemples d'utilisation

```bash
# Liste des processus triés par CPU
syspect ps --sort cpu

# Surveillance continue des processus
syspect ps --watch

# Analyse des disques avec alerte à 80%
syspect disk --alert 80

# Détails du processus PID 1 avec arborescence
syspect process 1 --tree

# Rapport en format JSON
syspect report --format json --output report.json

# Monitoring réseau de l'interface eth0
syspect net --interface eth0 --bandwidth

# Alerte avec seuils personnalisés en mode daemon
syspect alert --cpu 80 --mem 90 --daemon
