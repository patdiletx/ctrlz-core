use std::error::Error;
use crate::memory::storage::Storage;
use crate::memory::search::EmbeddingSearch;
use crate::memory::cognitive::CognitiveEpisode;

pub struct RestorationSystem {
    storage: Storage,
    embedding_search: EmbeddingSearch,
}

#[derive(Debug)]
pub struct RestorationContext {
    pub last_active_episode: Option<CognitiveEpisode>,
    pub inactivity_duration_minutes: u64,
    pub suggested_actions: Vec<String>,
    pub contextual_summary: String,
}

impl RestorationSystem {
    pub fn new() -> Result<Self, Box<dyn Error>> {
        let storage = Storage::new()?;
        let embedding_search = EmbeddingSearch::new()?;
        
        Ok(Self {
            storage,
            embedding_search,
        })
    }
    
    /// Generate restoration context when user returns from inactivity
    pub async fn generate_restoration_context(&self, inactivity_duration: u64) -> Result<RestorationContext, Box<dyn Error>> {
        // Get the last active episode
        let last_episode = self.storage.get_last_episode()?;
        
        let mut suggested_actions = Vec::new();
        let contextual_summary;
        
        if let Some(ref episode) = last_episode {
            // Create contextual summary based on last episode
            contextual_summary = format!(
                "Antes de la inactividad estabas trabajando en: {}. {}",
                episode.purpose,
                if !episode.summary.is_empty() && episode.summary != episode.purpose {
                    format!("Resumen: {}", episode.summary)
                } else {
                    "".to_string()
                }
            );
            
            // Generate suggested actions based on context
            suggested_actions.push("🔁 Ver línea de tiempo: `ctrlz replay --days=1`".to_string());
            
            // Try to find related episodes
            match self.embedding_search.search_by_text_advanced(&episode.purpose, 3).await {
                Ok(similar_episodes) if !similar_episodes.is_empty() => {
                    suggested_actions.push("🔍 Buscar episodios relacionados disponible".to_string());
                }
                _ => {}
            }
            
            // Determine episode type for specific suggestions
            if episode.purpose.starts_with("Working on:") {
                suggested_actions.push("🪟 Retomar trabajo en la misma aplicación".to_string());
            } else {
                suggested_actions.push("📸 Revisar análisis visual del contexto".to_string());
            }
        } else {
            contextual_summary = "No hay episodios previos registrados.".to_string();
            suggested_actions.push("🚀 Comenzar nueva sesión de trabajo".to_string());
        }
        
        // Add general suggestions based on inactivity duration
        if inactivity_duration > 60 {
            suggested_actions.push("☕ Considera hacer un break si has estado trabajando mucho".to_string());
        }
        
        if inactivity_duration > 240 { // 4+ hours
            suggested_actions.push("📊 Ver estadísticas del día: `ctrlz replay --stats --days=1`".to_string());
        }
        
        suggested_actions.push("💡 Usa `ctrlz search \"tema\"` para encontrar trabajo relacionado".to_string());
        
        Ok(RestorationContext {
            last_active_episode: last_episode,
            inactivity_duration_minutes: inactivity_duration,
            suggested_actions,
            contextual_summary,
        })
    }
    
    /// Display restoration message to user
    pub fn display_restoration_message(&self, context: &RestorationContext) {
        let duration_text = if context.inactivity_duration_minutes < 60 {
            format!("{} minutos", context.inactivity_duration_minutes)
        } else {
            let hours = context.inactivity_duration_minutes / 60;
            let minutes = context.inactivity_duration_minutes % 60;
            if minutes == 0 {
                format!("{} hora(s)", hours)
            } else {
                format!("{}h {}m", hours, minutes)
            }
        };
        
        println!("\n🔄 ¡Bienvenido de vuelta!");
        println!("⏰ Has estado inactivo por {}", duration_text);
        
        if !context.contextual_summary.is_empty() {
            println!("\n📝 Contexto:");
            println!("   {}", context.contextual_summary);
        }
        
        if !context.suggested_actions.is_empty() {
            println!("\n💡 Acciones sugeridas:");
            for action in &context.suggested_actions {
                println!("   • {}", action);
            }
        }
        
        println!("\n🎯 ¡Hora de retomar el enfoque!");
        println!();
    }
    
    /// Check if restoration should be triggered based on episode timing
    pub fn should_trigger_restoration(last_episode: Option<&CognitiveEpisode>, inactivity_minutes: u64) -> bool {
        // Only trigger if user has been inactive for more than 15 minutes
        if inactivity_minutes < 15 {
            return false;
        }
        
        // If there's a last episode and it's been more than the inactivity period since it ended
        if let Some(episode) = last_episode {
            let now = std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_secs();
            
            let time_since_episode = now - episode.end_time;
            
            // Trigger restoration if the episode ended around the time inactivity started
            time_since_episode >= (inactivity_minutes * 60) - 300 // 5 minutes tolerance
        } else {
            // No previous episodes, trigger restoration for long inactivity
            inactivity_minutes > 30
        }
    }
    
    /// Get quick restoration summary for minimal interruption
    pub async fn get_quick_summary(&self) -> Result<String, Box<dyn Error>> {
        if let Some(last_episode) = self.storage.get_last_episode()? {
            let time_ago = {
                let now = std::time::SystemTime::now()
                    .duration_since(std::time::UNIX_EPOCH)
                    .unwrap()
                    .as_secs();
                let diff = (now - last_episode.start_time) / 60;
                if diff < 60 {
                    format!("{}m", diff)
                } else {
                    format!("{}h{}m", diff / 60, diff % 60)
                }
            };
            
            Ok(format!("Último: {} (hace {})", 
                last_episode.purpose.chars().take(50).collect::<String>(),
                time_ago
            ))
        } else {
            Ok("Sin actividad previa registrada".to_string())
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    
    #[test]
    fn test_should_trigger_restoration() {
        // Should not trigger for short inactivity
        assert!(!RestorationSystem::should_trigger_restoration(None, 10));
        
        // Should trigger for long inactivity without episodes
        assert!(RestorationSystem::should_trigger_restoration(None, 35));
        
        // Should trigger for moderate inactivity with episodes
        assert!(RestorationSystem::should_trigger_restoration(None, 20));
    }
}