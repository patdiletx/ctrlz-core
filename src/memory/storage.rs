use rusqlite::{Connection, Result, params};
use crate::memory::cognitive::CognitiveEpisode;
use uuid::Uuid;

#[derive(Debug, Clone)]
pub struct Feedback {
    pub id: String,
    pub episode_id: String,
    pub feedback_type: String, // "positive", "negative", "comment"
    pub comment: Option<String>,
    pub timestamp: u64,
}

impl Feedback {
    pub fn new(episode_id: String, feedback_type: String, comment: Option<String>) -> Self {
        Self {
            id: Uuid::new_v4().to_string(),
            episode_id,
            feedback_type,
            comment,
            timestamp: std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_secs(),
        }
    }
}

pub struct Storage {
    conn: Connection,
}

impl Storage {
    pub fn new() -> Result<Self> {
        let conn = Connection::open("cognitive_episodes.db")?;
        
        // Create table if it doesn't exist
        conn.execute(
            "CREATE TABLE IF NOT EXISTS episodes (
                id TEXT PRIMARY KEY,
                start_time INTEGER NOT NULL,
                end_time INTEGER NOT NULL,
                purpose TEXT NOT NULL,
                summary TEXT NOT NULL,
                sentiment TEXT NOT NULL,
                embedding_id TEXT NOT NULL
            )",
            [],
        )?;
        
        // Create feedback table
        conn.execute(
            "CREATE TABLE IF NOT EXISTS feedback (
                id TEXT PRIMARY KEY,
                episode_id TEXT NOT NULL,
                feedback_type TEXT NOT NULL, -- 'positive', 'negative', 'comment'
                comment TEXT,
                timestamp INTEGER NOT NULL,
                FOREIGN KEY(episode_id) REFERENCES episodes(id)
            )",
            [],
        )?;

        // Add indexes for fast timestamp queries
        conn.execute(
            "CREATE INDEX IF NOT EXISTS idx_episodes_start_time ON episodes(start_time)",
            [],
        )?;
        
        conn.execute(
            "CREATE INDEX IF NOT EXISTS idx_episodes_end_time ON episodes(end_time)",
            [],
        )?;
        
        // Compound index for time range queries
        conn.execute(
            "CREATE INDEX IF NOT EXISTS idx_episodes_time_range ON episodes(start_time, end_time)",
            [],
        )?;

        // Add indexes for feedback table
        conn.execute(
            "CREATE INDEX IF NOT EXISTS idx_feedback_episode_id ON feedback(episode_id)",
            [],
        )?;
        
        conn.execute(
            "CREATE INDEX IF NOT EXISTS idx_feedback_timestamp ON feedback(timestamp)",
            [],
        )?;
        
        Ok(Storage { conn })
    }
    
    pub fn save_episode(&self, episode: &CognitiveEpisode) -> Result<()> {
        self.conn.execute(
            "INSERT OR REPLACE INTO episodes (id, start_time, end_time, purpose, summary, sentiment, embedding_id)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
            params![
                episode.id,
                episode.start_time,
                episode.end_time,
                episode.purpose,
                episode.summary,
                episode.sentiment,
                episode.embedding_id,
            ],
        )?;
        
        Ok(())
    }
    
    pub fn get_last_episode(&self) -> Result<Option<CognitiveEpisode>> {
        let mut stmt = self.conn.prepare(
            "SELECT id, start_time, end_time, purpose, summary, sentiment, embedding_id
             FROM episodes 
             ORDER BY end_time DESC 
             LIMIT 1"
        )?;
        
        let mut rows = stmt.query([])?;
        
        if let Some(row) = rows.next()? {
            Ok(Some(CognitiveEpisode {
                id: row.get(0)?,
                start_time: row.get(1)?,
                end_time: row.get(2)?,
                purpose: row.get(3)?,
                summary: row.get(4)?,
                sentiment: row.get(5)?,
                embedding_id: row.get(6)?,
            }))
        } else {
            Ok(None)
        }
    }
    
    pub fn get_episodes_by_time_range(&self, start: u64, end: u64) -> Result<Vec<CognitiveEpisode>> {
        let mut stmt = self.conn.prepare(
            "SELECT id, start_time, end_time, purpose, summary, sentiment, embedding_id
             FROM episodes 
             WHERE start_time >= ?1 AND end_time <= ?2
             ORDER BY start_time"
        )?;
        
        let rows = stmt.query_map(params![start, end], |row| {
            Ok(CognitiveEpisode {
                id: row.get(0)?,
                start_time: row.get(1)?,
                end_time: row.get(2)?,
                purpose: row.get(3)?,
                summary: row.get(4)?,
                sentiment: row.get(5)?,
                embedding_id: row.get(6)?,
            })
        })?;
        
        let mut episodes = Vec::new();
        for episode in rows {
            episodes.push(episode?);
        }
        
        Ok(episodes)
    }

    /// Get recent episodes for replay functionality (simple version)
    pub fn get_recent_episodes(&self, limit: usize) -> Result<Vec<(i64, String, String)>> {
        let mut stmt = self.conn.prepare(
            "SELECT start_time, purpose, sentiment
             FROM episodes 
             ORDER BY start_time DESC 
             LIMIT ?1"
        )?;
        
        let rows = stmt.query_map([limit as i64], |row| {
            Ok((
                row.get::<_, i64>(0)?, // start_time
                row.get::<_, String>(1)?, // purpose
                row.get::<_, String>(2)?, // sentiment
            ))
        })?;
        
        let mut episodes = Vec::new();
        for episode in rows {
            episodes.push(episode?);
        }
        
        Ok(episodes)
    }

    /// Get recent episodes with full information for enhanced replay
    pub fn get_recent_episodes_full(&self, limit: usize) -> Result<Vec<CognitiveEpisode>> {
        let mut stmt = self.conn.prepare(
            "SELECT id, start_time, end_time, purpose, summary, sentiment, embedding_id
             FROM episodes 
             ORDER BY start_time DESC 
             LIMIT ?1"
        )?;
        
        let rows = stmt.query_map([limit as i64], |row| {
            Ok(CognitiveEpisode {
                id: row.get(0)?,
                start_time: row.get(1)?,
                end_time: row.get(2)?,
                purpose: row.get(3)?,
                summary: row.get(4)?,
                sentiment: row.get(5)?,
                embedding_id: row.get(6)?,
            })
        })?;
        
        let mut episodes = Vec::new();
        for episode in rows {
            episodes.push(episode?);
        }
        
        Ok(episodes)
    }

    /// Get episodes with filters for advanced replay
    pub fn get_episodes_filtered(&self, limit: usize, days_back: Option<u64>, sentiment_filter: Option<&str>, episode_type_filter: Option<&str>) -> Result<Vec<CognitiveEpisode>> {
        let mut query = "SELECT id, start_time, end_time, purpose, summary, sentiment, embedding_id FROM episodes WHERE 1=1".to_string();
        let mut params: Vec<Box<dyn rusqlite::ToSql>> = Vec::new();
        
        // Apply time filter
        if let Some(days) = days_back {
            let now = std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_secs();
            let time_threshold = now - (days * 24 * 3600);
            query.push_str(" AND start_time >= ?");
            params.push(Box::new(time_threshold as i64));
        }
        
        // Apply sentiment filter
        if let Some(sentiment) = sentiment_filter {
            query.push_str(" AND sentiment = ?");
            params.push(Box::new(sentiment.to_string()));
        }
        
        // Apply episode type filter
        if let Some(episode_type) = episode_type_filter {
            match episode_type {
                "window" => query.push_str(" AND purpose LIKE 'Working on:%'"),
                "analysis" => query.push_str(" AND purpose NOT LIKE 'Working on:%'"),
                _ => {}
            }
        }
        
        query.push_str(" ORDER BY start_time DESC LIMIT ?");
        params.push(Box::new(limit as i64));
        
        let mut stmt = self.conn.prepare(&query)?;
        let param_refs: Vec<&dyn rusqlite::ToSql> = params.iter().map(|p| p.as_ref()).collect();
        
        let rows = stmt.query_map(&param_refs[..], |row| {
            Ok(CognitiveEpisode {
                id: row.get(0)?,
                start_time: row.get(1)?,
                end_time: row.get(2)?,
                purpose: row.get(3)?,
                summary: row.get(4)?,
                sentiment: row.get(5)?,
                embedding_id: row.get(6)?,
            })
        })?;
        
        let mut episodes = Vec::new();
        for episode in rows {
            episodes.push(episode?);
        }
        
        Ok(episodes)
    }

    /// Get episode by ID for search functionality
    pub fn get_episode_by_id(&self, episode_id: &str) -> Result<Option<CognitiveEpisode>> {
        let mut stmt = self.conn.prepare(
            "SELECT id, start_time, end_time, purpose, summary, sentiment, embedding_id
             FROM episodes 
             WHERE id = ?1"
        )?;
        
        let mut rows = stmt.query([episode_id])?;
        
        if let Some(row) = rows.next()? {
            Ok(Some(CognitiveEpisode {
                id: row.get(0)?,
                start_time: row.get(1)?,
                end_time: row.get(2)?,
                purpose: row.get(3)?,
                summary: row.get(4)?,
                sentiment: row.get(5)?,
                embedding_id: row.get(6)?,
            }))
        } else {
            Ok(None)
        }
    }

    // Feedback methods
    pub fn save_feedback(&self, feedback: &Feedback) -> Result<()> {
        self.conn.execute(
            "INSERT OR REPLACE INTO feedback (id, episode_id, feedback_type, comment, timestamp)
             VALUES (?1, ?2, ?3, ?4, ?5)",
            params![
                feedback.id,
                feedback.episode_id,
                feedback.feedback_type,
                feedback.comment,
                feedback.timestamp as i64,
            ],
        )?;
        
        Ok(())
    }

    pub fn get_feedback_by_episode(&self, episode_id: &str) -> Result<Vec<Feedback>> {
        let mut stmt = self.conn.prepare(
            "SELECT id, episode_id, feedback_type, comment, timestamp
             FROM feedback 
             WHERE episode_id = ?1
             ORDER BY timestamp DESC"
        )?;
        
        let rows = stmt.query_map([episode_id], |row| {
            Ok(Feedback {
                id: row.get(0)?,
                episode_id: row.get(1)?,
                feedback_type: row.get(2)?,
                comment: row.get(3)?,
                timestamp: row.get::<_, i64>(4)? as u64,
            })
        })?;
        
        let mut feedback_list = Vec::new();
        for feedback in rows {
            feedback_list.push(feedback?);
        }
        
        Ok(feedback_list)
    }

    pub fn get_all_feedback(&self, limit: Option<usize>) -> Result<Vec<(Feedback, CognitiveEpisode)>> {
        let mut query = "SELECT f.id, f.episode_id, f.feedback_type, f.comment, f.timestamp,
                                e.id, e.start_time, e.end_time, e.purpose, e.summary, e.sentiment, e.embedding_id
                         FROM feedback f
                         JOIN episodes e ON f.episode_id = e.id
                         ORDER BY f.timestamp DESC".to_string();
        
        if let Some(limit_val) = limit {
            query.push_str(&format!(" LIMIT {}", limit_val));
        }

        let mut stmt = self.conn.prepare(&query)?;
        let rows = stmt.query_map([], |row| {
            let feedback = Feedback {
                id: row.get(0)?,
                episode_id: row.get(1)?,
                feedback_type: row.get(2)?,
                comment: row.get(3)?,
                timestamp: row.get::<_, i64>(4)? as u64,
            };
            
            let episode = CognitiveEpisode {
                id: row.get(5)?,
                start_time: row.get(6)?,
                end_time: row.get(7)?,
                purpose: row.get(8)?,
                summary: row.get(9)?,
                sentiment: row.get(10)?,
                embedding_id: row.get(11)?,
            };
            
            Ok((feedback, episode))
        })?;
        
        let mut feedback_episodes = Vec::new();
        for item in rows {
            feedback_episodes.push(item?);
        }
        
        Ok(feedback_episodes)
    }

    pub fn get_feedback_stats(&self) -> Result<(usize, usize, usize)> {
        let mut stmt = self.conn.prepare(
            "SELECT 
                SUM(CASE WHEN feedback_type = 'positive' THEN 1 ELSE 0 END) as positive,
                SUM(CASE WHEN feedback_type = 'negative' THEN 1 ELSE 0 END) as negative,
                SUM(CASE WHEN feedback_type = 'comment' THEN 1 ELSE 0 END) as comments
             FROM feedback"
        )?;
        
        let mut rows = stmt.query([])?;
        if let Some(row) = rows.next()? {
            Ok((
                row.get::<_, Option<i64>>(0).unwrap_or(Some(0)).unwrap_or(0) as usize,
                row.get::<_, Option<i64>>(1).unwrap_or(Some(0)).unwrap_or(0) as usize,
                row.get::<_, Option<i64>>(2).unwrap_or(Some(0)).unwrap_or(0) as usize,
            ))
        } else {
            Ok((0, 0, 0))
        }
    }
}