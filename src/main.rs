// For CLI functionality, we need console access - removed windows_subsystem
// This ensures the binary can output to console properly

use clap::Parser;
mod cli;
use cli::{Cli, Commands, FeedbackType};
#[cfg(windows)]
use windows_sys::Win32::UI::WindowsAndMessaging::{GetForegroundWindow, GetWindowTextW, GetWindowTextLengthW};

mod activity_scorer;

mod restoration;
use restoration::RestorationSystem;

mod onboarding;
use onboarding::OnboardingSystem;

mod visual {
    pub mod capture;
    pub mod analyzer;
}

mod memory {
    pub mod cognitive;
    pub mod storage;
    pub mod search;
    pub mod vector;
}

use memory::storage::Storage;
use memory::search::EmbeddingSearch;

#[derive(Debug, Default)]
struct SearchFilters {
    sentiment: Option<String>,
    episode_type: Option<String>, // "window" or "analysis"
    days_back: Option<u64>,
    limit: Option<usize>,
}

#[derive(Debug, Default)]
struct ReplayFilters {
    sentiment: Option<String>,
    episode_type: Option<String>, // "window" or "analysis"
    days_back: Option<u64>,
    limit: Option<usize>,
    format: Option<String>, // "compact" or "detailed"
    stats: bool, // show statistics
}

#[derive(Debug, Default)]
struct SummaryFilters {
    format: Option<String>, // "standup", "weekly", "daily", "brief"
    days_back: Option<u64>,
    sentiment_filter: Option<String>,
    include_stats: bool,
}

#[cfg(windows)]
fn get_active_window_title() -> Option<String> {
    unsafe {
        let hwnd = GetForegroundWindow();
        if hwnd == 0 {
            return None;
        }

        let length = GetWindowTextLengthW(hwnd);
        if length == 0 {
            return None;
        }

        let mut buffer = vec![0u16; (length + 1) as usize];
        let result = GetWindowTextW(hwnd, buffer.as_mut_ptr(), length + 1);
        
        if result == 0 {
            return None;
        }

        String::from_utf16(&buffer[..length as usize]).ok()
    }
}

#[cfg(not(windows))]
fn get_active_window_title() -> Option<String> {
    // For non-Windows platforms, return None for now
    None
}

// Legacy argument parsing functions removed - now using clap

fn replay_episodes() -> Result<(), Box<dyn std::error::Error>> {
    let filters = ReplayFilters::default();
    replay_episodes_with_filters(&filters)
}

fn replay_episodes_with_filters(filters: &ReplayFilters) -> Result<(), Box<dyn std::error::Error>> {
    // Display header
    print!("🔁 Episode timeline");
    if filters.sentiment.is_some() || filters.episode_type.is_some() || filters.days_back.is_some() {
        print!(" [filters applied]");
    }
    println!();
    
    let storage = Storage::new()?;
    let limit = filters.limit.unwrap_or(15);
    let format = filters.format.as_deref().unwrap_or("detailed");
    
    // Get episodes with filters
    let episodes = storage.get_episodes_filtered(
        limit,
        filters.days_back,
        filters.sentiment.as_deref(),
        filters.episode_type.as_deref(),
    )?;
    
    if episodes.is_empty() {
        println!("\n❌ No episodes found");
        if filters.sentiment.is_some() || filters.episode_type.is_some() || filters.days_back.is_some() {
            println!("💡 Tip: Try relaxing the filters or using a wider time range");
        } else {
            println!("💡 Tip: Run the application for a while to generate episodes");
        }
        return Ok(());
    }
    
    // Group episodes by day for better visualization
    let mut episodes_by_day = std::collections::BTreeMap::new();
    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_secs();
    
    for episode in episodes {
        let date = chrono::DateTime::<chrono::Utc>::from(
            std::time::UNIX_EPOCH + std::time::Duration::from_secs(episode.start_time)
        ).format("%Y-%m-%d").to_string();
        
        episodes_by_day.entry(date).or_insert_with(Vec::new).push(episode);
    }
    
    // Calculate statistics if requested
    let mut total_episodes = 0;
    let mut sentiment_counts = std::collections::HashMap::new();
    let mut type_counts = std::collections::HashMap::new();
    let mut total_duration = 0u64;
    
    // Display episodes grouped by day
    println!();
    for (date, day_episodes) in episodes_by_day.iter().rev() {
        println!("📅 {}", date);
        
        for (index, episode) in day_episodes.iter().enumerate() {
            total_episodes += 1;
            *sentiment_counts.entry(episode.sentiment.clone()).or_insert(0) += 1;
            
            let episode_type = if episode.purpose.starts_with("Working on:") { "window" } else { "analysis" };
            *type_counts.entry(episode_type).or_insert(0) += 1;
            
            // Calculate duration
            let duration = if episode.end_time > episode.start_time {
                episode.end_time - episode.start_time
            } else {
                0
            };
            total_duration += duration;
            
            // Format time
            let time = chrono::DateTime::<chrono::Utc>::from(
                std::time::UNIX_EPOCH + std::time::Duration::from_secs(episode.start_time)
            ).format("%H:%M").to_string();
            
            // Calculate relative time
            let time_diff = now - episode.start_time;
            let relative_time = if time_diff < 3600 {
                format!("{} min ago", time_diff / 60)
            } else if time_diff < 86400 {
                format!("{} hours ago", time_diff / 3600)
            } else {
                format!("{} days ago", time_diff / 86400)
            };
            
            // Get sentiment emoji
            let sentiment_emoji = match episode.sentiment.as_str() {
                "focused" => "🎯",
                "collaborative" => "🤝", 
                "frustrated" => "😤",
                "curious" => "🤔",
                "productive" => "⚡",
                "creative" => "🎨",
                _ => "📝",
            };
            
            // Get type emoji
            let type_emoji = if episode.purpose.starts_with("Working on:") { "🪟" } else { "📸" };
            
            // Display episode based on format
            if format == "compact" {
                println!("   {}:{} {} {} - {} ({})", 
                    time, 
                    format!("{:>3}m", duration / 60),
                    sentiment_emoji, 
                    type_emoji,
                    episode.purpose.chars().take(50).collect::<String>(),
                    relative_time
                );
            } else {
                println!("   {}. {} {} [{}]", index + 1, sentiment_emoji, type_emoji, time);
                println!("      📌 {}", episode.purpose);
                if !episode.summary.is_empty() && episode.summary != episode.purpose {
                    println!("      📝 {}", episode.summary);
                }
                
                let duration_text = if duration > 0 {
                    if duration < 60 {
                        format!("{}s", duration)
                    } else if duration < 3600 {
                        format!("{}m", duration / 60)
                    } else {
                        format!("{}h{}m", duration / 3600, (duration % 3600) / 60)
                    }
                } else {
                    "ongoing".to_string()
                };
                
                println!("      ⏱️ {} • {}", duration_text, relative_time);
                
                // Add spacing between episodes in detailed mode
                if index < day_episodes.len() - 1 {
                    println!();
                }
            }
        }
        
        // Add spacing between days
        println!();
    }
    
    // Show statistics if requested
    if filters.stats {
        println!("📊 Statistics:");
        println!("   • Total episodes: {}", total_episodes);
        
        if total_duration > 0 {
            let avg_duration = total_duration / total_episodes as u64;
            println!("   • Total duration: {}h{}m", total_duration / 3600, (total_duration % 3600) / 60);
            println!("   • Average duration: {}m", avg_duration / 60);
        }
        
        if !sentiment_counts.is_empty() {
            println!("   • By sentiment:");
            for (sentiment, count) in sentiment_counts {
                let emoji = match sentiment.as_str() {
                    "focused" => "🎯",
                    "collaborative" => "🤝",
                    "frustrated" => "😤",
                    "curious" => "🤔",
                    "productive" => "⚡",
                    "creative" => "🎨",
                    _ => "📝",
                };
                println!("     {} {} ({})", emoji, sentiment, count);
            }
        }
        
        if !type_counts.is_empty() {
            println!("   • By type:");
            for (episode_type, count) in type_counts {
                let emoji = if episode_type == "window" { "🪟" } else { "📸" };
                println!("     {} {} ({})", emoji, episode_type, count);
            }
        }
        
        println!();
    }
    
    // Show applied filters info
    if filters.sentiment.is_some() || filters.episode_type.is_some() || filters.days_back.is_some() {
        println!("📋 Filtros aplicados:");
        if let Some(sentiment) = &filters.sentiment {
            println!("   • Sentimiento: {}", sentiment);
        }
        if let Some(episode_type) = &filters.episode_type {
            let type_name = if episode_type == "window" { "episodios de ventana" } else { "episodios de análisis" };
            println!("   • Tipo: {}", type_name);
        }
        if let Some(days) = filters.days_back {
            println!("   • Últimos {} días", days);
        }
        println!();
    }
    
    // Show tips
    println!("💡 Tips:");
    println!("   • Usa --format=compact para vista resumida");
    println!("   • Usa --stats para ver estadísticas detalladas");
    println!("   • Filtros: --sentiment=focused --type=window --days=7 --limit=20");
    
    Ok(())
}

fn summary_episodes(filters: &SummaryFilters) -> Result<(), Box<dyn std::error::Error>> {
    let format = filters.format.as_deref().unwrap_or("daily");
    let days_back = filters.days_back.unwrap_or(1);
    
    // Display header based on format
    let header = match format {
        "standup" => "📋 Standup Summary",
        "weekly" => "📅 Weekly Summary",
        "daily" => "📆 Daily Summary",
        "brief" => "⚡ Quick Summary",
        _ => "📊 Summary",
    };
    
    let time_range = if days_back == 1 {
        "today".to_string()
    } else if days_back == 7 {
        "this week".to_string()
    } else {
        format!("last {} days", days_back)
    };
    
    println!("{} - {}\n", header, time_range);
    
    // Initialize components
    let storage = Storage::new()?;
    
    // Get episodes with filters
    let episodes = storage.get_episodes_filtered(
        100, // High limit to get all episodes in range
        Some(days_back),
        filters.sentiment_filter.as_deref(),
        None,
    )?;
    
    if episodes.is_empty() {
        println!("❌ No episodes for the selected period");
        return Ok(());
    }
    
    // Analyze episodes for summary
    let total_episodes = episodes.len();
    let mut sentiment_counts = std::collections::HashMap::new();
    let mut activity_types = std::collections::HashMap::new();
    let mut top_activities = std::collections::HashMap::new();
    let mut total_duration = 0u64;
    
    // Group by day for better organization
    let mut episodes_by_day = std::collections::BTreeMap::new();
    
    for episode in &episodes {
        // Count sentiments
        *sentiment_counts.entry(episode.sentiment.clone()).or_insert(0) += 1;
        
        // Determine activity type
        let activity_type = if episode.purpose.starts_with("Working on:") {
            "window_focus"
        } else {
            "deep_analysis"
        };
        *activity_types.entry(activity_type).or_insert(0) += 1;
        
        // Extract main activity (for top activities)
        let main_activity = if episode.purpose.starts_with("Working on:") {
            // Extract app/context from "Working on: AppName - Details"
            let parts: Vec<&str> = episode.purpose.split(" - ").collect();
            if parts.len() > 1 {
                parts[0].replace("Working on: ", "")
            } else {
                episode.purpose.replace("Working on: ", "")
            }
        } else {
            episode.purpose.clone()
        };
        
        *top_activities.entry(main_activity).or_insert(0) += 1;
        
        // Calculate duration
        let duration = if episode.end_time > episode.start_time {
            episode.end_time - episode.start_time
        } else {
            0
        };
        total_duration += duration;
        
        // Group by day
        let date = chrono::DateTime::<chrono::Utc>::from(
            std::time::UNIX_EPOCH + std::time::Duration::from_secs(episode.start_time)
        ).format("%Y-%m-%d").to_string();
        
        episodes_by_day.entry(date).or_insert_with(Vec::new).push(episode.clone());
    }
    
    // Display summary based on format
    match format {
        "standup" => {
            println!("🎯 **What I did {}:**", time_range);
            
            // Top 5 activities
            let mut top_vec: Vec<_> = top_activities.into_iter().collect();
            top_vec.sort_by(|a, b| b.1.cmp(&a.1));
            
            for (i, (activity, count)) in top_vec.iter().take(5).enumerate() {
                println!("   {}. {} ({} sessions)", i + 1, activity, count);
            }
            
            println!("\n📊 **Overall status:**");
            
            // Main sentiment
            let main_sentiment = sentiment_counts.iter()
                .max_by_key(|&(_, count)| count)
                .map(|(sentiment, _)| sentiment.clone())
                .unwrap_or("neutral".to_string());
                
            let sentiment_emoji = match main_sentiment.as_str() {
                "focused" => "🎯 Focused",
                "collaborative" => "🤝 Collaborative",
                "frustrated" => "😤 Challenged",
                "curious" => "🤔 Exploring",
                "productive" => "⚡ Productive",
                "creative" => "🎨 Creative",
                _ => "📝 Normal",
            };
            
            println!("   • Main mode: {}", sentiment_emoji);
            println!("   • Total episodes: {}", total_episodes);
            
            if total_duration > 0 {
                let avg_duration = total_duration / total_episodes as u64;
                println!("   • Average time per task: {}m", avg_duration / 60);
            }
        }
        
        "weekly" => {
            println!("📈 **Weekly productivity:**");
            println!("   • {} total episodes", total_episodes);
            
            if total_duration > 0 {
                let total_hours = total_duration / 3600;
                println!("   • ~{} hours of recorded work", total_hours);
            }
            
            println!("\n📊 **Distribution by day:**");
            for (date, day_episodes) in episodes_by_day.iter().rev() {
                let day_name = chrono::DateTime::parse_from_str(&format!("{}T00:00:00+00:00", date), "%Y-%m-%dT%H:%M:%S%z")
                    .map(|dt| dt.format("%A").to_string())
                    .unwrap_or("".to_string());
                
                println!("   📅 {} ({}): {} episodes", date, day_name, day_episodes.len());
            }
            
            println!("\n🎯 **Top activities:**");
            let mut top_vec: Vec<_> = top_activities.into_iter().collect();
            top_vec.sort_by(|a, b| b.1.cmp(&a.1));
            
            for (activity, count) in top_vec.iter().take(8) {
                let percentage = (count * 100) / total_episodes;
                println!("   • {} - {} times ({}%)", activity, count, percentage);
            }
        }
        
        "brief" => {
            println!("⚡ **Quick summary ({}):**", time_range);
            
            let main_sentiment = sentiment_counts.iter()
                .max_by_key(|&(_, count)| count)
                .map(|(sentiment, _)| sentiment.clone())
                .unwrap_or("neutral".to_string());
                
            let sentiment_emoji = match main_sentiment.as_str() {
                "focused" => "🎯",
                "collaborative" => "🤝",
                "frustrated" => "😤",
                "curious" => "🤔",
                "productive" => "⚡",
                "creative" => "🎨",
                _ => "📝",
            };
            
            println!("   {} {} episodes, status: {}", sentiment_emoji, total_episodes, main_sentiment);
            
            // Top 3 activities only
            let mut top_vec: Vec<_> = top_activities.into_iter().collect();
            top_vec.sort_by(|a, b| b.1.cmp(&a.1));
            
            println!("   🔝 Principales: {}", 
                top_vec.iter().take(3)
                    .map(|(activity, count)| format!("{} ({})", activity, count))
                    .collect::<Vec<_>>()
                    .join(", ")
            );
        }
        
        _ => { // "daily" or default
            println!("📆 **Activity from {}:**", time_range);
            
            for (date, day_episodes) in episodes_by_day.iter().rev() {
                println!("\n📅 {}:", date);
                
                // Group episodes by hour for daily view
                let mut episodes_by_hour = std::collections::BTreeMap::new();
                
                for episode in day_episodes {
                    let hour = chrono::DateTime::<chrono::Utc>::from(
                        std::time::UNIX_EPOCH + std::time::Duration::from_secs(episode.start_time)
                    ).format("%H").to_string();
                    
                    episodes_by_hour.entry(hour).or_insert_with(Vec::new).push(episode);
                }
                
                for (hour, hour_episodes) in episodes_by_hour {
                    println!("   {}:00 - {} episodes", hour, hour_episodes.len());
                    
                    // Show top activities for that hour
                    for episode in hour_episodes.iter().take(3) {
                        let sentiment_emoji = match episode.sentiment.as_str() {
                            "focused" => "🎯",
                            "collaborative" => "🤝",
                            "frustrated" => "😤",
                            "curious" => "🤔",
                            "productive" => "⚡",
                            "creative" => "🎨",
                            _ => "📝",
                        };
                        
                        let short_purpose = episode.purpose.chars().take(45).collect::<String>();
                        println!("      {} {}", sentiment_emoji, short_purpose);
                    }
                }
            }
        }
    }
    
    // Show stats if requested
    if filters.include_stats {
        println!("\n📊 **Detailed statistics:**");
        println!("   • Total episodes: {}", total_episodes);
        
        if total_duration > 0 {
            println!("   • Total time: {}h {}m", total_duration / 3600, (total_duration % 3600) / 60);
            println!("   • Average per episode: {}m", (total_duration / total_episodes as u64) / 60);
        }
        
        println!("   • Por sentimiento:");
        for (sentiment, count) in sentiment_counts {
            let percentage = (count * 100) / total_episodes;
            let emoji = match sentiment.as_str() {
                "focused" => "🎯",
                "collaborative" => "🤝",
                "frustrated" => "😤",
                "curious" => "🤔",
                "productive" => "⚡",
                "creative" => "🎨",
                _ => "📝",
            };
            println!("     {} {}: {} ({}%)", emoji, sentiment, count, percentage);
        }
        
        let window_count = *activity_types.get("window_focus").unwrap_or(&0);
        let analysis_count = *activity_types.get("deep_analysis").unwrap_or(&0);
        
        println!("   • Por tipo:");
        println!("     🪟 Cambios de ventana: {} ({}%)", window_count, (window_count * 100) / total_episodes);
        println!("     📸 Análisis profundo: {} ({}%)", analysis_count, (analysis_count * 100) / total_episodes);
    }
    
    println!("\n💡 **Related commands:**");
    println!("   • `ctrlz replay --days={}` - View detailed timeline", days_back);
    println!("   • `ctrlz search \"topic\"` - Search specific episodes");
    if !matches!(format, "brief") {
        println!("   • `ctrlz summary --format=brief` - Quick summary");
    }
    
    Ok(())
}

fn show_status() -> Result<(), Box<dyn std::error::Error>> {
    println!("📊 System Status\n");
    
    // Initialize components
    let rt = tokio::runtime::Runtime::new()?;
    let storage = Storage::new()?;
    let restoration_system = RestorationSystem::new()?;
    
    // Show recent activity
    let recent_episodes = storage.get_recent_episodes_full(5)?;
    if !recent_episodes.is_empty() {
        println!("📅 Recent Activity:");
        for (i, episode) in recent_episodes.iter().enumerate() {
            let time_ago = {
                let now = std::time::SystemTime::now()
                    .duration_since(std::time::UNIX_EPOCH)
                    .unwrap()
                    .as_secs();
                let diff = (now - episode.start_time) / 60;
                if diff < 60 {
                    format!("{}m", diff)
                } else if diff < 1440 {
                    format!("{}h{}m", diff / 60, diff % 60)
                } else {
                    format!("{}d", diff / 1440)
                }
            };
            
            let sentiment_emoji = match episode.sentiment.as_str() {
                "focused" => "🎯",
                "collaborative" => "🤝",
                "frustrated" => "😤",
                "curious" => "🤔",
                "productive" => "⚡",
                "creative" => "🎨",
                _ => "📝",
            };
            
            println!("   {}. {} {} - {} ago", 
                i + 1, 
                sentiment_emoji,
                episode.purpose.chars().take(60).collect::<String>(),
                time_ago
            );
        }
        println!();
    } else {
        println!("📅 No recent activity recorded\n");
    }
    
    // Show quick summary
    match rt.block_on(restoration_system.get_quick_summary()) {
        Ok(summary) => {
            println!("🔍 {}", summary);
        }
        Err(e) => {
            println!("⚠ Error getting summary: {}", e);
        }
    }
    
    println!("\n💡 Available commands:");
    println!("   • `ctrlz replay` - View complete timeline");
    println!("   • `ctrlz search \"topic\"` - Search related episodes");
    println!("   • `ctrlz restore` - Activate manual restoration help");
    
    Ok(())
}

fn trigger_restoration() -> Result<(), Box<dyn std::error::Error>> {
    println!("🔄 Activating Manual Restoration\n");
    
    let rt = tokio::runtime::Runtime::new()?;
    let restoration_system = RestorationSystem::new()?;
    
    // Simulate restoration with current context (assuming 0 minutes inactivity for manual trigger)
    match rt.block_on(restoration_system.generate_restoration_context(0)) {
        Ok(context) => {
            // Display modified restoration message for manual trigger
            println!("📝 Current Context:");
            if !context.contextual_summary.is_empty() {
                println!("   {}", context.contextual_summary);
            } else {
                println!("   No previous context available");
            }
            
            println!("\n💡 Suggested actions to regain focus:");
            for action in &context.suggested_actions {
                println!("   • {}", action);
            }
            
            println!("\n🎯 Use these commands to regain focus!");
        }
        Err(e) => {
            eprintln!("Error generating restoration context: {}", e);
            println!("💡 Basic restoration commands:");
            println!("   • `ctrlz replay --days=1` - View today's activity");
            println!("   • `ctrlz status` - View current status");
        }
    }
    
    Ok(())
}

fn search_episodes(query: &str, filters: &SearchFilters) -> Result<(), Box<dyn std::error::Error>> {
    // Display search parameters
    print!("🔍 Searching episodes similar to: \"{}\"", query);
    if filters.sentiment.is_some() || filters.episode_type.is_some() || filters.days_back.is_some() {
        print!(" [filters applied]");
    }
    println!();
    
    // Initialize components
    let rt = tokio::runtime::Runtime::new()?;
    let storage = Storage::new()?;
    let embedding_search = EmbeddingSearch::new()?;
    
    // Determine search limit
    let search_limit = filters.limit.unwrap_or(8);
    
    // Search for similar episodes using our advanced ranking approach
    let similar_results = rt.block_on(embedding_search.search_by_text_advanced(query, search_limit * 2))?; // Get more to filter
    
    if similar_results.is_empty() {
        println!("❌ No similar episodes found.");
        println!("💡 Tip: Try more general terms or different keywords.");
        return Ok(());
    }
    
    // Apply filters
    let mut filtered_results = Vec::new();
    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_secs();
    
    for (episode_id, similarity_score) in similar_results {
        if let Some(episode) = storage.get_episode_by_id(&episode_id)? {
            let mut include = true;
            
            // Apply sentiment filter
            if let Some(ref sentiment_filter) = filters.sentiment {
                if episode.sentiment != *sentiment_filter {
                    include = false;
                }
            }
            
            // Apply episode type filter
            if let Some(ref type_filter) = filters.episode_type {
                let is_window_based = episode.purpose.starts_with("Working on:");
                let matches = match type_filter.as_str() {
                    "window" => is_window_based,
                    "analysis" => !is_window_based,
                    _ => true,
                };
                if !matches {
                    include = false;
                }
            }
            
            // Apply time filter
            if let Some(days_back) = filters.days_back {
                let time_threshold = now - (days_back * 24 * 3600);
                if episode.start_time < time_threshold {
                    include = false;
                }
            }
            
            if include {
                filtered_results.push((episode_id, similarity_score, episode));
            }
            
            // Stop if we have enough results
            if filtered_results.len() >= search_limit {
                break;
            }
        }
    }
    
    if filtered_results.is_empty() {
        println!("❌ No episodes found matching the applied filters.");
        println!("💡 Tip: Try relaxing the filters or using more general terms.");
        return Ok(());
    }
    
    println!("\n✨ Found {} similar episode(s):\n", filtered_results.len());
    
    // Display filtered results
    for (index, (_episode_id, similarity_score, episode)) in filtered_results.iter().enumerate() {
        // Format timestamp with relative time
        let datetime = chrono::DateTime::<chrono::Utc>::from(
            std::time::UNIX_EPOCH + std::time::Duration::from_secs(episode.start_time)
        );
        let formatted_time = datetime.format("%Y-%m-%d %H:%M").to_string();
        
        // Calculate relative time
        let time_diff = now - episode.start_time;
        let relative_time = if time_diff < 3600 {
            format!("hace {} min", time_diff / 60)
        } else if time_diff < 86400 {
            format!("hace {} horas", time_diff / 3600)
        } else {
            format!("hace {} días", time_diff / 86400)
        };
        
        // Determine episode type
        let episode_type = if episode.purpose.starts_with("Working on:") {
            "🪟 ventana"
        } else {
            "📸 análisis"
        };
        
        // Get sentiment emoji
        let sentiment_emoji = match episode.sentiment.as_str() {
            "focused" => "🎯",
            "collaborative" => "🤝", 
            "frustrated" => "😤",
            "curious" => "🤔",
            "productive" => "⚡",
            "creative" => "🎨",
            _ => "📝",
        };
        
        // Format similarity score with color indication
        let similarity_indicator = if *similarity_score > 9.0 {
            "🔥 very relevant"
        } else if *similarity_score > 7.0 {
            "✨ relevant"
        } else {
            "💡 related"
        };
        
        // Print formatted result
        println!("{}. {} [{}]", index + 1, sentiment_emoji, formatted_time);
        println!("   📌 {}", episode.purpose);
        if !episode.summary.is_empty() && episode.summary != episode.purpose {
            println!("   📝 {}", episode.summary);
        }
        println!("   {} • {} • {} ({:.2})", 
            episode_type, relative_time, similarity_indicator, similarity_score);
        
        // Add spacing between results
        if index < filtered_results.len() - 1 {
            println!();
        }
    }
    
    // Show applied filters info
    if filters.sentiment.is_some() || filters.episode_type.is_some() || filters.days_back.is_some() {
        println!("\n📋 Filtros aplicados:");
        if let Some(sentiment) = &filters.sentiment {
            println!("   • Sentimiento: {}", sentiment);
        }
        if let Some(episode_type) = &filters.episode_type {
            let type_name = if episode_type == "window" { "episodios de ventana" } else { "episodios de análisis" };
            println!("   • Tipo: {}", type_name);
        }
        if let Some(days) = filters.days_back {
            println!("   • Últimos {} días", days);
        }
    }
    
    println!("\n💡 Tips:");
    println!("   • Usa términos más específicos para resultados más precisos");
    println!("   • Filtros: --sentiment=focused --type=window --days=7 --limit=5");
    Ok(())
}

fn save_feedback(episode_id: &str, feedback_type: &str, comment: Option<&str>) -> Result<(), Box<dyn std::error::Error>> {
    let storage = Storage::new()?;
    let feedback = memory::storage::Feedback::new(
        episode_id.to_string(),
        feedback_type.to_string(),
        comment.map(|s| s.to_string())
    );
    storage.save_feedback(&feedback)?;
    Ok(())
}

fn show_feedback_stats() -> Result<(), Box<dyn std::error::Error>> {
    let storage = Storage::new()?;
    let (positive, negative, comments) = storage.get_feedback_stats()?;
    let total = positive + negative + comments;
    
    println!("📊 Feedback Statistics");
    println!();
    println!("Total feedback received: {}", total);
    println!("  ✓ Positive feedback: {}", positive);
    println!("  ✗ Negative feedback: {}", negative);
    println!("  💬 Comments: {}", comments);
    
    if total > 0 {
        let positive_percentage = (positive as f64 / total as f64) * 100.0;
        let negative_percentage = (negative as f64 / total as f64) * 100.0;
        let comments_percentage = (comments as f64 / total as f64) * 100.0;
        
        println!();
        println!("Distribution:");
        println!("  ✓ Positive: {:.1}%", positive_percentage);
        println!("  ✗ Negative: {:.1}%", negative_percentage);
        println!("  💬 Comments: {:.1}%", comments_percentage);
        
        // TODO: System refinement information - not yet implemented
        /*
        let embedding_search = EmbeddingSearch::new()?;
        let refinement = embedding_search.analyze_feedback_for_refinement(&storage)?;
        
        println!();
        println!("Ajustes del sistema basados en feedback:");
        println!("  Umbral de similitud: {:.1}", refinement.similarity_threshold);
        if refinement.positive_feedback_ratio > 0.7 {
            println!("  Sistema ajustado para ser más inclusivo");
        } else if refinement.negative_feedback_ratio > 0.5 {
            println!("  Sistema ajustado para ser más selectivo");
        } else {
            println!("  Sistema funcionando con parámetros estándar");
        }
        */
    } else {
        println!();
        println!("💡 No feedback recorded yet.");
        println!("   Use 'ctrlz feedback <id> <type>' to provide feedback.");
    }
    
    Ok(())
}

fn main() {
    // Parse command line arguments using clap
    let cli = Cli::parse();
    
    // Handle CLI commands or default to GUI
    if let Some(command) = cli.command {
        handle_cli_command(command);
        return;
    }
    
    // If no CLI command is provided, run the GUI application
    run_gui_application();
}

fn handle_cli_command(command: Commands) {
    let result = match command {
        Commands::Search { query, filters } => {
            search_episodes(&query, &filters.to_legacy_filters())
        },
        Commands::Replay { filters } => {
            replay_episodes_with_filters(&filters.to_legacy_filters())
        },
        Commands::Summary { filters } => {
            summary_episodes(&filters.to_legacy_filters())
        },
        Commands::Status => show_status(),
        Commands::Restore => trigger_restoration(),
        Commands::Feedback { episode_id, feedback_type, comment } => {
            let feedback_str = feedback_type.to_string();
            match feedback_type {
                FeedbackType::Comment => {
                    if let Some(c) = comment {
                        save_feedback(&episode_id, &feedback_str, Some(&c))
                    } else {
                        eprintln!("Error: A comment is required for type 'comment'");
                        return;
                    }
                },
                _ => save_feedback(&episode_id, &feedback_str, comment.as_ref().map(|s| s.as_str())),
            }
        },
        Commands::FeedbackStats => show_feedback_stats(),
        Commands::Onboard => {
            OnboardingSystem::run_onboarding()
        },
        Commands::Version => {
            OnboardingSystem::show_version();
            Ok(())
        },
    };
    
    if let Err(e) = result {
        eprintln!("Error: {}", e);
        std::process::exit(1);
    }
}

fn run_gui_application() {
    // Original Tauri application logic here
    // This will be called when no CLI arguments are provided
    
    // For now, show help to indicate CLI usage
    println!("🎯 ctrlz - Your mind has a ctrl+z");
    println!();
    println!("To use the command line interface, use:");
    println!("  ctrlz --help");
    println!();
    println!("To generate some episodes, let the application run for a minute...");
    println!("Use Ctrl+C to exit when you want to test CLI commands.");
    
    // Run window tracking for a brief period to generate some episodes
    // This simulates the GUI behavior for testing purposes
    let rt = tokio::runtime::Runtime::new().unwrap();
    rt.block_on(async {
        println!("🔄 Starting activity capture...");
        
        let mut counter = 0;
        loop { // Continuous capture until Ctrl+C
            counter += 1;
            
            if let Some(window_title) = get_active_window_title() {
                if !window_title.is_empty() {
                    if let Err(e) = create_window_episode(&window_title).await {
                        eprintln!("Error creating episode: {}", e);
                    }
                }
            }
            
            // Show progress every 10 seconds
            if counter % 10 == 0 {
                println!("⏱️ {} seconds of capture completed... (Ctrl+C to exit)", counter);
            }
            
            tokio::time::sleep(tokio::time::Duration::from_secs(1)).await;
        }
    });
}

async fn create_window_episode(window_title: &str) -> Result<(), Box<dyn std::error::Error>> {
    use memory::storage::Storage;
    use memory::cognitive::CognitiveEpisode;
    
    let storage = Storage::new()?;
    
    // Create episode using the available API
    let episode = CognitiveEpisode::new(
        format!("Working on: {}", window_title),
        format!("Window-based activity tracking for {}", window_title),
        "focused".to_string(), // Default sentiment
    );
    
    // Save episode using available API
    storage.save_episode(&episode)?;
    
    Ok(())
}

// Legacy main function for original behavior, now removed and replaced
// All the old arg parsing logic has been replaced with clap

// The following is the old main function that handled manual argument parsing:
// We keep some of the original command handlers but now route them through clap

// Legacy functions removed to prevent compilation issues
// All old manual argument parsing has been replaced with clap


