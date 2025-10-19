// use std::sync::atomic::{AtomicBool, Ordering};

// static AVX2_DETECTED: AtomicBool = AtomicBool::new(false);
// static AVX512_DETECTED: AtomicBool = AtomicBool::new(false);
// static NEON_DETECTED: AtomicBool = AtomicBool::new(false);

// /// SIMD runtime environment
// #[derive(Clone, Debug)]
// pub struct SimdRuntime {
//     pub avx2: bool,
//     pub avx512: bool,
//     pub neon: bool,
//     pub sse4_2: bool,
//     pub simd_width: usize,
// }

// impl SimdRuntime {
//     pub fn detect() -> Self {
//         let caps = crate::simd::primitives::SimdCapabilities::detect();
        
//         AVX2_DETECTED.store(caps.avx2, Ordering::Relaxed);
//         AVX512_DETECTED.store(caps.avx512, Ordering::Relaxed);
//         NEON_DETECTED.store(caps.neon, Ordering::Relaxed);
        
//         let simd_width = caps.best_simd_width();
        
//         Self {
//             avx2: caps.avx2,
//             avx512: caps.avx512,
//             neon: caps.neon,
//             sse4_2: caps.sse4_2,
//             simd_width,
//         }
//     }
    
//     pub fn best_simd_width(&self) -> usize {
//         self.simd_width
//     }
// }


// // use std::sync::atomic::{AtomicBool, Ordering};
// // use std::collections::HashMap;
// // use std::arch::x86_64::*;

// // static AVX2_DETECTED: AtomicBool = AtomicBool::new(false);
// // static AVX512_DETECTED: AtomicBool = AtomicBool::new(false);
// // static NEON_DETECTED: AtomicBool = AtomicBool::new(false);

// // /// SIMD runtime environment
// // #[derive(Clone, Debug)]
// // pub struct SimdRuntime {
// //     pub avx2: bool,
// //     pub avx512: bool,
// //     pub neon: bool,
// //     pub sse4_2: bool,
// //     pub simd_width: usize,
// // }

// // // impl SimdRuntime {
// // //     pub fn detect() -> Self {
// // //         let caps = crate::simd::primitives::SimdCapabilities::detect();
        
// // //         AVX2_DETECTED.store(caps.avx2, Ordering::Relaxed);
// // //         AVX512_DETECTED.store(caps.avx512, Ordering::Relaxed);
// // //         NEON_DETECTED.store(caps.neon, Ordering::Relaxed);
        
// // //         let simd_width = caps.best_simd_width();
        
// // //         Self {
// // //             avx2: caps.avx2,
// // //             avx512: caps.avx512,
// // //             neon: caps.neon,
// // //             sse4_2: caps.sse4_2,
// // //             simd_width,
// // //         }
// // //     }
    
// // //     pub fn best_simd_width(&self) -> usize {
// // //         self.simd_width
// // //     }
    
// // //     pub fn is_avx2_available() -> bool {
// // //         AVX2_DETECTED.load(Ordering::Relaxed)
// // //     }
    
// // //     pub fn is_avx512_available() -> bool {
// // //         AVX512_DETECTED.load(Ordering::Relaxed)
// // //     }
    
// // //     pub fn is_neon_available() -> bool {
// // //         NEON_DETECTED.load(Ordering::Relaxed)
// // //     }
    
// // //     /// Get recommended SIMD strategy for data type
// // //     pub fn recommended_strategy(&self, data_type: &arrow::datatypes::DataType) -> SimdStrategy {
// // //         match data_type {
// // //             arrow::datatypes::DataType::Float64 | arrow::datatypes::DataType::Float32 => {
// // //                 if self.avx512 {
// // //                     SimdStrategy::Avx512
// // //                 } else if self.avx2 {
// // //                     SimdStrategy::Avx2
// // //                 } else if self.neon {
// // //                     SimdStrategy::Neon
// // //                 } else {
// // //                     SimdStrategy::Scalar
// // //                 }
// // //             }
// // //             arrow::datatypes::DataType::Int64 | arrow::datatypes::DataType::Int32 => {
// // //                 if self.avx2 {
// // //                     SimdStrategy::Avx2
// // //                 } else {
// // //                     SimdStrategy::Scalar
// // //                 }
// // //             }
// // //             _ => SimdStrategy::Scalar,
// // //         }
// // //     }
// // // }

// // // /// SIMD optimization strategies
// // // #[derive(Debug, Clone, Copy, PartialEq, Eq)]
// // // pub enum SimdStrategy {
// // //     Avx512,
// // //     Avx2,
// // //     Neon,
// // //     Sse42,
// // //     Scalar,
// // // }

// // // impl SimdStrategy {
// // //     pub fn simd_width(&self) -> usize {
// // //         match self {
// // //             SimdStrategy::Avx512 => 8,  // 512-bit for f64
// // //             SimdStrategy::Avx2 => 4,    // 256-bit for f64
// // //             SimdStrategy::Neon => 2,    // 128-bit for f64
// // //             SimdStrategy::Sse42 => 2,   // 128-bit for f64
// // //             SimdStrategy::Scalar => 1,
// // //         }
// // //     }
    
// // //     pub fn is_available(&self) -> bool {
// // //         match self {
// // //             SimdStrategy::Avx512 => SimdRuntime::is_avx512_available(),
// // //             SimdStrategy::Avx2 => SimdRuntime::is_avx2_available(),
// // //             SimdStrategy::Neon => SimdRuntime::is_neon_available(),
// // //             SimdStrategy::Sse42 => true, // SSE4.2 is baseline for x86_64
// // //             SimdStrategy::Scalar => true,
// // //         }
// // //     }
// // // }

// // // /// SIMD kernel trait for different operations
// // // pub trait SimdKernel: Send + Sync {
// // //     fn name(&self) -> &str;
// // //     fn strategy(&self) -> SimdStrategy;
// // //     fn supported_types(&self) -> Vec<arrow::datatypes::DataType>;
// // //     fn is_available(&self) -> bool;
// // // }

// // // /// AVX2 kernel implementation
// // // pub struct Avx2Kernel {
// // //     strategy: SimdStrategy,
// // // }

// // // impl Avx2Kernel {
// // //     pub fn new() -> Self {
// // //         Self {
// // //             strategy: SimdStrategy::Avx2,
// // //         }
// // //     }
// // // }

// // // impl SimdKernel for Avx2Kernel {
// // //     fn name(&self) -> &str {
// // //         "AVX2"
// // //     }
    
// // //     fn strategy(&self) -> SimdStrategy {
// // //         self.strategy
// // //     }
    
// // //     fn supported_types(&self) -> Vec<arrow::datatypes::DataType> {
// // //         vec![
// // //             arrow::datatypes::DataType::Float64,
// // //             arrow::datatypes::DataType::Float32,
// // //             arrow::datatypes::DataType::Int64,
// // //             arrow::datatypes::DataType::Int32,
// // //         ]
// // //     }
    
// // //     fn is_available(&self) -> bool {
// // //         SimdRuntime::is_avx2_available()
// // //     }
// // // }

// // // impl Default for Avx2Kernel {
// // //     fn default() -> Self {
// // //         Self::new()
// // //     }
// // // }

// // // /// AVX512 kernel implementation
// // // pub struct Avx512Kernel {
// // //     strategy: SimdStrategy,
// // // }

// // // impl Avx512Kernel {
// // //     pub fn new() -> Self {
// // //         Self {
// // //             strategy: SimdStrategy::Avx512,
// // //         }
// // //     }
// // // }

// // // impl SimdKernel for Avx512Kernel {
// // //     fn name(&self) -> &str {
// // //         "AVX512"
// // //     }
    
// // //     fn strategy(&self) -> SimdStrategy {
// // //         self.strategy
// // //     }
    
// // //     fn supported_types(&self) -> Vec<arrow::datatypes::DataType> {
// // //         vec![
// // //             arrow::datatypes::DataType::Float64,
// // //             arrow::datatypes::DataType::Float32,
// // //         ]
// // //     }
    
// // //     fn is_available(&self) -> bool {
// // //         SimdRuntime::is_avx512_available()
// // //     }
// // // }

// // // impl Default for Avx512Kernel {
// // //     fn default() -> Self {
// // //         Self::new()
// // //     }
// // // }

// // // /// Scalar fallback kernel
// // // pub struct ScalarKernel;

// // // impl SimdKernel for ScalarKernel {
// // //     fn name(&self) -> &str {
// // //         "Scalar"
// // //     }
    
// // //     fn strategy(&self) -> SimdStrategy {
// // //         SimdStrategy::Scalar
// // //     }
    
// // //     fn supported_types(&self) -> Vec<arrow::datatypes::DataType> {
// // //         vec![] // Supports all types
// // //     }
    
// // //     fn is_available(&self) -> bool {
// // //         true
// // //     }
// // // }

// // // impl Default for ScalarKernel {
// // //     fn default() -> Self {
// // //         Self
// // //     }
// // // }

// // // /// Kernel registry for managing SIMD implementations
// // // pub struct KernelRegistry {
// // //     kernels: HashMap<String, Box<dyn SimdKernel>>,
// // // }

// // // impl KernelRegistry {
// // //     pub fn new() -> Self {
// // //         let mut registry = Self {
// // //             kernels: HashMap::new(),
// // //         };
        
// // //         // Register available kernels
// // //         registry.register(Box::new(Avx512Kernel::new()));
// // //         registry.register(Box::new(Avx2Kernel::new()));
// // //         registry.register(Box::new(ScalarKernel));
        
// // //         registry
// // //     }
    
// // //     pub fn register(&mut self, kernel: Box<dyn SimdKernel>) {
// // //         self.kernels.insert(kernel.name().to_string(), kernel);
// // //     }
    
// // //     pub fn get_optimal_kernel(&self, data_type: &arrow::datatypes::DataType) -> Option<&dyn SimdKernel> {
// // //         // Try to find the most advanced available kernel for this data type
// // //         let strategies = [
// // //             SimdStrategy::Avx512,
// // //             SimdStrategy::Avx2,
// // //             SimdStrategy::Neon,
// // //             SimdStrategy::Sse42,
// // //             SimdStrategy::Scalar,
// // //         ];
        
// // //         for strategy in strategies {
// // //             if let Some(kernel) = self.kernels.values().find(|k| {
// // //                 k.strategy() == strategy && 
// // //                 k.is_available() && 
// // //                 (k.supported_types().is_empty() || k.supported_types().contains(data_type))
// // //             }) {
// // //                 return Some(kernel.as_ref());
// // //             }
// // //         }
        
// // //         None
// // //     }
// // // }

// // // impl Default for KernelRegistry {
// // //     fn default() -> Self {
// // //         Self::new()
// // //     }
// // // }

// // // // Add missing implementations for Clone
// // // impl Clone for SimdRuntime {
// // //     fn clone(&self) -> Self {
// // //         Self {
// // //             avx2: self.avx2,
// // //             avx512: self.avx512,
// // //             neon: self.neon,
// // //             sse4_2: self.sse4_2,
// // //             simd_width: self.simd_width,
// // //         }
// // //     }
// // // }