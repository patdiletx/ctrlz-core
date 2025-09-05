use clap::{Parser, Subcommand, Args};

#[derive(Parser)]
#[command(name = "ctrlz")]
#[command(about = "Tu mente tiene un ctrl+z - Sistema cognitivo de captura y búsqueda")]
#[command(version = "0.1.0")]
pub struct Cli {
    #[command(subcommand)]
    pub command: Option<Commands>,
}

#[derive(Subcommand)]
pub enum Commands {
    /// Buscar episodios similares por contenido semántico
    Search {
        /// Término de búsqueda
        query: String,
        
        #[command(flatten)]
        filters: SearchFilters,
    },
    /// Ver línea de tiempo de episodios recientes
    Replay {
        #[command(flatten)]
        filters: ReplayFilters,
    },
    /// Mostrar estado actual del sistema
    Status,
}

#[derive(Args)]
pub struct SearchFilters {
    /// Filtrar por sentimiento
    #[arg(long, short = 's')]
    #[arg(value_parser = ["focused", "collaborative", "frustrated", "curious", "productive", "creative", "neutral"])]
    pub sentiment: Option<String>,
    
    /// Filtrar por tipo de episodio
    #[arg(long, short = 't')]
    #[arg(value_parser = ["window", "analysis"])]
    pub episode_type: Option<String>,
    
    /// Filtrar por días atrás
    #[arg(long, short = 'd')]
    pub days: Option<u64>,
    
    /// Limitar número de resultados (máximo 20)
    #[arg(long, short = 'l')]
    pub limit: Option<usize>,
}

#[derive(Args)]
pub struct ReplayFilters {
    /// Filtrar por sentimiento
    #[arg(long, short = 's')]
    #[arg(value_parser = ["focused", "collaborative", "frustrated", "curious", "productive", "creative", "neutral"])]
    pub sentiment: Option<String>,
    
    /// Formato de salida
    #[arg(long, short = 'f')]
    #[arg(value_parser = ["compact", "detailed"])]
    pub format: Option<String>,
    
    /// Mostrar estadísticas detalladas
    #[arg(long)]
    pub stats: bool,
}

fn main() {
    let cli = Cli::parse();
    
    match cli.command {
        Some(Commands::Search { query, filters }) => {
            println!("🔍 Búsqueda: '{}'", query);
            if let Some(sentiment) = filters.sentiment {
                println!("  Sentimiento: {}", sentiment);
            }
            if let Some(episode_type) = filters.episode_type {
                println!("  Tipo: {}", episode_type);
            }
            if let Some(days) = filters.days {
                println!("  Días: {}", days);
            }
            if let Some(limit) = filters.limit {
                println!("  Límite: {}", limit);
            }
        },
        Some(Commands::Replay { filters }) => {
            println!("🔁 Replay de episodios");
            if let Some(sentiment) = filters.sentiment {
                println!("  Sentimiento: {}", sentiment);
            }
            if let Some(format) = filters.format {
                println!("  Formato: {}", format);
            }
            if filters.stats {
                println!("  Estadísticas: activadas");
            }
        },
        Some(Commands::Status) => {
            println!("📊 Estado del sistema");
        },
        None => {
            println!("🎯 CogniFlow CLI - Usa --help para ver comandos disponibles");
        }
    }
}