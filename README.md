# ctrlz - Your Mind Has a Ctrl+Z

> Open-source cognitive memory system that tracks your digital activity and helps restore context when switching between tasks.

[![License: MIT](https://img.shields.io/badge/License-MIT-yellow.svg)](https://opensource.org/licenses/MIT)
[![Rust](https://img.shields.io/badge/rust-%23000000.svg?style=flat&logo=rust&logoColor=white)](https://www.rust-lang.org/)

## 🧠 What is ctrlz?

**ctrlz** is an intelligent productivity tool that automatically captures your work context and helps you restore focus when switching between tasks. Think of it as "undo" for your attention span.

### Core Features (Always Free)

- 🧠 **Automatic Activity Tracking** - Monitors your active windows and creates cognitive episodes
- 🔍 **Semantic Search** - Find past work sessions using natural language queries
- 📊 **Activity Scoring** - Intelligent productivity insights based on your work patterns  
- 🔄 **Proactive Restoration** - Get context back when returning from distractions
- 📝 **Work Session Summaries** - Daily, weekly, and custom timeframe reports
- 💭 **Cognitive Episodes** - Structured memory of your work sessions with sentiment analysis

## 🚀 Quick Start

### Prerequisites

1. **Install Ollama** from [ollama.com](https://ollama.com)
2. **Pull required models**:
   ```bash
   ollama pull llava:7b      # For visual analysis
   ollama pull all-minilm    # For text embeddings
   ```

### Installation

```bash
# Clone the repository
git clone https://github.com/ctrlz-dev/ctrlz.git
cd ctrlz

# Build the project
cargo build --release

# Run ctrlz
cargo run
```

### Basic Usage

```bash
# Search your work history
cargo run search "programming rust"
cargo run search "important meeting"

# View recent activity timeline  
cargo run replay --days=1

# Get today's work summary
cargo run summary --format=daily

# Check system status
cargo run status

# Get help with context restoration
cargo run restore

# Provide feedback to improve search results
cargo run feedback <episode_id> positive
```

## 📋 Available Commands

| Command | Description | Example |
|---------|-------------|---------|
| `search <query>` | Semantic search through episodes | `search "debugging api issues"` |
| `replay` | View timeline of recent episodes | `replay --days=7 --format=compact` |
| `summary` | Generate work summaries | `summary --format=weekly` |
| `status` | Show system status and recent activity | `status` |
| `restore` | Manual context restoration help | `restore` |
| `feedback <id> <type>` | Improve AI with feedback | `feedback abc123 positive` |
| `onboard` | First-time setup guide | `onboard` |

### Search Filters

```bash
# Filter by sentiment
cargo run search "coding" --sentiment=focused

# Filter by episode type
cargo run replay --type=window --days=1

# Limit results
cargo run search "meeting" --limit=5

# Combine filters
cargo run replay --sentiment=productive --days=7 --format=compact --stats
```

## 🏗️ Architecture

### Core Components

```
src/
├── main.rs              # CLI entry point and command routing
├── activity_scorer.rs   # Productivity scoring algorithm
├── cli.rs              # Command-line interface definitions
├── onboarding.rs       # First-time user setup
├── restoration.rs      # Context restoration system
├── visual/
│   ├── capture.rs      # Smart screenshot capture
│   └── analyzer.rs     # Visual analysis with LLaVA
└── memory/
    ├── cognitive.rs    # Cognitive episode definitions
    ├── storage.rs      # SQLite database operations
    ├── vector.rs       # sqlite-vec for embeddings
    └── search.rs       # Semantic search implementation
```

### Data Storage

- **SQLite Database**: `./ctrlz.db` - Stores episodes and metadata
- **Vector Database**: `./ctrlz_vectors.db` - Semantic embeddings for search
- **Local Only**: All data stays on your machine, no cloud sync

## 🛠️ Development

### Building from Source

```bash
# Development build
cargo build

# Release build  
cargo build --release

# Run tests
cargo test

# Check compilation
cargo check
```

### Database Schema

The system uses two SQLite databases:

1. **Main Database** (`ctrlz.db`):
   - `episodes` - Cognitive work sessions
   - `feedback` - User feedback for ML improvement

2. **Vector Database** (`ctrlz_vectors.db`):
   - Embeddings for semantic search
   - Managed by sqlite-vec extension

### Dependencies

- **Ollama**: Local AI models for analysis
- **SQLite**: Local data storage
- **sqlite-vec**: Vector similarity search
- **Tauri**: Desktop application framework
- **Clap**: Command-line interface

## 📊 How It Works

1. **Activity Monitoring**: ctrlz monitors your active window title
2. **Episode Creation**: Groups activity into meaningful work sessions
3. **Visual Analysis**: Takes intelligent screenshots and analyzes them with LLaVA
4. **Semantic Embedding**: Creates searchable embeddings of your work context
5. **Smart Search**: Find past work using natural language queries
6. **Context Restoration**: Helps you regain focus when switching contexts

## 🤝 Contributing

We welcome contributions! Here's how to get started:

1. Fork the repository
2. Create a feature branch: `git checkout -b feature/amazing-feature`
3. Make your changes and test them
4. Run `cargo fmt` and `cargo clippy`
5. Commit your changes: `git commit -m 'Add amazing feature'`
6. Push to the branch: `git push origin feature/amazing-feature`
7. Open a Pull Request

### Development Guidelines

- Follow Rust best practices and idiomatic code
- Add tests for new functionality
- Update documentation for user-facing changes
- Ensure compatibility with latest stable Rust

## 📝 License

This project is licensed under the MIT License - see the [LICENSE](LICENSE) file for details.

## ❓ FAQ

### Does ctrlz work without internet?
Yes! All processing happens locally. You only need internet to initially download Ollama models.

### What data does ctrlz collect?
ctrlz only stores data locally on your machine. No telemetry, no cloud sync, no external data transmission.

### How much storage does it use?
Typically 10-50MB for the database, depending on usage. The SQLite database auto-manages size efficiently.

### Can I customize the AI models?
Yes! ctrlz works with any Ollama-compatible models. You can experiment with different vision and embedding models.

### What platforms are supported?
Currently Windows, with Linux and macOS support planned.

## 🆘 Support

- 📖 **Documentation**: Check the `/docs` folder for detailed guides
- 🐛 **Bug Reports**: [Open an issue](https://github.com/ctrlz-dev/ctrlz/issues)
- 💡 **Feature Requests**: [Start a discussion](https://github.com/ctrlz-dev/ctrlz/discussions)
- 💬 **Community**: Join our discussions for help and ideas

## 🚀 Roadmap

- [ ] Linux and macOS support
- [ ] Web dashboard for visualization
- [ ] Plugin system for external integrations
- [ ] Advanced productivity analytics
- [ ] Team/collaborative features
- [ ] Mobile companion app

---

**Made with ❤️ by the ctrlz community**

*Your mind deserves a ctrl+z.*