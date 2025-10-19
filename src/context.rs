// Remove the unused import
// use std::sync::Arc;

#[derive(Debug, Clone)]
pub struct SessionConfig {
    pub batch_size: usize,
    pub memory_limit: usize,
    pub parallelism: usize,
}

impl Default for SessionConfig {
    fn default() -> Self {
        Self {
            batch_size: 8192,
            memory_limit: 512 * 1024 * 1024, // 512MB
            parallelism: num_cpus::get(),
        }
    }
}

#[derive(Debug, Clone)]
pub struct TaskContext {
    pub session_config: SessionConfig,
    pub task_id: String,
    pub partition_id: usize,
}

impl TaskContext {
    pub fn new(session_config: SessionConfig, task_id: String, partition_id: usize) -> Self {
        Self {
            session_config,
            task_id,
            partition_id,
        }
    }
    
    pub fn default() -> Self {
        Self {
            session_config: SessionConfig::default(),
            task_id: "default".to_string(),
            partition_id: 0,
        }
    }
}