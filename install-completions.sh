#!/bin/bash
# Installation script for mdtoc shell completions

set -e

echo "mdtoc Shell Completions Installer"
echo "=================================="
echo ""

# Detect shell
SHELL_NAME=$(basename "$SHELL")

case "$SHELL_NAME" in
  bash)
    COMP_DIR="$HOME/.local/share/bash-completion/completions"
    mkdir -p "$COMP_DIR"
    mdtoc completions bash > "$COMP_DIR/mdtoc"
    echo "✓ Installed Bash completions to: $COMP_DIR/mdtoc"
    echo "  Reload your shell or run: source ~/.bashrc"
    ;;
  
  zsh)
    COMP_DIR="$HOME/.zsh/completion"
    mkdir -p "$COMP_DIR"
    mdtoc completions zsh > "$COMP_DIR/_mdtoc"
    echo "✓ Installed Zsh completions to: $COMP_DIR/_mdtoc"
    echo "  Add to ~/.zshrc if not present:"
    echo "    fpath=(~/.zsh/completion \$fpath)"
    echo "    autoload -Uz compinit && compinit"
    echo "  Then reload: source ~/.zshrc"
    ;;
  
  fish)
    COMP_DIR="$HOME/.config/fish/completions"
    mkdir -p "$COMP_DIR"
    mdtoc completions fish > "$COMP_DIR/mdtoc.fish"
    echo "✓ Installed Fish completions to: $COMP_DIR/mdtoc.fish"
    echo "  Completions will be loaded automatically"
    ;;
  
  *)
    echo "Unsupported shell: $SHELL_NAME"
    echo ""
    echo "Supported shells: bash, zsh, fish"
    echo "You can manually install completions using:"
    echo "  mdtoc completions <shell>"
    exit 1
    ;;
esac

echo ""
echo "Installation complete!"
