use serde::{Deserialize, Serialize};
use std::time::{SystemTime, UNIX_EPOCH};

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct CognitiveEpisode {
    pub id: String,
    pub start_time: u64,
    pub end_time: u64,
    pub purpose: String,
    pub summary: String,
    pub sentiment: String,
    pub embedding_id: String,
}

impl CognitiveEpisode {
    pub fn new(purpose: String, summary: String, sentiment: String) -> Self {
        let id = uuid::Uuid::new_v4().to_string();
        let start_time = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_secs();
        
        Self {
            id,
            start_time,
            end_time: start_time,
            purpose,
            summary,
            sentiment,
            embedding_id: String::new(),
        }
    }
    
    pub fn finish(&mut self) {
        self.end_time = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_secs();
    }
}

/// Determine if we should start a new episode based on the similarity of embeddings
/// This is a simplified implementation - in a real scenario, you would compare actual embeddings
pub fn should_start_new_episode(last: &CognitiveEpisode, current_purpose: &str) -> bool {
    // In a real implementation, we would:
    // 1. Generate embeddings for both purposes
    // 2. Calculate cosine similarity
    // 3. Return true if similarity is below threshold
    
    // For now, we'll use a simple string comparison as a placeholder
    last.purpose != current_purpose
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_episode_creation() {
        let episode = CognitiveEpisode::new(
            "Programming".to_string(),
            "Working on Rust code".to_string(),
            "focused".to_string(),
        );
        
        assert!(!episode.id.is_empty());
        assert!(episode.start_time > 0);
        assert!(episode.end_time > 0);
    }
}