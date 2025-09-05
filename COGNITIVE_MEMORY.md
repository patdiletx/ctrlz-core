# Cognitive Memory Module Implementation

## Overview

This document describes the implementation of the cognitive memory module for the ctrlz application. The module is designed to segment user activities into "episodes" based on purpose similarity, using embedding-based comparison.

## Components

### 1. Cognitive Episode Structure

The [CognitiveEpisode](file:///c:/Repos/ctrlz/src/memory/cognitive.rs#L4-L12) struct represents a time-bounded segment of user activity with a specific purpose:

```rust
pub struct CognitiveEpisode {
    pub id: String,              // UUID identifier
    pub start_time: u64,         // Unix timestamp
    pub end_time: u64,           // Unix timestamp
    pub purpose: String,         // Described purpose of the episode
    pub summary: String,         // Summary of activities
    pub sentiment: String,       // Emotional state
    pub embedding_id: String,    // Reference to embedding in LanceDB
}
```

### 2. Episode Segmentation Logic

The [should_start_new_episode](file:///c:/Repos/ctrlz/src/memory/cognitive.rs#L27-L38) function determines when to start a new episode based on the similarity of purposes:

```rust
pub fn should_start_new_episode(last: &CognitiveEpisode, current_purpose: &str) -> bool
```

In the current implementation, this uses a simple string comparison. In a production environment, this would compare embeddings using cosine similarity.

### 3. Storage Systems

#### SQLite Storage
- Stores episode metadata in a local SQLite database
- Table schema defined in [storage.rs](file:///c:/Repos/ctrlz/src/memory/storage.rs)
- Methods for saving and retrieving episodes

#### LanceDB Storage
- Stores high-dimensional embeddings for semantic comparison
- Integration with embedding generation services

### 4. Embedding Generation

Uses Ollama with the `bge-small` model to generate embeddings:
- 384-dimensional vectors representing semantic meaning
- Used for comparing episode purposes
- Integration with the embedding search module

## Integration with Main Application

The cognitive memory module is integrated into the screenshot analysis workflow in [main.rs](file:///c:/Repos/ctrlz/src/main.rs):

1. After each screenshot analysis, the system evaluates if a new episode should be created
2. If a new episode is needed, it generates embeddings for the purpose
3. Embeddings are stored in LanceDB and metadata in SQLite

## Database Schema

### SQLite: cognitive_episodes.db

Table: episodes
```
id TEXT PRIMARY KEY,
start_time INTEGER NOT NULL,
end_time INTEGER NOT NULL,
purpose TEXT NOT NULL,
summary TEXT NOT NULL,
sentiment TEXT NOT NULL,
embedding_id TEXT NOT NULL
```

### LanceDB

Collection for storing embeddings with references to episode IDs.

## Dependencies Added

1. `rusqlite` - For SQLite database operations
2. `lancedb` - For vector database operations
3. `uuid` - For generating unique identifiers
4. `serde` - For serialization/deserialization

## Future Improvements

1. Implement actual cosine similarity comparison for [should_start_new_episode](file:///c:/Repos/ctrlz/src/memory/cognitive.rs#L27-L38)
2. Add more sophisticated episode segmentation logic
3. Implement full LanceDB integration for storing and searching embeddings
4. Add episode merging or refinement capabilities