// // use datafusion::physical_plan::{ExecutionPlan, FilterExec, ProjectionExec};
// // use datafusion::physical_expr::PhysicalExpr;
// // use datafusion::error::{DataFusionError, Result};
// // use std::collections::HashSet;
// // use std::sync::Arc;

// // use crate::simd::dispatch::SimdRuntime;
// // use crate::physical::filter_simd::VelocityFilter;
// // use crate::physical::projection_simd::VelocityProjection;

// // /// SIMD-enhanced operator registry
// // pub struct SimdOperatorRegistry {
// //     enabled_operators: HashSet<String>,
// //     simd_runtime: SimdRuntime,
// // }

// // impl SimdOperatorRegistry {
// //     pub fn new() -> Self {
// //         Self {
// //             enabled_operators: HashSet::from([
// //                 "FilterExec".to_string(),
// //                 "ProjectionExec".to_string(), 
// //                 "HashAggregateExec".to_string(),
// //                 "SortExec".to_string(),
// //             ]),
// //             simd_runtime: SimdRuntime::detect(),
// //         }
// //     }
    
// //     /// Check if an operator type should be enhanced with SIMD
// //     pub fn should_enhance(&self, plan: &dyn ExecutionPlan) -> bool {
// //         let name = plan.name();
// //         self.enabled_operators.contains(name)
// //     }
    
// //     /// Wrap DataFusion operators with SIMD capabilities
// //     pub fn enhance_operator(&self, plan: Arc<dyn ExecutionPlan>) -> Arc<dyn ExecutionPlan> {
// //         if !self.should_enhance(plan.as_ref()) {
// //             return plan;
// //         }
        
// //         match plan.as_any().downcast_ref::<FilterExec>() {
// //             Some(filter) => self.enhance_filter(filter),
// //             None => match plan.as_any().downcast_ref::<ProjectionExec>() {
// //                 Some(projection) => self.enhance_projection(projection),
// //                 None => plan, // Return original if no enhancement available
// //             },
// //         }
// //     }
    
// //     fn enhance_filter(&self, filter: &FilterExec) -> Arc<dyn ExecutionPlan> {
// //         Arc::new(VelocityFilter::new(filter.clone()))
// //     }
    
// //     fn enhance_projection(&self, projection: &ProjectionExec) -> Arc<dyn ExecutionPlan> {
// //         Arc::new(VelocityProjection::new(projection.clone()))
// //     }
    
// //     /// Recursively enhance an entire execution plan
// //     pub fn enhance_plan(&self, plan: Arc<dyn ExecutionPlan>) -> Result<Arc<dyn ExecutionPlan>> {
// //         // First enhance children recursively
// //         let enhanced_children: Result<Vec<_>> = plan.children()
// //             .iter()
// //             .map(|child| self.enhance_plan(child.clone()))
// //             .collect();
        
// //         let enhanced_children = enhanced_children?;
        
// //         // If children changed, create new plan with enhanced children
// //         let plan_with_enhanced_children = if enhanced_children != plan.children() {
// //             plan.with_new_children(enhanced_children)?
// //         } else {
// //             plan
// //         };
        
// //         // Apply SIMD enhancements to this node
// //         Ok(self.enhance_operator(plan_with_enhanced_children))
// //     }
    
// //     /// Get statistics about SIMD enhancements
// //     pub fn get_stats(&self) -> SimdEnhancementStats {
// //         SimdEnhancementStats {
// //             avx2_available: self.simd_runtime.avx2,
// //             avx512_available: self.simd_runtime.avx512,
// //             neon_available: self.simd_runtime.neon,
// //             enabled_operators: self.enabled_operators.len(),
// //             simd_width: self.simd_runtime.simd_width,
// //         }
// //     }
    
// //     /// Enable or disable specific operators
// //     pub fn set_operator_enabled(&mut self, operator: &str, enabled: bool) {
// //         if enabled {
// //             self.enabled_operators.insert(operator.to_string());
// //         } else {
// //             self.enabled_operators.remove(operator);
// //         }
// //     }
// // }

// // impl Default for SimdOperatorRegistry {
// //     fn default() -> Self {
// //         Self::new()
// //     }
// // }

// // /// Statistics about SIMD enhancements
// // #[derive(Debug, Clone)]
// // pub struct SimdEnhancementStats {
// //     pub avx2_available: bool,
// //     pub avx512_available: bool,
// //     pub neon_available: bool,
// //     pub enabled_operators: usize,
// //     pub simd_width: usize,
// // }

// // impl SimdEnhancementStats {
// //     pub fn is_simd_available(&self) -> bool {
// //         self.avx2_available || self.avx512_available || self.neon_available
// //     }
    
// //     pub fn best_simd_instruction_set(&self) -> &'static str {
// //         if self.avx512_available {
// //             "AVX-512"
// //         } else if self.avx2_available {
// //             "AVX2"
// //         } else if self.neon_available {
// //             "NEON"
// //         } else {
// //             "Scalar"
// //         }
// //     }
// // }

// // /// SIMD optimization levels
// // #[derive(Debug, Clone, Copy, PartialEq, Eq)]
// // pub enum SimdOptimizationLevel {
// //     None,       // No SIMD optimizations
// //     Minimal,    // Only basic SIMD optimizations
// //     Aggressive, // All available SIMD optimizations
// //     Auto,       // Automatic based on data characteristics
// // }

// // impl Default for SimdOptimizationLevel {
// //     fn default() -> Self {
// //         Self::Auto
// //     }
// // }

// // /// SIMD configuration for the engine
// // #[derive(Debug, Clone)]
// // pub struct SimdConfig {
// //     pub optimization_level: SimdOptimizationLevel,
// //     pub enabled_operators: HashSet<String>,
// //     pub min_data_size: usize, // Minimum data size to apply SIMD
// //     pub enable_profiling: bool,
// // }

// // impl Default for SimdConfig {
// //     fn default() -> Self {
// //         Self {
// //             optimization_level: SimdOptimizationLevel::Auto,
// //             enabled_operators: HashSet::from([
// //                 "FilterExec".to_string(),
// //                 "ProjectionExec".to_string(),
// //                 "HashAggregateExec".to_string(),
// //             ]),
// //             min_data_size: 1024, // 1KB minimum
// //             enable_profiling: false,
// //         }
// //     }
// // }

// // impl SimdConfig {
// //     pub fn should_optimize(&self, operator: &str, data_size: usize) -> bool {
// //         if !self.enabled_operators.contains(operator) {
// //             return false;
// //         }
        
// //         if data_size < self.min_data_size {
// //             return false;
// //         }
        
// //         match self.optimization_level {
// //             SimdOptimizationLevel::None => false,
// //             SimdOptimizationLevel::Minimal => {
// //                 matches!(operator, "FilterExec" | "ProjectionExec")
// //             }
// //             SimdOptimizationLevel::Aggressive | SimdOptimizationLevel::Auto => true,
// //         }
// //     }
// // }

// // /// SIMD enhancement manager
// // pub struct SimdEnhancementManager {
// //     registry: SimdOperatorRegistry,
// //     config: SimdConfig,
// // }

// // impl SimdEnhancementManager {
// //     pub fn new(config: SimdConfig) -> Self {
// //         let mut registry = SimdOperatorRegistry::new();
        
// //         // Apply configuration to registry
// //         for operator in &config.enabled_operators {
// //             registry.set_operator_enabled(operator, true);
// //         }
        
// //         Self {
// //             registry,
// //             config,
// //         }
// //     }
    
// //     pub fn enhance_execution_plan(
// //         &self,
// //         plan: Arc<dyn ExecutionPlan>,
// //     ) -> Result<Arc<dyn ExecutionPlan>> {
// //         self.registry.enhance_plan(plan)
// //     }
    
// //     pub fn get_stats(&self) -> SimdEnhancementStats {
// //         self.registry.get_stats()
// //     }
    
// //     pub fn update_config(&mut self, config: SimdConfig) {
// //         self.config = config;
        
// //         // Update registry based on new config
// //         // First disable all operators
// //         self.registry.enabled_operators.clear();
        
// //         // Then enable only the configured ones
// //         for operator in &self.config.enabled_operators {
// //             self.registry.set_operator_enabled(operator, true);
// //         }
// //     }
    
// //     pub fn config(&self) -> &SimdConfig {
// //         &self.config
// //     }
// // }

// // impl Default for SimdEnhancementManager {
// //     fn default() -> Self {
// //         Self::new(SimdConfig::default())
// //     }
// // }

// // use datafusion::physical_plan::ExecutionPlan;
// // use datafusion::physical_plan::filter::FilterExec;
// // use datafusion::physical_plan::projection::ProjectionExec;
// // use datafusion::error::Result;
// // use std::sync::Arc;

// // use crate::simd::dispatch::SimdRuntime;

// // /// SIMD-enhanced operator registry
// // pub struct SimdOperatorRegistry {
// //     enabled_operators: std::collections::HashSet<String>,
// //     simd_runtime: SimdRuntime,
// // }

// // impl SimdOperatorRegistry {
// //     pub fn new() -> Self {
// //         Self {
// //             enabled_operators: std::collections::HashSet::from([
// //                 "FilterExec".to_string(),
// //                 "ProjectionExec".to_string(),
// //             ]),
// //             simd_runtime: SimdRuntime::detect(),
// //         }
// //     }
    
// //     /// Recursively enhance an entire execution plan
// //     pub fn enhance_plan(&self, plan: Arc<dyn ExecutionPlan>) -> Result<Arc<dyn ExecutionPlan>> {
// //         // For now, just return the original plan
// //         // TODO: Implement actual enhancement logic
// //         Ok(plan)
// //     }
// // }

// // impl Default for SimdOperatorRegistry {
// //     fn default() -> Self {
// //         Self::new()
// //     }
// // }

// // /// SIMD configuration for the engine
// // #[derive(Debug, Clone)]
// // pub struct SimdConfig {
// //     pub optimization_level: SimdOptimizationLevel,
// //     pub enabled_operators: std::collections::HashSet<String>,
// //     pub min_data_size: usize,
// //     pub enable_profiling: bool,
// // }

// // impl Default for SimdConfig {
// //     fn default() -> Self {
// //         Self {
// //             optimization_level: SimdOptimizationLevel::Auto,
// //             enabled_operators: std::collections::HashSet::from([
// //                 "FilterExec".to_string(),
// //                 "ProjectionExec".to_string(),
// //             ]),
// //             min_data_size: 1024,
// //             enable_profiling: false,
// //         }
// //     }
// // }

// // /// SIMD optimization levels
// // #[derive(Debug, Clone, Copy, PartialEq, Eq)]
// // pub enum SimdOptimizationLevel {
// //     None,
// //     Minimal,
// //     Aggressive,
// //     Auto,
// // }

// // impl Default for SimdOptimizationLevel {
// //     fn default() -> Self {
// //         Self::Auto
// //     }
// // }

// // /// SIMD enhancement manager
// // pub struct SimdEnhancementManager {
// //     registry: SimdOperatorRegistry,
// //     config: SimdConfig,
// // }

// // impl SimdEnhancementManager {
// //     pub fn new(config: SimdConfig) -> Self {
// //         Self {
// //             registry: SimdOperatorRegistry::new(),
// //             config,
// //         }
// //     }
    
// //     pub fn enhance_execution_plan(
// //         &self,
// //         plan: Arc<dyn ExecutionPlan>,
// //     ) -> Result<Arc<dyn ExecutionPlan>> {
// //         self.registry.enhance_plan(plan)
// //     }
    
// //     pub fn get_stats(&self) -> SimdEnhancementStats {
// //         SimdEnhancementStats {
// //             avx2_available: self.registry.simd_runtime.avx2,
// //             avx512_available: self.registry.simd_runtime.avx512,
// //             neon_available: self.registry.simd_runtime.neon,
// //             enabled_operators: self.registry.enabled_operators.len(),
// //             simd_width: self.registry.simd_runtime.simd_width,
// //         }
// //     }
// // }

// // /// Statistics about SIMD enhancements
// // #[derive(Debug, Clone)]
// // pub struct SimdEnhancementStats {
// //     pub avx2_available: bool,
// //     pub avx512_available: bool,
// //     pub neon_available: bool,
// //     pub enabled_operators: usize,
// //     pub simd_width: usize,
// // }

// use datafusion::physical_plan::ExecutionPlan;
// use datafusion::error::Result;
// use std::sync::Arc;

// use crate::simd::dispatch::SimdRuntime;

// /// SIMD-enhanced operator registry
// pub struct SimdOperatorRegistry {
//     enabled_operators: std::collections::HashSet<String>,
//     simd_runtime: SimdRuntime,
// }

// impl SimdOperatorRegistry {
//     pub fn new() -> Self {
//         Self {
//             enabled_operators: std::collections::HashSet::from([
//                 "FilterExec".to_string(),
//                 "ProjectionExec".to_string(),
//             ]),
//             simd_runtime: SimdRuntime::detect(),
//         }
//     }
    
//     /// Recursively enhance an entire execution plan
//     pub fn enhance_plan(&self, plan: Arc<dyn ExecutionPlan>) -> Result<Arc<dyn ExecutionPlan>> {
//         // For now, just return the original plan
//         // TODO: Implement actual enhancement logic
//         Ok(plan)
//     }
// }

// impl Default for SimdOperatorRegistry {
//     fn default() -> Self {
//         Self::new()
//     }
// }

// /// SIMD configuration for the engine
// #[derive(Debug, Clone)]
// pub struct SimdConfig {
//     pub optimization_level: SimdOptimizationLevel,
//     pub enabled_operators: std::collections::HashSet<String>,
//     pub min_data_size: usize,
//     pub enable_profiling: bool,
// }

// impl Default for SimdConfig {
//     fn default() -> Self {
//         Self {
//             optimization_level: SimdOptimizationLevel::Auto,
//             enabled_operators: std::collections::HashSet::from([
//                 "FilterExec".to_string(),
//                 "ProjectionExec".to_string(),
//             ]),
//             min_data_size: 1024,
//             enable_profiling: false,
//         }
//     }
// }

// /// SIMD optimization levels
// #[derive(Debug, Clone, Copy, PartialEq, Eq)]
// pub enum SimdOptimizationLevel {
//     None,
//     Minimal,
//     Aggressive,
//     Auto,
// }

// impl Default for SimdOptimizationLevel {
//     fn default() -> Self {
//         Self::Auto
//     }
// }

// /// SIMD enhancement manager
// pub struct SimdEnhancementManager {
//     registry: SimdOperatorRegistry,
//     config: SimdConfig,
// }

// impl SimdEnhancementManager {
//     pub fn new(config: SimdConfig) -> Self {
//         Self {
//             registry: SimdOperatorRegistry::new(),
//             config,
//         }
//     }
    
//     pub fn enhance_execution_plan(
//         &self,
//         plan: Arc<dyn ExecutionPlan>,
//     ) -> Result<Arc<dyn ExecutionPlan>> {
//         self.registry.enhance_plan(plan)
//     }
    
//     pub fn get_stats(&self) -> SimdEnhancementStats {
//         SimdEnhancementStats {
//             avx2_available: self.registry.simd_runtime.avx2,
//             avx512_available: self.registry.simd_runtime.avx512,
//             neon_available: self.registry.simd_runtime.neon,
//             enabled_operators: self.registry.enabled_operators.len(),
//             simd_width: self.registry.simd_runtime.simd_width,
//         }
//     }
// }

// /// Statistics about SIMD enhancements
// #[derive(Debug, Clone)]
// pub struct SimdEnhancementStats {
//     pub avx2_available: bool,
//     pub avx512_available: bool,
//     pub neon_available: bool,
//     pub enabled_operators: usize,
//     pub simd_width: usize,
// }