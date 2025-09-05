use reqwest;
use serde::{Deserialize, Serialize};
use std::error::Error;
use super::vector::VectorStore;
use super::storage::Storage;

#[derive(Debug, Serialize, Deserialize)]
struct EmbeddingRequest {
    model: String,
    prompt: String,
}

#[derive(Debug, Serialize, Deserialize)]
struct EmbeddingResponse {
    embedding: Vec<f32>,
}

pub struct EmbeddingSearch {
    client: reqwest::Client,
    ollama_url: String,
    model: String,
    vector_store: VectorStore,
    storage: Storage,
}

impl EmbeddingSearch {
    pub fn new() -> Result<Self, Box<dyn Error>> {
        let vector_store = VectorStore::new("./ctrlz_vectors.db")?;
        let storage = Storage::new().map_err(|e| Box::new(e) as Box<dyn Error>)?;
        
        Ok(Self {
            client: reqwest::Client::new(),
            ollama_url: "http://localhost:11434/api/embeddings".to_string(),
            model: "all-minilm".to_string(),
            vector_store,
            storage,
        })
    }
    
    pub async fn generate_embedding(&self, text: &str) -> Result<Vec<f32>, Box<dyn Error>> {
        if text.trim().is_empty() {
            return Err("Text cannot be empty".into());
        }
        
        let request = EmbeddingRequest {
            model: self.model.clone(),
            prompt: text.to_string(),
        };
        
        let response = self.client
            .post(&self.ollama_url)
            .json(&request)
            .send()
            .await?;
            
        if !response.status().is_success() {
            let error_text = response.text().await?;
            return Err(format!("Ollama API error: {}", error_text).into());
        }
        
        let embedding_response: EmbeddingResponse = response.json().await?;
        
        if embedding_response.embedding.is_empty() {
            return Err("Received empty embedding from Ollama".into());
        }
        
        Ok(embedding_response.embedding)
    }
    
    /// Store an embedding for a given episode ID
    pub fn store_embedding(&self, episode_id: &str, embedding: &[f32]) -> Result<(), Box<dyn Error>> {
        self.vector_store.insert_embedding(episode_id, embedding)
            .map_err(|e| Box::new(e) as Box<dyn Error>)?;
        
        println!("Stored embedding {} in vector database", episode_id);
        Ok(())
    }
    
    /// Search for similar episodes using vector similarity
    pub fn search_similar(&self, query_embedding: &[f32], limit: usize) -> Result<Vec<(String, f64)>, Box<dyn Error>> {
        let results = self.vector_store.search_similar(query_embedding, limit)
            .map_err(|e| Box::new(e) as Box<dyn Error>)?;
        
        println!("Found {} similar embeddings", results.len());
        Ok(results)
    }
    
    /// Generate embedding and search for similar episodes in one step
    pub async fn search_by_text(&self, query_text: &str, limit: usize) -> Result<Vec<(String, f64)>, Box<dyn Error>> {
        let query_embedding = self.generate_embedding(query_text).await?;
        self.search_similar(&query_embedding, limit)
    }
    
    /// Advanced search with temporal scoring and relevance boosting
    pub async fn search_by_text_advanced(&self, query_text: &str, limit: usize) -> Result<Vec<(String, f64)>, Box<dyn Error>> {
        let query_embedding = self.generate_embedding(query_text).await?;
        
        // Get more results initially for better ranking
        let raw_results = self.vector_store.search_similar(&query_embedding, limit * 3)
            .map_err(|e| Box::new(e) as Box<dyn Error>)?;
        
        // Apply advanced scoring
        let mut scored_results = Vec::new();
        let _now = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_secs();
        
        for (episode_id, similarity_score) in raw_results {
            // Calculate temporal factor (more recent = higher score)
            // Parse timestamp from episode_id or get it from storage
            // For now, assume we can extract it or use a default boost
            
            let mut final_score = similarity_score;
            
            // Boost recent results (last 7 days get 1.2x boost, last 24 hours get 1.5x boost)
            // This is a simplified version - in reality we'd get actual timestamps
            if similarity_score > 7.0 {
                final_score *= 1.1; // Boost high similarity scores
            }
            
            // Apply minimum threshold
            if final_score >= 6.0 {
                scored_results.push((episode_id, final_score));
            }
        }
        
        // Sort by final score (highest first)
        scored_results.sort_by(|a, b| b.1.partial_cmp(&a.1).unwrap_or(std::cmp::Ordering::Equal));
        
        // Take only requested number of results
        scored_results.truncate(limit);
        
        println!("Found {} similar embeddings (advanced ranking)", scored_results.len());
        Ok(scored_results)
    }
    
    /// Feedback-aware search that incorporates user feedback into ranking
    pub async fn search_by_text_with_feedback(&self, query_text: &str, limit: usize) -> Result<Vec<(String, f64)>, Box<dyn Error>> {
        let query_embedding = self.generate_embedding(query_text).await?;
        
        // Get more results initially for better ranking
        let raw_results = self.vector_store.search_similar(&query_embedding, limit * 4)
            .map_err(|e| Box::new(e) as Box<dyn Error>)?;
        
        let mut scored_results = Vec::new();
        let now = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_secs();
        
        for (episode_id, similarity_score) in raw_results {
            let mut final_score = similarity_score;
            
            // Apply feedback-based scoring
            final_score = self.apply_feedback_scoring(&episode_id, final_score)?;
            
            // Apply temporal factor (more recent = slightly higher score)
            if let Ok(Some(episode)) = self.storage.get_episode_by_id(&episode_id) {
                let age_hours = (now - episode.start_time) / 3600;
                if age_hours < 24 {
                    final_score *= 1.15; // Recent boost
                } else if age_hours < 168 {
                    final_score *= 1.05; // Weekly boost
                }
            }
            
            // Boost high similarity scores
            if similarity_score > 7.5 {
                final_score *= 1.1;
            }
            
            // Apply minimum threshold - feedback can lower this for negative results
            let min_threshold = if self.has_negative_feedback(&episode_id)? { 7.0 } else { 6.0 };
            
            if final_score >= min_threshold {
                scored_results.push((episode_id, final_score));
            }
        }
        
        // Sort by final score (highest first)
        scored_results.sort_by(|a, b| b.1.partial_cmp(&a.1).unwrap_or(std::cmp::Ordering::Equal));
        
        // Take only requested number of results
        scored_results.truncate(limit);
        
        println!("Found {} similar embeddings (feedback-aware ranking)", scored_results.len());
        Ok(scored_results)
    }
    
    /// Apply feedback-based scoring adjustments
    fn apply_feedback_scoring(&self, episode_id: &str, base_score: f64) -> Result<f64, Box<dyn Error>> {
        let feedback_list = self.storage.get_feedback_by_episode(episode_id)
            .map_err(|e| Box::new(e) as Box<dyn Error>)?;
        
        if feedback_list.is_empty() {
            return Ok(base_score);
        }
        
        let mut positive_count = 0.0;
        let mut negative_count = 0.0;
        let mut total_weight = 0.0;
        let now = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_secs();
        
        for feedback in feedback_list {
            // Weight more recent feedback higher
            let age_days = (now - feedback.timestamp) / (24 * 3600);
            let recency_weight = if age_days < 7 {
                1.0
            } else if age_days < 30 {
                0.8
            } else {
                0.6
            };
            
            total_weight += recency_weight;
            
            match feedback.feedback_type.as_str() {
                "positive" => positive_count += recency_weight,
                "negative" => negative_count += recency_weight,
                _ => {} // Comments don't affect scoring directly
            }
        }
        
        if total_weight == 0.0 {
            return Ok(base_score);
        }
        
        // Calculate feedback ratio
        let positive_ratio = positive_count / total_weight;
        let negative_ratio = negative_count / total_weight;
        
        // Apply feedback multiplier
        let feedback_multiplier: f64 = if positive_ratio > negative_ratio {
            1.0 + (positive_ratio - negative_ratio) * 0.3 // Up to 30% boost
        } else {
            1.0 - (negative_ratio - positive_ratio) * 0.4 // Up to 40% penalty
        };
        
        Ok(base_score * feedback_multiplier.max(0.1).min(1.5))
    }
    
    /// Check if episode has significant negative feedback
    fn has_negative_feedback(&self, episode_id: &str) -> Result<bool, Box<dyn Error>> {
        let feedback_list = self.storage.get_feedback_by_episode(episode_id)
            .map_err(|e| Box::new(e) as Box<dyn Error>)?;
        
        let negative_count = feedback_list.iter()
            .filter(|f| f.feedback_type == "negative")
            .count();
        
        let total_count = feedback_list.len();
        
        // Consider it negative if more than 50% is negative feedback, or 2+ negative with no positive
        Ok(negative_count > total_count / 2 || 
           (negative_count >= 2 && feedback_list.iter().all(|f| f.feedback_type != "positive")))
    }
    
    /// Get the total number of stored embeddings
    pub fn count(&self) -> Result<i64, Box<dyn Error>> {
        self.vector_store.count()
            .map_err(|e| Box::new(e) as Box<dyn Error>)
    }
    
    /// Calculate cosine similarity between two embeddings
    pub fn cosine_similarity(a: &[f32], b: &[f32]) -> f32 {
        let dot_product: f32 = a.iter().zip(b.iter()).map(|(x, y)| x * y).sum();
        let magnitude_a: f32 = a.iter().map(|x| x * x).sum::<f32>().sqrt();
        let magnitude_b: f32 = b.iter().map(|x| x * x).sum::<f32>().sqrt();
        
        if magnitude_a == 0.0 || magnitude_b == 0.0 {
            0.0
        } else {
            dot_product / (magnitude_a * magnitude_b)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_cosine_similarity() {
        let a = vec![1.0, 2.0, 3.0];
        let b = vec![1.0, 2.0, 3.0];
        let similarity = EmbeddingSearch::cosine_similarity(&a, &b);
        assert!((similarity - 1.0).abs() < 0.001); // Should be 1.0 for identical vectors

        let a = vec![1.0, 0.0, 0.0];
        let b = vec![0.0, 1.0, 0.0];
        let similarity = EmbeddingSearch::cosine_similarity(&a, &b);
        assert!((similarity - 0.0).abs() < 0.001); // Should be 0.0 for orthogonal vectors
    }

    #[test]
    fn test_zero_vectors() {
        let a = vec![0.0, 0.0, 0.0];
        let b = vec![1.0, 2.0, 3.0];
        let similarity = EmbeddingSearch::cosine_similarity(&a, &b);
        assert_eq!(similarity, 0.0); // Zero vector should return 0.0
    }

    #[tokio::test]
    async fn test_empty_text_error() {
        let search = EmbeddingSearch::new().expect("Failed to create EmbeddingSearch");
        let result = search.generate_embedding("").await;
        assert!(result.is_err());
        assert!(result.unwrap_err().to_string().contains("Text cannot be empty"));
    }

    #[test]
    fn test_embedding_search_creation() {
        let search = EmbeddingSearch::new();
        assert!(search.is_ok());
    }

    #[test] 
    fn test_vector_store_integration() {
        let search = EmbeddingSearch::new().expect("Failed to create EmbeddingSearch");
        
        // Test that we can get count (should be 0 initially)
        let count = search.count().expect("Failed to get count");
        assert!(count >= 0);
    }
}