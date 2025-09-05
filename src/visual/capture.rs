use crate::activity_scorer::ActivityScorer;
use std::error::Error;
use std::path::PathBuf;
use std::time::{Duration, Instant};
use std::sync::Mutex;

// List of blacklisted applications that should never be captured
const BLACKLIST: &[&str] = &[
    "Banking",
    "Password Manager",
    "Wallet",
    "Finance",
    // Add more as needed
];

pub struct SmartScreenshotManager {
    last_screenshot: Mutex<Instant>,
}

impl SmartScreenshotManager {
    pub fn new() -> Self {
        Self {
            last_screenshot: Mutex::new(Instant::now() - Duration::from_secs(60)), // Initialize to past
        }
    }

    /// Determines if a screenshot should be captured based on various conditions
    pub fn should_capture(&self, activity_scorer: &ActivityScorer, current_window: Option<String>) -> bool {
        // Check if enough time has passed since last screenshot (60 seconds)
        {
            let last_screenshot = self.last_screenshot.lock().unwrap();
            if last_screenshot.elapsed() < Duration::from_secs(60) {
                return false;
            }
        }

        // Check if activity score is high enough (> 60)
        let score = activity_scorer.score(current_window.clone());
        if score <= 60 {
            return false;
        }

        // Check if current application is whitelisted
        if let Some(ref window) = current_window {
            // Check if app is in whitelist
            let is_whitelisted = activity_scorer.is_whitelisted(window);
            if !is_whitelisted {
                return false;
            }

            // Check if app is in blacklist
            let is_blacklisted = BLACKLIST.iter().any(|&blacklisted| window.contains(blacklisted));
            if is_blacklisted {
                return false;
            }
        } else {
            return false;
        }

        true
    }

    /// Captures a screenshot and saves it as a PNG
    pub async fn capture(&self, app_handle: &tauri::AppHandle) -> Result<PathBuf, Box<dyn Error>> {
        // Update last screenshot time
        {
            let mut last_screenshot = self.last_screenshot.lock().unwrap();
            *last_screenshot = Instant::now();
        }

        // Take screenshot using tauri-plugin-screenshots
        let monitors = tauri_plugin_screenshots::get_screenshotable_monitors().await?;
        if monitors.is_empty() {
            return Err("No monitors available for screenshot".into());
        }
        
        // Get the primary monitor (first one)
        let primary_monitor = &monitors[0];
        let screenshot_path = tauri_plugin_screenshots::get_monitor_screenshot(app_handle.clone(), primary_monitor.id).await?;        
        
        // The plugin already saves the screenshot, so we just return the path
        Ok(screenshot_path.into())
    }
}