use keyboard_types::{KeyboardEvent, KeyState};
use enigo::{Enigo, MouseControllable};
use std::time::{Duration, Instant};

pub struct ActivityScorer {
    // Track keyboard events for KPM calculation
    keyboard_events: Vec<Instant>,
    // Track mouse positions for movement calculation
    mouse_positions: Vec<(Instant, (i32, i32))>,
    // Track window changes
    window_changes: Vec<Instant>,
    // Last window title for detecting changes
    last_window_title: Option<String>,
    // Whitelisted productive applications
    whitelist: Vec<String>,
    // Inactivity tracking
    last_activity: Instant,
    inactivity_threshold_minutes: u64,
    was_inactive: bool,
}

impl ActivityScorer {
    pub fn new() -> Self {
        let whitelist = vec![
            "Code".to_string(),     // VS Code
            "Figma".to_string(),    // Figma
            "Notion".to_string(),   // Notion
            // Add more as needed
        ];
        
        Self {
            keyboard_events: Vec::new(),
            mouse_positions: Vec::new(),
            window_changes: Vec::new(),
            last_window_title: None,
            whitelist,
            last_activity: Instant::now(),
            inactivity_threshold_minutes: 15, // 15 minutes of inactivity
            was_inactive: false,
        }
    }

    // Record a keyboard event
    pub fn record_keyboard_event(&mut self, event: KeyboardEvent) {
        // Only count key presses, not releases
        if event.state == KeyState::Down {
            self.clean_old_events();
            self.keyboard_events.push(Instant::now());
            self.record_activity();
        }
    }

    // Record mouse position
    pub fn record_mouse_position(&mut self) {
        self.clean_old_events();
        let enigo = Enigo::new();
        let pos = enigo.mouse_location();
        self.mouse_positions.push((Instant::now(), pos));
        self.record_activity();
    }

    // Record window change
    pub fn record_window_change(&mut self, window_title: String) {
        self.clean_old_events();
        
        let is_new_window = match &self.last_window_title {
            Some(title) => *title != window_title,
            None => true,
        };
        
        if is_new_window {
            self.window_changes.push(Instant::now());
            self.last_window_title = Some(window_title);
            self.record_activity();
        }
    }

    // Clean events older than 1 minute
    fn clean_old_events(&mut self) {
        let one_minute_ago = Instant::now() - Duration::from_secs(60);
        
        self.keyboard_events.retain(|&time| time > one_minute_ago);
        self.mouse_positions.retain(|&(time, _)| time > one_minute_ago);
        self.window_changes.retain(|&time| time > one_minute_ago);
    }

    // Calculate the focus score (0-100)
    pub fn score(&self, current_window: Option<String>) -> u8 {
        let mut score = 0;
        
        // Rule 1: KPM > 10 → +30 points
        let kpm = self.calculate_kpm();
        if kpm > 10.0 {
            score += 30;
        }
        
        // Rule 2: Mouse movement > 50px/s → +20 points
        let mouse_speed = self.calculate_mouse_speed();
        if mouse_speed > 50.0 {
            score += 20;
        }
        
        // Rule 3: Window changes < 3 per minute → +20 points
        let window_changes = self.calculate_window_changes_per_minute();
        if window_changes < 3.0 {
            score += 20;
        }
        
        // Rule 4: App in whitelist → +30 points
        if let Some(window) = &current_window {
            if self.is_whitelisted(window) {
                score += 30;
            }
        }
        
        // Ensure score doesn't exceed 100
        score.min(100)
    }

    // Calculate keys per minute
    fn calculate_kpm(&self) -> f64 {
        let duration = Duration::from_secs(60); // 1 minute
        let one_minute_ago = Instant::now() - duration;
        
        let recent_events = self.keyboard_events
            .iter()
            .filter(|&&time| time > one_minute_ago)
            .count();
            
        recent_events as f64
    }

    // Calculate average mouse speed in pixels/second
    fn calculate_mouse_speed(&self) -> f64 {
        if self.mouse_positions.len() < 2 {
            return 0.0;
        }

        let mut total_distance = 0.0;
        let mut total_time = Duration::new(0, 0);
        
        for i in 1..self.mouse_positions.len() {
            let (time1, (x1, y1)) = self.mouse_positions[i - 1];
            let (time2, (x2, y2)) = self.mouse_positions[i];
            
            // Calculate distance between points
            let dx = (x2 - x1) as f64;
            let dy = (y2 - y1) as f64;
            let distance = (dx * dx + dy * dy).sqrt();
            
            total_distance += distance;
            total_time += time2.duration_since(time1);
        }
        
        // Convert to pixels per second
        if total_time.as_secs_f64() > 0.0 {
            total_distance / total_time.as_secs_f64()
        } else {
            0.0
        }
    }

    // Calculate window changes per minute
    fn calculate_window_changes_per_minute(&self) -> f64 {
        let duration = Duration::from_secs(60); // 1 minute
        let one_minute_ago = Instant::now() - duration;
        
        let recent_changes = self.window_changes
            .iter()
            .filter(|&&time| time > one_minute_ago)
            .count();
            
        recent_changes as f64
    }

    // Check if current window is in whitelist
    pub fn is_whitelisted(&self, window_title: &str) -> bool {
        self.whitelist.iter().any(|app| window_title.contains(app))
    }

    pub fn record_key_press(&mut self) {
        let now = Instant::now();
        self.keyboard_events.retain(|t| now.duration_since(*t) < Duration::from_secs(60));
        self.keyboard_events.push(now);
        self.record_activity();
    }
    
    // Record any activity to reset inactivity timer
    fn record_activity(&mut self) {
        self.last_activity = Instant::now();
    }
    
    // Check if user has been inactive for too long
    pub fn is_inactive(&self) -> bool {
        let inactivity_duration = Instant::now().duration_since(self.last_activity);
        inactivity_duration > Duration::from_secs(self.inactivity_threshold_minutes * 60)
    }
    
    // Check if user was inactive but is now active (transition from inactive to active)
    pub fn just_returned_from_inactivity(&mut self) -> bool {
        let currently_inactive = self.is_inactive();
        
        if self.was_inactive && !currently_inactive {
            // User was inactive but now is active
            self.was_inactive = false;
            true
        } else if currently_inactive {
            // Still inactive or becoming inactive
            self.was_inactive = true;
            false
        } else {
            // Still active
            false
        }
    }
    
    // Get inactivity duration in minutes
    pub fn get_inactivity_duration_minutes(&self) -> u64 {
        let inactivity_duration = Instant::now().duration_since(self.last_activity);
        inactivity_duration.as_secs() / 60
    }
    
    // Set inactivity threshold
    pub fn set_inactivity_threshold(&mut self, minutes: u64) {
        self.inactivity_threshold_minutes = minutes;
    }
    
    // Get current activity status
    pub fn get_activity_status(&self) -> String {
        if self.is_inactive() {
            let minutes = self.get_inactivity_duration_minutes();
            if minutes < 60 {
                format!("Inactivo por {} minutos", minutes)
            } else {
                let hours = minutes / 60;
                let remaining_minutes = minutes % 60;
                if remaining_minutes == 0 {
                    format!("Inactivo por {} hora(s)", hours)
                } else {
                    format!("Inactivo por {}h {}m", hours, remaining_minutes)
                }
            }
        } else {
            "Activo".to_string()
        }
    }
}