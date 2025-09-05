# ctrlz - Documentación Técnica T08

## 🧠 Sistema de Embeddings y Búsqueda Semántica

### Arquitectura General

```
┌─────────────────────┐    ┌─────────────────────┐    ┌─────────────────────┐
│   Window Tracking   │    │  Screenshot + LLaVA  │    │  Cognitive Episode  │
│   (main.rs:187)     │    │   (main.rs:227)     │    │   (cognitive.rs)    │
└──────────┬──────────┘    └──────────┬──────────┘    └──────────┬──────────┘
           │                          │                          │
           └──────────────────────────┼──────────────────────────┘
                                     │
                                     ▼
           ┌─────────────────────────────────────────────────────────────┐
           │              Embedding Generation                           │
           │         (search.rs:generate_embedding)                     │
           │                                                            │
           │  ┌─────────────┐    ┌─────────────┐    ┌─────────────┐     │
           │  │   Ollama    │───▶│ all-minilm  │───▶│ 384-dim vec │     │  
           │  │ API Call    │    │   Model     │    │  embedding  │     │
           │  └─────────────┘    └─────────────┘    └─────────────┘     │
           └─────────────────────────────────────────────────────────────┘
                                     │
                                     ▼
           ┌─────────────────────────────────────────────────────────────┐
           │                Vector Storage                               │
           │              (vector.rs + search.rs)                       │
           │                                                            │
           │  ┌─────────────┐    ┌─────────────┐    ┌─────────────┐     │
           │  │ sqlite-vec  │───▶│   Cosine    │───▶│   Search    │     │
           │  │  Database   │    │ Similarity  │    │  Results    │     │
           │  └─────────────┘    └─────────────┘    └─────────────┘     │
           └─────────────────────────────────────────────────────────────┘
                                     │
                                     ▼
           ┌─────────────────────────────────────────────────────────────┐
           │              Episode Retrieval                              │
           │         (storage.rs:get_episode_by_id)                     │
           │                                                            │
           │  ┌─────────────┐    ┌─────────────┐    ┌─────────────┐     │
           │  │  Episode    │───▶│   Format    │───▶│   Display   │     │
           │  │    Data     │    │  Results    │    │  to User    │     │
           │  └─────────────┘    └─────────────┘    └─────────────┘     │
           └─────────────────────────────────────────────────────────────┘
```

## 📊 Flujos de Datos

### 1. Generación de Episodios con Embeddings

**Trigger: Window Change** (main.rs:187-277)
```rust
if current_time - last_episode.start_time > 300 && 
   !title_similar_to_last_purpose {
    
    // 1. Crear episodio
    let new_episode = CognitiveEpisode::new(
        format!("Working on: {}", title),
        format!("Focus switched to {}", title), 
        "neutral"
    );
    
    // 2. Generar embedding
    let embedding = embedding_search.generate_embedding(&purpose_text)?;
    
    // 3. Almacenar en vector DB
    embedding_search.store_embedding(&episode_id, &embedding)?;
    
    // 4. Guardar episodio en SQLite
    storage.save_episode(&new_episode)?;
}
```

**Trigger: Screenshot Analysis** (main.rs:243-316)
```rust
match analyze_screenshot(&path_str) {
    Ok(analysis) => {
        if should_start_new_episode(&last_episode, &analysis.purpose) {
            // Similar flow pero con datos más ricos del análisis visual
            let new_episode = CognitiveEpisode::new(
                analysis.purpose.clone(),
                analysis.summary.clone(), 
                analysis.sentiment.clone()
            );
            // ... resto igual
        }
    }
}
```

### 2. Búsqueda Semántica

**Command: `cargo run search "query"`** (main.rs:100-135)
```rust
// 1. Generar embedding de la consulta
let query_embedding = embedding_search.generate_embedding(query)?;

// 2. Buscar similares en vector DB  
let similar_results = embedding_search.search_by_text(query, 5)?;

// 3. Para cada resultado, obtener episodio completo
for (episode_id, similarity_score) in similar_results {
    let episode = storage.get_episode_by_id(&episode_id)?;
    // 4. Formatear y mostrar resultado
}
```

## 🔍 Componentes Clave

### EmbeddingSearch (search.rs)

**Responsabilidades:**
- Comunicación con Ollama API
- Generación de embeddings de texto 
- Interfaz unificada vector ↔ SQLite
- Búsqueda por similitud coseno

**Métodos principales:**
```rust
pub async fn generate_embedding(&self, text: &str) -> Result<Vec<f32>>
pub fn store_embedding(&self, id: &str, embedding: &[f32]) -> Result<()>
pub async fn search_by_text(&self, query: &str, limit: usize) -> Result<Vec<(String, f32)>>
```

**Configuración:**
- URL: `http://localhost:11434/api/embeddings`
- Modelo: `all-minilm` (384 dimensiones)
- Timeout: 30 segundos por defecto

### VectorStore (vector.rs)

**Responsabilidades:**
- Manejo directo de sqlite-vec
- Operaciones CRUD sobre embeddings
- Índices de similitud coseno

**Esquema:**
```sql
CREATE VIRTUAL TABLE vec_episodes USING vec0(
    episode_id TEXT PRIMARY KEY,
    embedding FLOAT[384]
);
```

**Métodos principales:**
```rust
pub fn store_embedding(&self, episode_id: &str, embedding: &[f32]) -> SqliteResult<()>
pub fn find_similar(&self, embedding: &[f32], limit: usize) -> SqliteResult<Vec<(String, f32)>>
```

### Storage (storage.rs)

**Responsabilidades:**
- SQLite tradicional para episodios
- Metadatos y datos estructurados
- Queries temporales y filtros

**Esquema:**
```sql
CREATE TABLE episodes (
    id TEXT PRIMARY KEY,
    start_time INTEGER NOT NULL,
    end_time INTEGER NOT NULL,
    purpose TEXT NOT NULL,
    summary TEXT NOT NULL,
    sentiment TEXT NOT NULL,
    embedding_id TEXT  -- Conecta con vector DB
);
```

## ⚙️ Configuración y Parámetros

### Ollama Integration
```rust
// URL del API de embeddings
ollama_url: "http://localhost:11434/api/embeddings"

// Modelo para embeddings de texto
model: "all-minilm"  // 384 dimensiones

// Request format
{
    "model": "all-minilm",
    "prompt": "texto para procesar"
}

// Response format  
{
    "embedding": [0.1, -0.2, 0.3, ...] // Vec<f32> de 384 elementos
}
```

### Thresholds y Parámetros

```rust
// Tiempo mínimo entre episodios (window-based)
time_threshold: 300  // 5 minutos

// Límite de resultados en búsqueda
search_limit: 5      // Top 5 similares

// Timeout para requests a Ollama
timeout: 30000       // 30 segundos
```

### Archivos de Base de Datos

```
./ctrlz.db          # SQLite tradicional (episodios)
./ctrlz_vectors.db  # sqlite-vec (embeddings)
```

## 🔧 Manejo de Errores

### Estrategia de Resilencia

1. **Ollama no disponible**: Episodio se crea sin embedding
2. **Modelo no encontrado**: Error informativo, episodio se guarda
3. **Timeout en embedding**: Continúa sin embedding
4. **Vector DB corrupto**: Reinicializa automáticamente

### Error Types
```rust
// Embedding generation failed
Err("Failed to generate embedding: {error}")
// → Episode saved without embedding

// Vector storage failed  
Err("Failed to store embedding: {error}")
// → Episode saved, embedding lost

// Search failed
Err("Ollama API error: {json_error}")  
// → Returns empty results
```

## 📈 Métricas y Performance

### Dimensiones de Datos
- **Embedding size**: 384 float32 = ~1.5KB por episodio
- **Episode metadata**: ~500 bytes por episodio
- **Total per episode**: ~2KB (con embedding)

### Tiempos Esperados
- **Embedding generation**: 100-500ms (local Ollama)
- **Vector search**: <10ms (sqlite-vec índices)
- **Episode retrieval**: <5ms (SQLite B-tree)

### Escalabilidad
- **sqlite-vec** maneja millones de vectores eficientemente
- **Búsqueda** es sub-linear O(log n) con índices
- **Almacenamiento** crece linealmente con episodios

## 🧪 Testing y Validación

### Comandos de Test
```bash
# Test básico de funcionamiento
cargo run replay  # Debe mostrar episodios

# Test de búsqueda (requiere Ollama)
cargo run search "test"  # Debe responder sin error

# Test de creación de episodios
cargo run  # Ejecutar 1 minuto
# → Debe crear episodios automáticamente

# Validar embeddings
cargo run search "working"  # Debe encontrar episodios similares
```

### Validación Manual de Datos
```bash
# Inspeccionar SQLite tradicional
sqlite3 ctrlz.db ".tables"
sqlite3 ctrlz.db "SELECT count(*) FROM episodes;"

# Inspeccionar sqlite-vec
sqlite3 ctrlz_vectors.db "SELECT count(*) FROM vec_episodes;"
```

## 🔄 Próximas Mejoras (T09+)

### Optimizaciones Planeadas
1. **Batch embedding generation** para múltiples episodios
2. **Caching de embeddings** para textos repetitivos  
3. **Compresión de vectores** para reducir almacenamiento
4. **Índices personalizados** para búsquedas temporales + semánticas

### Extensiones Futuras
1. **Múltiples modelos** de embedding según contexto
2. **Fine-tuning local** de embeddings específicos del usuario
3. **Clustering automático** de episodios similares
4. **Análisis temporal** de patrones cognitivos

## 📚 Referencias Técnicas

- [sqlite-vec Documentation](https://github.com/asg017/sqlite-vec)
- [Ollama Embeddings API](https://github.com/ollama/ollama/blob/main/docs/api.md#generate-embeddings)  
- [all-MiniLM Model](https://huggingface.co/sentence-transformers/all-MiniLM-L6-v2)
- [Tauri Framework](https://tauri.app/)