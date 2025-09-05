use rusqlite::{Connection, Result as SqliteResult, ffi::sqlite3_auto_extension};
use sqlite_vec::sqlite3_vec_init;
use std::path::Path;

/// Vector store implementation using sqlite-vec for embedding storage and search
pub struct VectorStore {
    conn: Connection,
}

impl VectorStore {
    /// Initialize a new VectorStore with the given database path
    pub fn new<P: AsRef<Path>>(db_path: P) -> SqliteResult<Self> {
        // Register the sqlite-vec extension
        unsafe {
            sqlite3_auto_extension(Some(std::mem::transmute(sqlite3_vec_init as *const ())));
        }
        
        let conn = Connection::open(db_path)?;
        
        // Create the vector table for similarity search
        conn.execute(
            r#"
            CREATE VIRTUAL TABLE IF NOT EXISTS vec_embeddings USING vec0(
                episode_id TEXT PRIMARY KEY,
                embedding FLOAT[384]
            )
            "#,
            [],
        )?;

        Ok(VectorStore { conn })
    }

    /// Insert or update an embedding for a given episode ID
    pub fn insert_embedding(&self, episode_id: &str, embedding: &[f32]) -> SqliteResult<()> {
        // Insert into vector table for similarity search using zerocopy
        self.conn.execute(
            "INSERT OR REPLACE INTO vec_embeddings (episode_id, embedding) VALUES (?1, ?2)",
            rusqlite::params![episode_id, bytemuck::cast_slice::<f32, u8>(embedding)],
        )?;

        Ok(())
    }

    /// Search for similar embeddings using cosine similarity
    pub fn search_similar(&self, query_embedding: &[f32], limit: usize) -> SqliteResult<Vec<(String, f64)>> {
        let mut stmt = self.conn.prepare(&format!(
            r#"
            SELECT episode_id, distance
            FROM vec_embeddings
            WHERE embedding MATCH ?1
            ORDER BY distance ASC
            LIMIT {}
            "#,
            limit
        ))?;

        let rows = stmt.query_map([bytemuck::cast_slice::<f32, u8>(query_embedding)], |row| {
            Ok((
                row.get::<_, String>(0)?,
                row.get::<_, f64>(1)?,
            ))
        })?;

        let mut results = Vec::new();
        for row in rows {
            results.push(row?);
        }

        Ok(results)
    }

    /// Get the total number of stored embeddings
    pub fn count(&self) -> SqliteResult<i64> {
        let mut stmt = self.conn.prepare("SELECT COUNT(*) FROM vec_embeddings")?;
        let count = stmt.query_row([], |row| row.get(0))?;
        Ok(count)
    }

    /// Delete an embedding by episode ID
    pub fn delete_embedding(&self, episode_id: &str) -> SqliteResult<()> {
        self.conn.execute(
            "DELETE FROM vec_embeddings WHERE episode_id = ?1",
            [episode_id],
        )?;

        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_vector_store_basic_operations() -> SqliteResult<()> {
        // Create in-memory database for testing
        let store = VectorStore::new(":memory:")?;
        
        // Test embedding (384-dimensional for bge-small)
        let test_embedding: Vec<f32> = (0..384).map(|i| i as f32 / 384.0).collect();
        let episode_id = "test_episode_1";
        
        // Insert embedding
        store.insert_embedding(episode_id, &test_embedding)?;
        
        // Check count
        assert_eq!(store.count()?, 1);
        
        // Test search (should find itself)
        let search_results = store.search_similar(&test_embedding, 5)?;
        assert_eq!(search_results.len(), 1);
        assert_eq!(search_results[0].0, episode_id);
        
        // Delete embedding
        store.delete_embedding(episode_id)?;
        assert_eq!(store.count()?, 0);
        
        Ok(())
    }
}