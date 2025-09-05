use clap::{Parser, Subcommand, Args};

#[derive(Parser)]
#[command(name = "ctrlz")]
#[command(about = "Your mind has a ctrl+z - Cognitive capture and search system")]
#[command(version = "0.1.0")]
#[command(long_about = None)]
pub struct Cli {
    #[command(subcommand)]
    pub command: Option<Commands>,
}

#[derive(Subcommand)]
pub enum Commands {
    /// Search for similar episodes by semantic content
    Search {
        /// Search term
        query: String,
        
        #[command(flatten)]
        filters: SearchFilters,
    },
    /// View timeline of recent episodes
    Replay {
        #[command(flatten)]
        filters: ReplayFilters,
    },
    /// Generate activity summary
    Summary {
        #[command(flatten)]
        filters: SummaryFilters,
    },
    /// Show current system status
    Status,
    /// Activate manual context restoration
    Restore,
    /// Provide feedback about episodes
    Feedback {
        /// Episode ID
        episode_id: String,
        /// Feedback type
        #[arg(value_enum)]
        feedback_type: FeedbackType,
        /// Optional comment (required for 'comment' type)
        comment: Option<String>,
    },
    /// Show feedback statistics
    FeedbackStats,
    /// Show quick start guide
    Onboard,
    /// Show system version
    Version,
}

#[derive(Args)]
pub struct SearchFilters {
    /// Filter by sentiment
    #[arg(long, short = 's')]
    #[arg(value_parser = ["focused", "collaborative", "frustrated", "curious", "productive", "creative", "neutral"])]
    pub sentiment: Option<String>,
    
    /// Filter by episode type
    #[arg(long, short = 't')]
    #[arg(value_parser = ["window", "analysis"])]
    pub episode_type: Option<String>,
    
    /// Filter by days back
    #[arg(long, short = 'd')]
    pub days: Option<u64>,
    
    /// Limit number of results (maximum 20)
    #[arg(long, short = 'l')]
    pub limit: Option<usize>,
}

#[derive(Args)]
pub struct ReplayFilters {
    /// Filter by sentiment
    #[arg(long, short = 's')]
    #[arg(value_parser = ["focused", "collaborative", "frustrated", "curious", "productive", "creative", "neutral"])]
    pub sentiment: Option<String>,
    
    /// Filter by episode type
    #[arg(long, short = 't')]
    #[arg(value_parser = ["window", "analysis"])]
    pub episode_type: Option<String>,
    
    /// Filter by days back
    #[arg(long, short = 'd')]
    pub days: Option<u64>,
    
    /// Limit number of results (maximum 50)
    #[arg(long, short = 'l')]
    pub limit: Option<usize>,
    
    /// Output format
    #[arg(long, short = 'f')]
    #[arg(value_parser = ["compact", "detailed"])]
    pub format: Option<String>,
    
    /// Show detailed statistics
    #[arg(long)]
    pub stats: bool,
}

#[derive(Args)]
pub struct SummaryFilters {
    /// Summary format
    #[arg(long, short = 'f', default_value = "daily")]
    #[arg(value_parser = ["standup", "weekly", "daily", "brief"])]
    pub format: String,
    
    /// Days back to include
    #[arg(long, short = 'd')]
    pub days: Option<u64>,
    
    /// Filter by sentiment
    #[arg(long, short = 's')]
    #[arg(value_parser = ["focused", "collaborative", "frustrated", "curious", "productive", "creative", "neutral"])]
    pub sentiment: Option<String>,
    
    /// Include detailed statistics
    #[arg(long)]
    pub stats: bool,
}

#[derive(clap::ValueEnum, Clone)]
pub enum FeedbackType {
    Positive,
    Negative,
    Comment,
}

impl std::fmt::Display for FeedbackType {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            FeedbackType::Positive => write!(f, "positive"),
            FeedbackType::Negative => write!(f, "negative"),
            FeedbackType::Comment => write!(f, "comment"),
        }
    }
}


impl SearchFilters {
    pub fn to_legacy_filters(&self) -> crate::SearchFilters {
        crate::SearchFilters {
            sentiment: self.sentiment.clone(),
            episode_type: self.episode_type.clone(),
            days_back: self.days,
            limit: self.limit,
        }
    }
}

impl ReplayFilters {
    pub fn to_legacy_filters(&self) -> crate::ReplayFilters {
        crate::ReplayFilters {
            sentiment: self.sentiment.clone(),
            episode_type: self.episode_type.clone(),
            days_back: self.days,
            limit: self.limit,
            format: self.format.clone(),
            stats: self.stats,
        }
    }
}

impl SummaryFilters {
    pub fn to_legacy_filters(&self) -> crate::SummaryFilters {
        let days_back = self.days.or_else(|| {
            // Default days back based on format
            Some(match self.format.as_str() {
                "standup" | "daily" => 1,
                "weekly" => 7,
                "brief" => 3,
                _ => 1,
            })
        });

        crate::SummaryFilters {
            format: Some(self.format.clone()),
            days_back,
            sentiment_filter: self.sentiment.clone(),
            include_stats: self.stats,
        }
    }
}