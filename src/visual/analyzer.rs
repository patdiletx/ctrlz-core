use base64::{engine::general_purpose, Engine as _};
use reqwest;
use serde_json::Value;
use std::fs;

#[derive(Debug, Clone)]
pub struct VisualAnalysis {
    pub app: String,
    pub purpose: String,
    pub key_elements: Vec<String>,
    pub sentiment: String,
    pub summary: String,
}

pub async fn analyze_screenshot(file_path: &str) -> Result<VisualAnalysis, Box<dyn std::error::Error>> {
    // Read the WebP file
    let image_data = fs::read(file_path)?;
    
    // Encode to base64
    let base64_image = general_purpose::STANDARD.encode(image_data);
    
    // Read the prompt
    let prompt = fs::read_to_string("prompts/vision.txt")?;
    
    // Create the payload
    let payload = serde_json::json!({
        "model": "llava:7b",
        "prompt": prompt,
        "images": [base64_image],
        "format": "json",
        "stream": false
    });
    
    // Send POST request to Ollama
    let client = reqwest::Client::new();
    let response = client
        .post("http://localhost:11434/api/generate")
        .json(&payload)
        .send()
        .await?;
    
    let response_text = response.text().await?;
    let response_json: Value = serde_json::from_str(&response_text)?;
    
    // Parse the response
    if let Some(response_data) = response_json["response"].as_str() {
        let analysis_result: Value = serde_json::from_str(response_data)?;
        
        let visual_analysis = VisualAnalysis {
            app: analysis_result["app"].as_str().unwrap_or("").to_string(),
            purpose: analysis_result["purpose"].as_str().unwrap_or("").to_string(),
            key_elements: analysis_result["key_elements"]
                .as_array()
                .unwrap_or(&vec![])
                .iter()
                .map(|v| v.as_str().unwrap_or("").to_string())
                .collect(),
            sentiment: analysis_result["sentiment"].as_str().unwrap_or("").to_string(),
            summary: analysis_result["summary"].as_str().unwrap_or("").to_string(),
        };
        
        Ok(visual_analysis)
    } else {
        Err("Failed to parse response from Ollama".into())
    }
}