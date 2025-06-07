use std::fs::{File, OpenOptions};
use std::io::Write;
use std::time::{SystemTime, UNIX_EPOCH};
use std::path::Path;

use crate::error::VsmError;

pub struct Logger {
    file: File,
}

impl Logger {
    pub fn new(path: &str) -> Result<Self, VsmError> {
        let file_path = Path::new(path);
        
        // Create directory if it doesn't exist
        if let Some(parent) = file_path.parent() {
            if !parent.exists() {
                std::fs::create_dir_all(parent).map_err(|e| {
                    VsmError::LoggingError(format!("Failed to create log directory: {}", e))
                })?;
            }
        }
        
        let file = OpenOptions::new()
            .create(true)
            .append(true)
            .open(path)
            .map_err(|e| VsmError::LoggingError(format!("Failed to open log file: {}", e)))?;
        
        Ok(Logger { file })
    }
    
    fn get_timestamp(&self) -> String {
        let now = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap_or_else(|_| std::time::Duration::from_secs(0));
        
        let secs = now.as_secs();
        let millis = now.subsec_millis();
        
        // Format timestamp with milliseconds (YYYY-MM-DD HH:MM:SS.mmm)
        let datetime = chrono::NaiveDateTime::from_timestamp_opt(secs as i64, 0)
            .unwrap_or(chrono::NaiveDateTime::from_timestamp_opt(0, 0).unwrap());
        
        format!("{}.{:03}", datetime.format("%Y-%m-%d %H:%M:%S"), millis)
    }
    
    pub fn log_info(&mut self, message: &str) -> Result<(), VsmError> {
        self.log("INFO", message)
    }
    
    pub fn log_error(&mut self, message: &str) -> Result<(), VsmError> {
        self.log("ERROR", message)
    }
    
    pub fn log_debug(&mut self, message: &str) -> Result<(), VsmError> {
        self.log("DEBUG", message)
    }
    
    pub fn log_function_call(&mut self, function_name: &str, details: Option<&str>) -> Result<(), VsmError> {
        let message = if let Some(details) = details {
            format!("Called function: {} - {}", function_name, details)
        } else {
            format!("Called function: {}", function_name)
        };
        
        self.log("TRACE", &message)
    }
    
    fn log(&mut self, level: &str, message: &str) -> Result<(), VsmError> {
        let timestamp = self.get_timestamp();
        let log_line = format!("[{}] [{}] {}\n", timestamp, level, message);
        
        self.file.write_all(log_line.as_bytes()).map_err(|e| {
            VsmError::LoggingError(format!("Failed to write to log file: {}", e))
        })?;
        
        // Flush to ensure log is written immediately
        self.file.flush().map_err(|e| {
            VsmError::LoggingError(format!("Failed to flush log file: {}", e))
        })?;
        
        Ok(())
    }
}