# Cognitive Memory Database Schema

## SQLite Database: cognitive_episodes.db

### Table: episodes

| Column       | Type         | Description                           |
|--------------|--------------|---------------------------------------|
| id           | TEXT (UUID)  | Unique identifier for the episode     |
| start_time   | INTEGER      | Unix timestamp when episode started   |
| end_time     | INTEGER      | Unix timestamp when episode ended     |
| purpose      | TEXT         | The purpose of the cognitive episode  |
| summary      | TEXT         | Summary of the activities             |
| sentiment    | TEXT         | Emotional state during the episode    |
| embedding_id | TEXT         | Reference to the embedding in LanceDB |

## LanceDB Collection

### Collection: embeddings

Stores vector embeddings generated from episode purposes using the bge-small model.

| Field  | Type         | Description                              |
|--------|--------------|------------------------------------------|
| id     | TEXT         | Unique identifier (embedding_id)         |
| vector | FLOAT32[]    | 384-dimensional embedding vector         |
| source | TEXT         | Reference to the episode ID              |

## Embedding Generation

We use the Ollama bge-small model to generate embeddings:

```bash
curl http://localhost:11434/api/embeddings \
  -H "Content-Type: application/json" \
  -d '{
    "model": "bge-small",
    "prompt": "programming in Rust"
  }'
```

This returns a 384-dimensional vector that represents the semantic meaning of the text.