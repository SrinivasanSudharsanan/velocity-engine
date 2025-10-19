// use datafusion::prelude::SessionContext;
// use datafusion::execution::context::SessionConfig;
// use datafusion::error::Result;
// use std::sync::Arc;

// use crate::simd::enhancements::{SimdEnhancementManager, SimdConfig, SimdOptimizationLevel};
// use crate::EngineConfig;

// /// Velocity Session Context with SIMD optimizations
// pub struct VelocitySessionContext {
//     inner: SessionContext,
//     simd_manager: SimdEnhancementManager,
//     config: EngineConfig,
// }

// impl VelocitySessionContext {
//     /// Create a new Velocity session context
//     pub fn new(config: EngineConfig) -> Self {
//         let session_config = SessionConfig::new()
//             .with_target_partitions(config.parallelism)
//             .with_batch_size(config.batch_size);
        
//         let inner = SessionContext::new_with_config(session_config); // Fixed method name
        
//         // Configure SIMD enhancements
//         let simd_config = SimdConfig {
//             optimization_level: if config.enable_simd {
//                 SimdOptimizationLevel::Auto
//             } else {
//                 SimdOptimizationLevel::None
//             },
//             enabled_operators: std::collections::HashSet::from([
//                 "FilterExec".to_string(),
//                 "ProjectionExec".to_string(),
//                 "HashAggregateExec".to_string(),
//             ]),
//             min_data_size: 1024,
//             enable_profiling: true,
//         };
        
//         let simd_manager = SimdEnhancementManager::new(simd_config);
        
//         Self {
//             inner,
//             simd_manager,
//             config,
//         }
//     }
    
//     /// Get the inner DataFusion session context
//     pub fn inner(&self) -> &SessionContext {
//         &self.inner
//     }
    
//     /// Execute a SQL query with SIMD optimizations
//      /// Execute a SQL query with SIMD optimizations
//     pub async fn sql(&self, query: &str) -> Result<Arc<datafusion::dataframe::DataFrame>> {
//         let df = self.inner.sql(query).await?;
//         Ok(Arc::new(df)) // Wrap in Arc
//     }
    
//     /// Register a CSV data source
//     pub async fn register_csv(
//         &self,
//         name: &str,
//         path: &str,
//     ) -> Result<()> {
//         self.inner.register_csv(name, path, Default::default()).await
//     }
    
//     /// Register a Parquet data source
//     pub async fn register_parquet(
//         &self,
//         name: &str,
//         path: &str,
//     ) -> Result<()> {
//         self.inner.register_parquet(name, path, Default::default()).await
//     }
    
//     /// Get SIMD enhancement statistics
//     pub fn simd_stats(&self) -> crate::simd::enhancements::SimdEnhancementStats {
//         self.simd_manager.get_stats()
//     }
    
//     /// Check if SIMD optimizations are enabled
//     pub fn is_simd_enabled(&self) -> bool {
//         self.config.enable_simd
//     }
    
//     /// Get session configuration
//     pub fn config(&self) -> &EngineConfig {
//         &self.config
//     }
// }

// // Implement Deref for seamless access to inner SessionContext methods
// impl std::ops::Deref for VelocitySessionContext {
//     type Target = SessionContext;
    
//     fn deref(&self) -> &Self::Target {
//         &self.inner
//     }
// }

// // Provide access to common SessionContext methods
// impl VelocitySessionContext {
//     /// Create a DataFrame from a SQL query
//     pub async fn sql_df(&self, query: &str) -> Result<Arc<datafusion::dataframe::DataFrame>> {
//         self.inner.sql(query).await
//     }
    
//     /// Get the session configuration
//     pub fn session_config(&self) -> &SessionConfig {
//         &self.inner.copied_config()
//     }
// }

// #[cfg(test)]
// mod tests {
//     use super::*;
    
//     #[tokio::test]
//     async fn test_session_creation() {
//         let config = EngineConfig::default();
//         let session = VelocitySessionContext::new(config);
        
//         assert!(session.is_simd_enabled());
//     }
// }


use datafusion::prelude::SessionContext;
use datafusion::execution::context::SessionConfig;
use datafusion::error::Result;
use std::sync::Arc;

use crate::simd::enhancements::{SimdEnhancementManager, SimdConfig, SimdOptimizationLevel};
use crate::EngineConfig;

/// Velocity Session Context with SIMD optimizations
pub struct VelocitySessionContext {
    inner: SessionContext,
    simd_manager: SimdEnhancementManager,
    config: EngineConfig,
}

impl VelocitySessionContext {
    /// Create a new Velocity session context
    pub fn new(config: EngineConfig) -> Self {
        let session_config = SessionConfig::new()
            .with_target_partitions(config.parallelism)
            .with_batch_size(config.batch_size);
        
        let inner = SessionContext::new_with_config(session_config);
        
        // Configure SIMD enhancements
        let simd_config = SimdConfig {
            optimization_level: if config.enable_simd {
                SimdOptimizationLevel::Auto
            } else {
                SimdOptimizationLevel::None
            },
            ..Default::default()
        };
        
        let simd_manager = SimdEnhancementManager::new(simd_config);
        
        Self {
            inner,
            simd_manager,
            config,
        }
    }
    
    /// Execute a SQL query
    pub async fn sql(&self, query: &str) -> Result<Arc<datafusion::dataframe::DataFrame>> {
        let df = self.inner.sql(query).await?;
        Ok(Arc::new(df))
    }
    
    /// Get session configuration
    pub fn session_config(&self) -> SessionConfig {
        self.inner.copied_config()
    }
    
    /// Get SIMD enhancement statistics
    pub fn simd_stats(&self) -> crate::simd::enhancements::SimdEnhancementStats {
        self.simd_manager.get_stats()
    }
}