// use std::arch::x86_64::*;
// // use std::mem;

// #[cfg(target_arch = "x86_64")]
// pub mod avx2 {
//     use super::*;
    
//     // 256-bit SIMD for f64 (4 elements per vector)
//     pub unsafe fn load_f64x4_unaligned(ptr: *const f64) -> __m256d {
//         _mm256_loadu_pd(ptr)
//     }
    
//     pub unsafe fn store_f64x4_unaligned(ptr: *mut f64, a: __m256d) {
//         _mm256_storeu_pd(ptr, a)
//     }
    
//     pub unsafe fn add_f64x4(a: __m256d, b: __m256d) -> __m256d {
//         _mm256_add_pd(a, b)
//     }
    
//     pub unsafe fn sub_f64x4(a: __m256d, b: __m256d) -> __m256d {
//         _mm256_sub_pd(a, b)
//     }
    
//     pub unsafe fn mul_f64x4(a: __m256d, b: __m256d) -> __m256d {
//         _mm256_mul_pd(a, b)
//     }
    
//     pub unsafe fn div_f64x4(a: __m256d, b: __m256d) -> __m256d {
//         _mm256_div_pd(a, b)
//     }
    
//     // Comparisons returning mask
//     pub unsafe fn cmp_gt_f64x4(a: __m256d, b: __m256d) -> __m256d {
//         _mm256_cmp_pd(a, b, _CMP_GT_OS)
//     }
    
//     pub unsafe fn cmp_lt_f64x4(a: __m256d, b: __m256d) -> __m256d {
//         _mm256_cmp_pd(a, b, _CMP_LT_OS)
//     }
    
//     pub unsafe fn cmp_eq_f64x4(a: __m256d, b: __m256d) -> __m256d {
//         _mm256_cmp_pd(a, b, _CMP_EQ_OS)
//     }
    
//     pub unsafe fn cmp_neq_f64x4(a: __m256d, b: __m256d) -> __m256d {
//         _mm256_cmp_pd(a, b, _CMP_NEQ_OS)
//     }
    
//     // Bitwise operations for mask manipulation
//     pub unsafe fn and_m256d(a: __m256d, b: __m256d) -> __m256d {
//         _mm256_and_pd(a, b)
//     }
    
//     pub unsafe fn or_m256d(a: __m256d, b: __m256d) -> __m256d {
//         _mm256_or_pd(a, b)
//     }
    
//     pub unsafe fn xor_m256d(a: __m256d, b: __m256d) -> __m256d {
//         _mm256_xor_pd(a, b)
//     }
    
//     // Convert mask to bitmask
//     pub unsafe fn movemask_pd(a: __m256d) -> i32 {
//         _mm256_movemask_pd(a)
//     }
    
//     // Set all elements to value
//     pub unsafe fn set1_f64x4(value: f64) -> __m256d {
//         _mm256_set1_pd(value)
//     }
    
//     // Zero vector
//     pub unsafe fn zero_f64x4() -> __m256d {
//         _mm256_setzero_pd()
//     }
// }

// #[cfg(target_arch = "x86_64")]
// pub mod avx512 {
//     use super::*;
    
//     // 512-bit SIMD for f64 (8 elements per vector)
//     pub unsafe fn load_f64x8_unaligned(ptr: *const f64) -> __m512d {
//         _mm512_loadu_pd(ptr)
//     }
    
//     pub unsafe fn cmp_gt_f64x8_mask(a: __m512d, b: __m512d) -> __mmask8 {
//         _mm512_cmp_pd_mask(a, b, _CMP_GT_OS)
//     }
    
//     pub unsafe fn cmp_lt_f64x8_mask(a: __m512d, b: __m512d) -> __mmask8 {
//         _mm512_cmp_pd_mask(a, b, _CMP_LT_OS)
//     }
    
//     pub unsafe fn cmp_eq_f64x8_mask(a: __m512d, b: __m512d) -> __mmask8 {
//         _mm512_cmp_pd_mask(a, b, _CMP_EQ_OS)
//     }
// }

// // ARM NEON support
// #[cfg(target_arch = "aarch64")]
// pub mod neon {
//     use std::arch::aarch64::*;
    
//     pub unsafe fn add_f64x2(a: float64x2_t, b: float64x2_t) -> float64x2_t {
//         vaddq_f64(a, b)
//     }
    
//     pub unsafe fn cmp_gt_f64x2(a: float64x2_t, b: float64x2_t) -> uint64x2_t {
//         vcgtq_f64(a, b)
//     }
// }

// /// SIMD capabilities detection
// #[derive(Debug, Clone, Copy)]
// pub struct SimdCapabilities {
//     pub avx2: bool,
//     pub avx512: bool,
//     pub neon: bool,
//     pub sse4_2: bool,
// }

// impl SimdCapabilities {
//     pub fn detect() -> Self {
//         #[cfg(target_arch = "x86_64")]
//         {
//             Self {
//                 avx2: is_x86_feature_detected!("avx2"),
//                 avx512: is_x86_feature_detected!("avx512f"),
//                 neon: false,
//                 sse4_2: is_x86_feature_detected!("sse4.2"),
//             }
//         }
//         #[cfg(target_arch = "aarch64")]
//         {
//             Self {
//                 avx2: false,
//                 avx512: false,
//                 neon: true, // ARM NEON is standard on aarch64
//                 sse4_2: false,
//             }
//         }
//         #[cfg(not(any(target_arch = "x86_64", target_arch = "aarch64")))]
//         {
//             Self {
//                 avx2: false,
//                 avx512: false,
//                 neon: false,
//                 sse4_2: false,
//             }
//         }
//     }
    
//     pub fn best_simd_width(&self) -> usize {
//         if self.avx512 { 8 }  // 512-bit = 8 f64
//         else if self.avx2 { 4 } // 256-bit = 4 f64
//         else if self.neon { 2 } // 128-bit = 2 f64
//         else { 1 } // Scalar fallback
//     }
    
//     pub fn is_any_simd_available(&self) -> bool {
//         self.avx2 || self.avx512 || self.neon || self.sse4_2
//     }
    
//     pub fn get_available_instruction_sets(&self) -> Vec<&'static str> {
//         let mut sets = Vec::new();
        
//         if self.avx512 {
//             sets.push("AVX-512");
//         }
//         if self.avx2 {
//             sets.push("AVX2");
//         }
//         if self.neon {
//             sets.push("NEON");
//         }
//         if self.sse4_2 {
//             sets.push("SSE4.2");
//         }
//         if sets.is_empty() {
//             sets.push("Scalar");
//         }
        
//         sets
//     }
// }

// impl Default for SimdCapabilities {
//     fn default() -> Self {
//         Self::detect()
//     }
// }