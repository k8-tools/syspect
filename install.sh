#!/bin/bash
# Script d'installation pour Linux/macOS

set -e

# Couleurs
RED='\033[0;31m'
GREEN='\033[0;32m'
YELLOW='\033[1;33m'
BLUE='\033[0;34m'
NC='\033[0m' # No Color

echo -e "${BLUE}🔧 Installation de syspect...${NC}"

# Vérifier si Rust est installé
if ! command -v rustc &> /dev/null; then
    echo -e "${YELLOW}⚠️  Rust n'est pas installé. Installation de Rust...${NC}"
    curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh -s -- -y
    source $HOME/.cargo/env
fi

# Vérifier la version de Rust
RUST_VERSION=$(rustc --version | awk '{print $2}')
echo -e "${GREEN}✓ Rust version: $RUST_VERSION${NC}"

# Cloner le repository si nécessaire
if [ ! -f "Cargo.toml" ]; then
    echo -e "${YELLOW}📦 Clonage du repository...${NC}"
    git clone https://github.com/syspect/syspect.git /tmp/syspect
    cd /tmp/syspect
fi

# Compiler le projet
echo -e "${BLUE}🔨 Compilation de syspect...${NC}"
cargo build --release

# Créer le répertoire d'installation
INSTALL_DIR="$HOME/.local/bin"
if [ ! -d "$INSTALL_DIR" ]; then
    mkdir -p "$INSTALL_DIR"
fi

# Copier le binaire
cp target/release/syspect "$INSTALL_DIR/syspect"
chmod +x "$INSTALL_DIR/syspect"

# Vérifier si le répertoire est dans le PATH
if [[ ":$PATH:" != *":$INSTALL_DIR:"* ]]; then
    echo -e "${YELLOW}⚠️  $INSTALL_DIR n'est pas dans votre PATH${NC}"
    echo -e "${YELLOW}   Ajoutez cette ligne à votre ~/.bashrc ou ~/.zshrc:${NC}"
    echo -e "${GREEN}   export PATH=\"\$HOME/.local/bin:\$PATH\"${NC}"
fi

# Créer le répertoire de configuration
CONFIG_DIR="$HOME/.config/syspect"
mkdir -p "$CONFIG_DIR"

echo -e "${GREEN}✅ syspect installé avec succès!${NC}"
echo -e "${BLUE}📍 Emplacement: $INSTALL_DIR/syspect${NC}"
echo -e "${BLUE}🚀 Utilisation: syspect --help${NC}"

# Vérifier l'installation
if command -v syspect &> /dev/null; then
    echo -e "${GREEN}✓ syspect est disponible dans le PATH${NC}"
    syspect --version
else
    echo -e "${YELLOW}⚠️  syspect n'est pas dans le PATH${NC}"
    echo -e "${YELLOW}   Exécutez: export PATH=\"\$HOME/.local/bin:\$PATH\"${NC}"
    echo -e "${YELLOW}   Puis: syspect --version${NC}"
fi
