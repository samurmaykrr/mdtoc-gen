# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [0.1.0] - 2025-12-16

### Added
- Initial release of mdtoc-gen
- Core library functionality:
  - Header extraction with CommonMark support
  - TOC generation with customizable options
  - GitHub-compatible slug generation
  - Unicode support for headers and slugs
  - Duplicate header handling
  - Pattern-based header exclusion
- Full-featured CLI tool:
  - `generate` - Generate TOC to stdout
  - `update` - Update TOC in files
  - `check` - Verify TOC is up-to-date
  - `init` - Create configuration file
  - `completions` - Generate shell completions
- Shell completions support:
  - Bash
  - Zsh
  - Fish
  - PowerShell
  - Elvish
- YAML frontmatter support:
  - Automatically strips frontmatter before parsing
  - TOC positioned after frontmatter
- Configuration system:
  - TOML-based config files
  - Customizable TOC style, depth, indentation
  - Exclusion patterns for headers and directories
- Comprehensive test suite:
  - 80 unit tests
  - 20 documentation tests
  - Integration tests
- Installation helper script (`install-completions.sh`)

### Features
- **Flexible TOC Generation**
  - Ordered and unordered lists
  - Customizable indentation (spaces or tabs)
  - Min/max depth control
  - GitHub and GitLab slug styles
  
- **Smart Updates**
  - Preserves existing content
  - Handles TOC markers (`<!-- TOC -->` ... `<!-- /TOC -->`)
  - Dry-run mode for safe testing
  - Recursive directory processing

- **Developer-Friendly**
  - Well-documented API
  - Extensive examples
  - Error handling with helpful messages
  - Colored terminal output

### Documentation
- README.md with library and CLI usage
- CLI_USAGE.md with comprehensive CLI guide
- IMPLEMENTATION_SUMMARY.md documenting architecture
- API documentation with examples
- Installation guide for shell completions

[0.1.0]: https://github.com/yourusername/mdtoc-gen/releases/tag/v0.1.0
