// // use std::sync::Arc;
// // use std::collections::HashSet;
// // use crate::{Result, datatypes::SchemaRef};
// // use crate::expressions::{PhysicalExpr, ColumnarValue, ScalarValue};
// // use crate::operators::VectorizedPhysicalExpr;
// // use arrow::{datatypes::DataType, record_batch::RecordBatch, array::*};
// // use arrow::compute::kernels::{cmp, boolean};

// // #[derive(Debug, Clone)]
// // pub struct InExpr {
// //     expr: Arc<dyn PhysicalExpr>,
// //     values: Vec<ScalarValue>,
// //     // Precomputed optimizations
// //     int32_set: Option<HashSet<i32>>,
// //     int64_set: Option<HashSet<i64>>,
// //     string_set: Option<HashSet<String>>,
// //     // Float64 optimization: sorted array for binary search
// //     float64_sorted: Vec<f64>,
// //     // Track if any value is NULL for SQL semantics
// //     has_null: bool,
// //     // Configurable epsilon for Float64 comparisons
// //     float_epsilon: f64,
// // }

// // impl InExpr {
// //     pub fn new(expr: Arc<dyn PhysicalExpr>, values: Vec<ScalarValue>) -> Self {
// //         Self::new_with_epsilon(expr, values, 1e-12)
// //     }

// //     pub fn new_with_epsilon(expr: Arc<dyn PhysicalExpr>, values: Vec<ScalarValue>, float_epsilon: f64) -> Self {
// //         // Precompute optimizations during construction
// //         let (int32_set, int64_set, string_set, float64_sorted, has_null) = 
// //             Self::precompute_optimizations(&values);
        
// //         Self { 
// //             expr, 
// //             values,
// //             int32_set,
// //             int64_set,
// //             string_set,
// //             float64_sorted,
// //             has_null,
// //             float_epsilon,
// //         }
// //     }

// //     /// Precompute all optimizations upfront
// //     fn precompute_optimizations(values: &[ScalarValue]) -> (
// //         Option<HashSet<i32>>, 
// //         Option<HashSet<i64>>, 
// //         Option<HashSet<String>>,
// //         Vec<f64>, // Sorted Float64 values for binary search
// //         bool      // Track if any value is NULL
// //     ) {
// //         let mut int32_set = HashSet::new();
// //         let mut int64_set = HashSet::new();
// //         let mut string_set = HashSet::new();
// //         let mut float64_values = Vec::new();
// //         let mut has_null = false;

// //         for value in values {
// //             match value {
// //                 ScalarValue::Int32(Some(v)) => { int32_set.insert(*v); }
// //                 ScalarValue::Int64(Some(v)) => { int64_set.insert(*v); }
// //                 ScalarValue::Utf8(Some(v)) => { string_set.insert(v.clone()); }
// //                 ScalarValue::Float64(Some(v)) => { float64_values.push(*v); }
// //                 ScalarValue::Int32(None) | ScalarValue::Int64(None) | 
// //                 ScalarValue::Float64(None) | ScalarValue::Utf8(None) | 
// //                 ScalarValue::Boolean(None) => {
// //                     has_null = true; // SQL: NULL IN (...) -> NULL
// //                 }
// //                 _ => {} // Other types
// //             }
// //         }

// //         // Sort Float64 values for binary search (O(log n) lookups)
// //         float64_values.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));

// //         (
// //             if int32_set.is_empty() { None } else { Some(int32_set) },
// //             if int64_set.is_empty() { None } else { Some(int64_set) },
// //             if string_set.is_empty() { None } else { Some(string_set) },
// //             float64_values,
// //             has_null,
// //         )
// //     }

// //     /// Check if ScalarValue is NULL (correct method)
// //     fn is_scalar_null(value: &ScalarValue) -> bool {
// //         match value {
// //             ScalarValue::Int32(None) => true,
// //             ScalarValue::Int64(None) => true,
// //             ScalarValue::Float32(None) => true,
// //             ScalarValue::Float64(None) => true,
// //             ScalarValue::Utf8(None) => true,
// //             ScalarValue::Boolean(None) => true,
// //             _ => false,
// //         }
// //     }

// //     /// Check if value is in the list with proper SQL NULL semantics
// //     fn contains_value_sql(&self, value: &ScalarValue) -> Option<bool> {
// //         // SQL semantics: if value is NULL, result is NULL
// //         if Self::is_scalar_null(value) {
// //             return None;
// //         }

// //         // SQL semantics: if list contains NULL and value not found, result is NULL
// //         let mut found = false;
// //         for list_value in &self.values {
// //             if Self::is_scalar_null(list_value) {
// //                 // Found NULL in the list
// //                 if !found {
// //                     // Value not found yet, result might be NULL
// //                     continue;
// //                 }
// //             } else if list_value == value {
// //                 found = true;
// //                 break;
// //             }
// //         }

// //         // SQL semantics:
// //         // - If found: true
// //         // - If not found but list has NULL: NULL  
// //         // - If not found and no NULL in list: false
// //         if found {
// //             Some(true)
// //         } else if self.has_null {
// //             None
// //         } else {
// //             Some(false)
// //         }
// //     }

// //     /// Get the float epsilon value for configurable precision
// //     pub fn float_epsilon(&self) -> f64 {
// //         self.float_epsilon
// //     }

// //     /// Set a new float epsilon value
// //     pub fn set_float_epsilon(&mut self, epsilon: f64) {
// //         self.float_epsilon = epsilon;
// //     }
// // }

// // #[derive(Debug, Clone)]
// // pub struct NotInExpr {
// //     expr: Arc<dyn PhysicalExpr>,
// //     values: Vec<ScalarValue>,
// //     int32_set: Option<HashSet<i32>>,
// //     int64_set: Option<HashSet<i64>>,
// //     string_set: Option<HashSet<String>>,
// //     float64_sorted: Vec<f64>,
// //     has_null: bool,
// //     float_epsilon: f64,
// // }

// // impl NotInExpr {
// //     pub fn new(expr: Arc<dyn PhysicalExpr>, values: Vec<ScalarValue>) -> Self {
// //         Self::new_with_epsilon(expr, values, 1e-12)
// //     }

// //     pub fn new_with_epsilon(expr: Arc<dyn PhysicalExpr>, values: Vec<ScalarValue>, float_epsilon: f64) -> Self {
// //         let (int32_set, int64_set, string_set, float64_sorted, has_null) = 
// //             InExpr::precompute_optimizations(&values);
        
// //         Self { 
// //             expr, 
// //             values,
// //             int32_set,
// //             int64_set,
// //             string_set,
// //             float64_sorted,
// //             has_null,
// //             float_epsilon,
// //         }
// //     }

// //     /// Check if value is NOT in the list with proper SQL NULL semantics
// //     fn not_contains_value_sql(&self, value: &ScalarValue) -> Option<bool> {
// //         // SQL semantics: if value is NULL, result is NULL
// //         if InExpr::is_scalar_null(value) {
// //             return None;
// //         }

// //         // SQL semantics: if list contains NULL and value not found, result is NULL
// //         let mut found = false;
// //         for list_value in &self.values {
// //             if InExpr::is_scalar_null(list_value) {
// //                 // Found NULL in the list
// //                 if !found {
// //                     // Value not found yet, result might be NULL
// //                     continue;
// //                 }
// //             } else if list_value == value {
// //                 found = true;
// //                 break;
// //             }
// //         }

// //         // SQL semantics:
// //         // - If found: false
// //         // - If not found but list has NULL: NULL
// //         // - If not found and no NULL in list: true
// //         if found {
// //             Some(false)
// //         } else if self.has_null {
// //             None
// //         } else {
// //             Some(true)
// //         }
// //     }

// //     /// Get the float epsilon value for configurable precision
// //     pub fn float_epsilon(&self) -> f64 {
// //         self.float_epsilon
// //     }

// //     /// Set a new float epsilon value
// //     pub fn set_float_epsilon(&mut self, epsilon: f64) {
// //         self.float_epsilon = epsilon;
// //     }
// // }

// // // ==================== HIGH-PERFORMANCE HELPER FUNCTIONS ====================

// // /// Generic IN evaluation with optimized code paths and SQL semantics
// // fn eval_in_array(
// //     array: &ArrayRef,
// //     values: &[ScalarValue],
// //     int32_set: &Option<HashSet<i32>>,
// //     int64_set: &Option<HashSet<i64>>,
// //     string_set: &Option<HashSet<String>>,
// //     float64_sorted: &[f64],
// //     has_null: bool,
// //     invert: bool,
// //     float_epsilon: f64,
// // ) -> Result<BooleanArray> {
// //     let len = array.len();
    
// //     // Handle empty list
// //     if values.is_empty() {
// //         return Ok(BooleanArray::from(vec![invert; len]));
// //     }

// //     // Handle single value with Arrow kernels (fastest path)
// //     if values.len() == 1 && !has_null {
// //         return eval_single_value(array, &values[0], invert);
// //     }

// //     // For small sets, use linear search which can be faster than hash lookups
// //     if values.len() < 16 {
// //         return eval_small_set_linear(array, values, has_null, invert, float_epsilon);
// //     }

// //     // Multi-value with type-specific optimizations and SQL semantics
// //     eval_multi_value_optimized(array, int32_set, int64_set, string_set, float64_sorted, has_null, invert, float_epsilon)
// // }

// // /// Single value comparison using Arrow kernels
// // fn eval_single_value(
// //     array: &ArrayRef,
// //     value: &ScalarValue,
// //     invert: bool,
// // ) -> Result<BooleanArray> {
// //     let compare_array = scalar_to_array_of_type(value, array.data_type(), array.len())?;
// //     let eq_result = cmp::eq(array, &compare_array)?;
    
// //     if invert {
// //         boolean::not(&eq_result).map_err(|e| crate::error::VelocityError::ArrowError(e))
// //     } else {
// //         Ok(eq_result)
// //     }
// // }

// // /// Linear search for small value sets (often faster for sets < 16 elements)
// // fn eval_small_set_linear(
// //     array: &ArrayRef,
// //     values: &[ScalarValue],
// //     has_null: bool,
// //     invert: bool,
// //     float_epsilon: f64,
// // ) -> Result<BooleanArray> {
// //     let mut builder = BooleanBuilder::new();
    
// //     for i in 0..array.len() {
// //         if array.is_null(i) {
// //             builder.append_null();
// //         } else {
// //             let scalar_value = arrow_array_to_scalar(array, i)?;
// //             let mut found = false;
            
// //             // Linear search through values
// //             for value in values {
// //                 if InExpr::is_scalar_null(value) {
// //                     continue; // Skip NULL values in search
// //                 }
                
// //                 if scalar_values_equal(&scalar_value, value, float_epsilon) {
// //                     found = true;
// //                     break;
// //                 }
// //             }
            
// //             let result = if has_null && !found {
// //                 None
// //             } else {
// //                 Some(if invert { !found } else { found })
// //             };
            
// //             builder.append_option(result);
// //         }
// //     }
    
// //     Ok(builder.finish())
// // }

// // /// Compare scalar values with epsilon support for floats
// // fn scalar_values_equal(a: &ScalarValue, b: &ScalarValue, epsilon: f64) -> bool {
// //     match (a, b) {
// //         (ScalarValue::Float64(Some(a_val)), ScalarValue::Float64(Some(b_val))) => {
// //             (a_val - b_val).abs() < epsilon
// //         }
// //         (ScalarValue::Float32(Some(a_val)), ScalarValue::Float32(Some(b_val))) => {
// //             (a_val - b_val).abs() < epsilon as f32
// //         }
// //         _ => a == b,
// //     }
// // }

// // /// Updated multi-value evaluation with complete SIMD support
// // fn eval_multi_value_optimized(
// //     array: &ArrayRef,
// //     int32_set: &Option<HashSet<i32>>,
// //     int64_set: &Option<HashSet<i64>>,
// //     string_set: &Option<HashSet<String>>,
// //     float64_sorted: &[f64],
// //     has_null: bool,
// //     invert: bool,
// //     float_epsilon: f64,
// // ) -> Result<BooleanArray> {
// //     match array.data_type() {
// //         DataType::Int32 => {
// //             if let Some(set) = int32_set {
// //                 // Enhanced SIMD with batch optimization
// //                 eval_simd_or_hash_int32(array, set, has_null, invert)
// //             } else {
// //                 eval_fallback_with_semantics(array, has_null, invert)
// //             }
// //         }
// //         DataType::Int64 => {
// //             if let Some(set) = int64_set {
// //                 eval_simd_or_hash_int64(array, set, has_null, invert)
// //             } else {
// //                 eval_fallback_with_semantics(array, has_null, invert)
// //             }
// //         }
// //         DataType::Float32 => {
// //             // Convert ScalarValue to f32 array for SIMD
// //             let float32_values: Vec<f32> = float64_sorted.iter().map(|&v| v as f32).collect();
// //             eval_float32_optimized(array, &float32_values, has_null, invert, float_epsilon as f32)
// //         }
// //         DataType::Float64 => {
// //             // Enhanced Float64 with SIMD support
// //             eval_float64_optimized(array, float64_sorted, has_null, invert, float_epsilon)
// //         }
// //         DataType::Utf8 => {
// //             if let Some(set) = string_set {
// //                 eval_hash_based_string(array, set, has_null, invert)
// //             } else {
// //                 eval_fallback_with_semantics(array, has_null, invert)
// //             }
// //         }
// //         _ => eval_fallback_with_semantics(array, has_null, invert),
// //     }
// // }

// // // ==================== OPTIMIZED TYPE-SPECIFIC IMPLEMENTATIONS ====================

// // /// Enhanced SIMD or hash-based lookup for Int32 with batch optimization
// // fn eval_simd_or_hash_int32(
// //     array: &ArrayRef,
// //     hash_set: &HashSet<i32>,
// //     has_null: bool,
// //     invert: bool,
// // ) -> Result<BooleanArray> {
// //     let array = array.as_any().downcast_ref::<Int32Array>().unwrap();
    
// //     // Only use SIMD for sufficiently large sets and arrays
// //     if should_use_simd(hash_set.len()) && should_use_batch_simd(array.len()) {
// //         #[cfg(target_feature = "avx2")]
// //         {
// //             let values_vec: Vec<i32> = hash_set.iter().cloned().collect();
// //             if let Ok(result) = batch_simd_in_int32(array, &values_vec, has_null, invert) {
// //                 return Ok(result);
// //             }
// //             // Fall through to per-element SIMD if batch fails
// //         }
// //     }
    
// //     // Use per-element SIMD for medium-sized arrays
// //     if should_use_simd(hash_set.len()) {
// //         #[cfg(target_feature = "avx2")]
// //         {
// //             let values_vec: Vec<i32> = hash_set.iter().cloned().collect();
// //             if let Ok(result) = simd_in_int32(array, &values_vec, has_null, invert) {
// //                 return Ok(result);
// //             }
// //         }
// //     }
    
// //     // Hash-based fallback
// //     eval_hash_based_int32(array, hash_set, has_null, invert)
// // }

// // /// Enhanced Float64 evaluation with SIMD support
// // fn eval_float64_optimized(
// //     array: &ArrayRef,
// //     sorted_values: &[f64],
// //     has_null: bool,
// //     invert: bool,
// //     epsilon: f64,
// // ) -> Result<BooleanArray> {
// //     let array = array.as_any().downcast_ref::<Float64Array>().unwrap();
    
// //     // Use SIMD for large value sets, binary search for smaller sets
// //     if should_use_simd(sorted_values.len()) {
// //         #[cfg(target_feature = "avx2")]
// //         {
// //             if let Ok(result) = simd_in_float64(array, sorted_values, has_null, invert, epsilon) {
// //                 return Ok(result);
// //             }
// //         }
// //     }
    
// //     // Binary search fallback
// //     eval_float64_binary_search(array, sorted_values, has_null, invert, epsilon)
// // }

// // /// Enhanced Float32 evaluation with SIMD support
// // fn eval_float32_optimized(
// //     array: &ArrayRef,
// //     values: &[f32],
// //     has_null: bool,
// //     invert: bool,
// //     epsilon: f32,
// // ) -> Result<BooleanArray> {
// //     let array = array.as_any().downcast_ref::<Float32Array>().unwrap();
    
// //     if should_use_simd(values.len()) {
// //         #[cfg(target_feature = "avx2")]
// //         {
// //             if let Ok(result) = simd_in_float32(array, values, has_null, invert, epsilon) {
// //                 return Ok(result);
// //             }
// //         }
// //     }
    
// //     // Linear search with epsilon for Float32
// //     let mut builder = BooleanBuilder::new();
// //     for i in 0..array.len() {
// //         if array.is_null(i) {
// //             builder.append_null();
// //         } else {
// //             let val = array.value(i);
// //             let mut found = false;
            
// //             for &search_val in values {
// //                 if (val - search_val).abs() < epsilon {
// //                     found = true;
// //                     break;
// //                 }
// //             }
            
// //             let result = if has_null && !found {
// //                 None
// //             } else {
// //                 Some(if invert { !found } else { found })
// //             };
            
// //             builder.append_option(result);
// //         }
// //     }
    
// //     Ok(builder.finish())
// // }

// // /// Hash-based lookup for Int32
// // fn eval_hash_based_int32(
// //     array: &Int32Array,
// //     hash_set: &HashSet<i32>,
// //     has_null: bool,
// //     invert: bool,
// // ) -> Result<BooleanArray> {
// //     let mut builder = BooleanBuilder::new();
    
// //     for i in 0..array.len() {
// //         if array.is_null(i) {
// //             // SQL: NULL IN (...) -> NULL
// //             builder.append_null();
// //         } else {
// //             let val = array.value(i);
// //             let found = hash_set.contains(&val);
            
// //             // SQL semantics with NULL handling
// //             let result = if has_null && !found {
// //                 None // NULL IN (...) when not found but list has NULL
// //             } else {
// //                 Some(if invert { !found } else { found })
// //             };
            
// //             builder.append_option(result);
// //         }
// //     }
    
// //     Ok(builder.finish())
// // }

// // /// SIMD or hash-based lookup for Int64
// // fn eval_simd_or_hash_int64(
// //     array: &ArrayRef,
// //     hash_set: &HashSet<i64>,
// //     has_null: bool,
// //     invert: bool,
// // ) -> Result<BooleanArray> {
// //     let array = array.as_any().downcast_ref::<Int64Array>().unwrap();
    
// //     // Only use SIMD for sufficiently large sets
// //     if should_use_simd(hash_set.len()) {
// //         #[cfg(target_feature = "avx2")]
// //         {
// //             let values_vec: Vec<i64> = hash_set.iter().cloned().collect();
// //             if let Ok(result) = simd_in_int64(array, &values_vec, has_null, invert) {
// //                 return Ok(result);
// //             }
// //             // Fall through to hash-based if SIMD fails
// //         }
// //     }
    
// //     // Hash-based implementation
// //     eval_hash_based_int64(array, hash_set, has_null, invert)
// // }

// // /// Hash-based lookup for Int64
// // fn eval_hash_based_int64(
// //     array: &Int64Array,
// //     hash_set: &HashSet<i64>,
// //     has_null: bool,
// //     invert: bool,
// // ) -> Result<BooleanArray> {
// //     let mut builder = BooleanBuilder::new();
    
// //     for i in 0..array.len() {
// //         if array.is_null(i) {
// //             builder.append_null();
// //         } else {
// //             let val = array.value(i);
// //             let found = hash_set.contains(&val);
            
// //             let result = if has_null && !found {
// //                 None
// //             } else {
// //                 Some(if invert { !found } else { found })
// //             };
            
// //             builder.append_option(result);
// //         }
// //     }
    
// //     Ok(builder.finish())
// // }

// // /// Hash-based lookup for strings with SQL semantics
// // fn eval_hash_based_string(
// //     array: &ArrayRef,
// //     hash_set: &HashSet<String>,
// //     has_null: bool,
// //     invert: bool,
// // ) -> Result<BooleanArray> {
// //     let array = array.as_any().downcast_ref::<StringArray>().unwrap();
// //     let mut builder = BooleanBuilder::new();
    
// //     for i in 0..array.len() {
// //         if array.is_null(i) {
// //             builder.append_null();
// //         } else {
// //             let val = array.value(i);
// //             let found = hash_set.contains(val);
            
// //             let result = if has_null && !found {
// //                 None
// //             } else {
// //                 Some(if invert { !found } else { found })
// //             };
            
// //             builder.append_option(result);
// //         }
// //     }
    
// //     Ok(builder.finish())
// // }

// // /// Improved Float64 binary search with epsilon comparison for precision
// // fn eval_float64_binary_search(
// //     array: &ArrayRef,
// //     sorted_values: &[f64],
// //     has_null: bool,
// //     invert: bool,
// //     epsilon: f64,
// // ) -> Result<BooleanArray> {
// //     let array = array.as_any().downcast_ref::<Float64Array>().unwrap();
// //     let mut builder = BooleanBuilder::new();
    
// //     for i in 0..array.len() {
// //         if array.is_null(i) {
// //             builder.append_null();
// //         } else {
// //             let val = array.value(i);
// //             let found = binary_search_float64_with_epsilon(sorted_values, val, epsilon);
            
// //             let result = if has_null && !found {
// //                 None
// //             } else {
// //                 Some(if invert { !found } else { found })
// //             };
            
// //             builder.append_option(result);
// //         }
// //     }
    
// //     Ok(builder.finish())
// // }

// // /// Binary search for Float64 with epsilon comparison
// // fn binary_search_float64_with_epsilon(sorted_values: &[f64], target: f64, epsilon: f64) -> bool {
// //     if sorted_values.is_empty() {
// //         return false;
// //     }

// //     // Use binary search to find approximate position
// //     match sorted_values.binary_search_by(|probe| {
// //         probe.partial_cmp(&target).unwrap_or(std::cmp::Ordering::Equal)
// //     }) {
// //         Ok(_) => true,
// //         Err(pos) => {
// //             // Check adjacent values for floating point equality with epsilon
// //             if pos > 0 && (target - sorted_values[pos - 1]).abs() < epsilon {
// //                 true
// //             } else if pos < sorted_values.len() && (target - sorted_values[pos]).abs() < epsilon {
// //                 true
// //             } else {
// //                 false
// //             }
// //         }
// //     }
// // }

// // /// Fallback with proper SQL semantics
// // fn eval_fallback_with_semantics(
// //     array: &ArrayRef,
// //     has_null: bool,
// //     invert: bool,
// // ) -> Result<BooleanArray> {
// //     let mut builder = BooleanBuilder::new();
    
// //     // For unsupported types or when we need full SQL semantics
// //     for i in 0..array.len() {
// //         if array.is_null(i) {
// //             builder.append_null();
// //         } else {
// //             // Return NULL when list has NULL (SQL semantics)
// //             builder.append_option(if has_null { None } else { Some(invert) });
// //         }
// //     }
    
// //     Ok(builder.finish())
// // }

// // // ==================== SIMD IMPLEMENTATIONS ====================

// // /// SIMD-optimized IN check for Int32 using AVX2
// // #[cfg(target_feature = "avx2")]
// // fn simd_in_int32(
// //     array: &Int32Array,
// //     values: &[i32],
// //     has_null: bool,
// //     invert: bool,
// // ) -> Result<BooleanArray> {
// //     use std::arch::x86_64::*;
    
// //     let mut builder = BooleanBuilder::new();
// //     let values_ptr = values.as_ptr();
// //     let values_len = values.len();
    
// //     // Ensure we have enough values for SIMD to be beneficial
// //     if values_len < 8 {
// //         return Err(crate::error::VelocityError::Internal(
// //             "SIMD requires at least 8 values for Int32".to_string()
// //         ));
// //     }
    
// //     for i in 0..array.len() {
// //         if array.is_null(i) {
// //             builder.append_null();
// //         } else {
// //             let val = array.value(i);
// //             let mut found = false;
            
// //             // Process 8 values at a time with AVX2
// //             let mut j = 0;
// //             let simd_chunks = values_len / 8 * 8; // Multiple of 8
            
// //             while j < simd_chunks {
// //                 unsafe {
// //                     // Debug assertion for bounds checking
// //                     debug_assert!(j + 8 <= values_len, "SIMD access out of bounds");
                    
// //                     // _mm256_loadu_si256 is correct for unaligned access
// //                     let search_chunk = _mm256_loadu_si256(values_ptr.add(j) as *const __m256i);
// //                     let val_vec = _mm256_set1_epi32(val);
// //                     let mask = _mm256_cmpeq_epi32(val_vec, search_chunk);
// //                     if _mm256_movemask_epi8(mask) != 0 {
// //                         found = true;
// //                         break;
// //                     }
// //                 }
// //                 j += 8;
// //             }
            
// //             // Handle remaining values (not multiple of 8)
// //             if !found {
// //                 for &search_val in &values[j..] {
// //                     if val == search_val {
// //                         found = true;
// //                         break;
// //                     }
// //                 }
// //             }
            
// //             // SQL semantics with NULL handling
// //             let result = if has_null && !found {
// //                 None
// //             } else {
// //                 Some(if invert { !found } else { found })
// //             };
            
// //             builder.append_option(result);
// //         }
// //     }
    
// //     Ok(builder.finish())
// // }

// // /// SIMD-optimized IN check for Int64 using AVX2
// // #[cfg(target_feature = "avx2")]
// // fn simd_in_int64(
// //     array: &Int64Array,
// //     values: &[i64],
// //     has_null: bool,
// //     invert: bool,
// // ) -> Result<BooleanArray> {
// //     use std::arch::x86_64::*;
    
// //     let mut builder = BooleanBuilder::new();
// //     let values_ptr = values.as_ptr();
// //     let values_len = values.len();
    
// //     // Ensure we have enough values for SIMD to be beneficial
// //     if values_len < 4 {
// //         return Err(crate::error::VelocityError::Internal(
// //             "SIMD requires at least 4 values for Int64".to_string()
// //         ));
// //     }
    
// //     for i in 0..array.len() {
// //         if array.is_null(i) {
// //             builder.append_null();
// //         } else {
// //             let val = array.value(i);
// //             let mut found = false;
            
// //             // Process 4 values at a time with AVX2 (64-bit values)
// //             let mut j = 0;
// //             let simd_chunks = values_len / 4 * 4; // Multiple of 4
            
// //             while j < simd_chunks {
// //                 unsafe {
// //                     // Debug assertion for bounds checking
// //                     debug_assert!(j + 4 <= values_len, "SIMD access out of bounds");
                    
// //                     let search_chunk = _mm256_loadu_si256(values_ptr.add(j) as *const __m256i);
// //                     let val_vec = _mm256_set1_epi64x(val);
// //                     let mask = _mm256_cmpeq_epi64(val_vec, search_chunk);
// //                     if _mm256_movemask_epi8(mask) != 0 {
// //                         found = true;
// //                         break;
// //                     }
// //                 }
// //                 j += 4;
// //             }
            
// //             // Handle remaining values (not multiple of 4)
// //             if !found {
// //                 for &search_val in &values[j..] {
// //                     if val == search_val {
// //                         found = true;
// //                         break;
// //                     }
// //                 }
// //             }
            
// //             // SQL semantics with NULL handling
// //             let result = if has_null && !found {
// //                 None
// //             } else {
// //                 Some(if invert { !found } else { found })
// //             };
            
// //             builder.append_option(result);
// //         }
// //     }
    
// //     Ok(builder.finish())
// // }

// // /// SIMD-optimized IN check for Float32 using AVX2
// // #[cfg(target_feature = "avx2")]
// // fn simd_in_float32(
// //     array: &Float32Array,
// //     values: &[f32],
// //     has_null: bool,
// //     invert: bool,
// //     epsilon: f32,
// // ) -> Result<BooleanArray> {
// //     use std::arch::x86_64::*;
    
// //     let mut builder = BooleanBuilder::new();
// //     let values_ptr = values.as_ptr();
// //     let values_len = values.len();
    
// //     // Ensure we have enough values for SIMD to be beneficial
// //     if values_len < 8 {
// //         return Err(crate::error::VelocityError::Internal(
// //             "SIMD requires at least 8 values for Float32".to_string()
// //         ));
// //     }
    
// //     let epsilon_vec = _mm256_set1_ps(epsilon);
    
// //     for i in 0..array.len() {
// //         if array.is_null(i) {
// //             builder.append_null();
// //         } else {
// //             let val = array.value(i);
// //             let mut found = false;
            
// //             // Process 8 values at a time with AVX2
// //             let mut j = 0;
// //             let simd_chunks = values_len / 8 * 8;
            
// //             while j < simd_chunks {
// //                 unsafe {
// //                     debug_assert!(j + 8 <= values_len, "SIMD access out of bounds");
                    
// //                     let search_chunk = _mm256_loadu_ps(values_ptr.add(j));
// //                     let val_vec = _mm256_set1_ps(val);
                    
// //                     // Calculate absolute difference: |val - search_val|
// //                     let diff = _mm256_sub_ps(val_vec, search_chunk);
// //                     let abs_diff = _mm256_andnot_ps(_mm256_set1_ps(-0.0), diff); // Mask out sign bit
                    
// //                     // Compare with epsilon: abs_diff < epsilon
// //                     let mask = _mm256_cmp_ps(abs_diff, epsilon_vec, _CMP_LT_OQ);
                    
// //                     if _mm256_movemask_ps(mask) != 0 {
// //                         found = true;
// //                         break;
// //                     }
// //                 }
// //                 j += 8;
// //             }
            
// //             // Handle remaining values
// //             if !found {
// //                 for &search_val in &values[j..] {
// //                     if (val - search_val).abs() < epsilon {
// //                         found = true;
// //                         break;
// //                     }
// //                 }
// //             }
            
// //             let result = if has_null && !found {
// //                 None
// //             } else {
// //                 Some(if invert { !found } else { found })
// //             };
            
// //             builder.append_option(result);
// //         }
// //     }
    
// //     Ok(builder.finish())
// // }

// // /// SIMD-optimized IN check for Float64 using AVX2
// // #[cfg(target_feature = "avx2")]
// // fn simd_in_float64(
// //     array: &Float64Array,
// //     values: &[f64],
// //     has_null: bool,
// //     invert: bool,
// //     epsilon: f64,
// // ) -> Result<BooleanArray> {
// //     use std::arch::x86_64::*;
    
// //     let mut builder = BooleanBuilder::new();
// //     let values_ptr = values.as_ptr();
// //     let values_len = values.len();
    
// //     if values_len < 4 {
// //         return Err(crate::error::VelocityError::Internal(
// //             "SIMD requires at least 4 values for Float64".to_string()
// //         ));
// //     }
    
// //     let epsilon_vec = _mm256_set1_pd(epsilon);
// //     let sign_mask = _mm256_set1_pd(-0.0);
    
// //     for i in 0..array.len() {
// //         if array.is_null(i) {
// //             builder.append_null();
// //         } else {
// //             let val = array.value(i);
// //             let mut found = false;
            
// //             // Process 4 values at a time with AVX2
// //             let mut j = 0;
// //             let simd_chunks = values_len / 4 * 4;
            
// //             while j < simd_chunks {
// //                 unsafe {
// //                     debug_assert!(j + 4 <= values_len, "SIMD access out of bounds");
                    
// //                     let search_chunk = _mm256_loadu_pd(values_ptr.add(j));
// //                     let val_vec = _mm256_set1_pd(val);
                    
// //                     // Calculate absolute difference
// //                     let diff = _mm256_sub_pd(val_vec, search_chunk);
// //                     let abs_diff = _mm256_andnot_pd(sign_mask, diff);
                    
// //                     // Compare with epsilon
// //                     let mask = _mm256_cmp_pd(abs_diff, epsilon_vec, _CMP_LT_OQ);
                    
// //                     if _mm256_movemask_pd(mask) != 0 {
// //                         found = true;
// //                         break;
// //                     }
// //                 }
// //                 j += 4;
// //             }
            
// //             // Handle remaining values
// //             if !found {
// //                 for &search_val in &values[j..] {
// //                     if (val - search_val).abs() < epsilon {
// //                         found = true;
// //                         break;
// //                     }
// //                 }
// //             }
            
// //             let result = if has_null && !found {
// //                 None
// //             } else {
// //                 Some(if invert { !found } else { found })
// //             };
            
// //             builder.append_option(result);
// //         }
// //     }
    
// //     Ok(builder.finish())
// // }

// // // ==================== BATCH-LEVEL VECTORIZATION ====================

// // /// Batch-level SIMD for Int32 - processes multiple array elements simultaneously
// // #[cfg(target_feature = "avx2")]
// // fn batch_simd_in_int32(
// //     array: &Int32Array,
// //     values: &[i32],
// //     has_null: bool,
// //     invert: bool,
// // ) -> Result<BooleanArray> {
// //     use std::arch::x86_64::*;
    
// //     let mut builder = BooleanBuilder::with_capacity(array.len());
// //     let values_ptr = values.as_ptr();
// //     let values_len = values.len();
    
// //     if values_len < 8 {
// //         return eval_hash_based_int32(array, &values.iter().cloned().collect(), has_null, invert);
// //     }
    
// //     let mut i = 0;
// //     let array_len = array.len();
    
// //     // Process 8 array elements at a time
// //     while i + 8 <= array_len {
// //         // Check if any of the next 8 elements are NULL
// //         let mut any_null = false;
// //         for j in 0..8 {
// //             if array.is_null(i + j) {
// //                 any_null = true;
// //                 break;
// //             }
// //         }
        
// //         if any_null {
// //             // Handle NULL elements individually
// //             for j in 0..8 {
// //                 if array.is_null(i + j) {
// //                     builder.append_null();
// //                 } else {
// //                     let val = array.value(i + j);
// //                     let found = unsafe { simd_contains_value_i32(values_ptr, values_len, val) };
                    
// //                     let result = if has_null && !found {
// //                         None
// //                     } else {
// //                         Some(if invert { !found } else { found })
// //                     };
                    
// //                     builder.append_option(result);
// //                 }
// //             }
// //         } else {
// //             // All 8 elements are non-NULL, process with batch SIMD
// //             unsafe {
// //                 let mut results = [false; 8];
                
// //                 // Load 8 array values
// //                 let array_chunk = _mm256_loadu_si256(array.value_slice(i, 8).as_ptr() as *const __m256i);
                
// //                 // Check each value against the value set
// //                 for k in 0..8 {
// //                     // Extract each element from the SIMD register
// //                     let val = _mm256_extract_epi32(array_chunk, k as i32);
// //                     results[k] = simd_contains_value_i32(values_ptr, values_len, val);
// //                 }
                
// //                 // Build results with SQL semantics
// //                 for k in 0..8 {
// //                     let result = if has_null && !results[k] {
// //                         None
// //                     } else {
// //                         Some(if invert { !results[k] } else { results[k] })
// //                     };
// //                     builder.append_option(result);
// //                 }
// //             }
// //         }
        
// //         i += 8;
// //     }
    
// //     // Handle remaining elements
// //     for idx in i..array_len {
// //         if array.is_null(idx) {
// //             builder.append_null();
// //         } else {
// //             let val = array.value(idx);
// //             let found = unsafe { simd_contains_value_i32(values_ptr, values_len, val) };
            
// //             let result = if has_null && !found {
// //                 None
// //             } else {
// //                 Some(if invert { !found } else { found })
// //             };
            
// //             builder.append_option(result);
// //         }
// //     }
    
// //     Ok(builder.finish())
// // }

// // /// Helper function for SIMD value containment check
// // #[cfg(target_feature = "avx2")]
// // unsafe fn simd_contains_value_i32(values_ptr: *const i32, values_len: usize, target: i32) -> bool {
// //     use std::arch::x86_64::*;
    
// //     let mut j = 0;
// //     let simd_chunks = values_len / 8 * 8;
    
// //     while j < simd_chunks {
// //         let search_chunk = _mm256_loadu_si256(values_ptr.add(j) as *const __m256i);
// //         let val_vec = _mm256_set1_epi32(target);
// //         let mask = _mm256_cmpeq_epi32(val_vec, search_chunk);
        
// //         if _mm256_movemask_epi8(mask) != 0 {
// //             return true;
// //         }
// //         j += 8;
// //     }
    
// //     // Handle remaining values
// //     for k in j..values_len {
// //         if *values_ptr.add(k) == target {
// //             return true;
// //         }
// //     }
    
// //     false
// // }

// // // ==================== RUNTIME SIMD DETECTION ====================

// // /// Runtime SIMD detection wrapper for Int32
// // #[cfg(target_feature = "avx2")]
// // fn simd_in_int32_runtime(
// //     array: &Int32Array,
// //     values: &[i32],
// //     has_null: bool,
// //     invert: bool,
// // ) -> Result<BooleanArray> {
// //     // Runtime AVX2 detection
// //     if is_x86_feature_detected!("avx2") && should_use_simd(values.len()) {
// //         unsafe { simd_in_int32_avx2(array, values, has_null, invert) }
// //     } else {
// //         simd_in_int32_fallback(array, values, has_null, invert)
// //     }
// // }

// // #[cfg(target_feature = "avx2")]
// // #[target_feature(enable = "avx2")]
// // unsafe fn simd_in_int32_avx2(
// //     array: &Int32Array,
// //     values: &[i32],
// //     has_null: bool,
// //     invert: bool,
// // ) -> Result<BooleanArray> {
// //     simd_in_int32(array, values, has_null, invert)
// // }

// // #[cfg(target_feature = "avx2")]
// // fn simd_in_int32_fallback(
// //     array: &Int32Array,
// //     values: &[i32],
// //     has_null: bool,
// //     invert: bool,
// // ) -> Result<BooleanArray> {
// //     let mut builder = BooleanBuilder::new();
    
// //     for i in 0..array.len() {
// //         if array.is_null(i) {
// //             builder.append_null();
// //         } else {
// //             let val = array.value(i);
// //             let found = values.contains(&val);
            
// //             let result = if has_null && !found {
// //                 None
// //             } else {
// //                 Some(if invert { !found } else { found })
// //             };
            
// //             builder.append_option(result);
// //         }
// //     }
    
// //     Ok(builder.finish())
// // }

// // // ==================== HELPER FUNCTIONS ====================

// // fn scalar_to_array_of_type(scalar: &ScalarValue, data_type: &DataType, len: usize) -> Result<ArrayRef> {
// //     match (scalar, data_type) {
// //         (ScalarValue::Int32(Some(v)), DataType::Int32) => {
// //             Ok(Arc::new(Int32Array::from_value(*v, len)))
// //         }
// //         (ScalarValue::Int64(Some(v)), DataType::Int64) => {
// //             Ok(Arc::new(Int64Array::from_value(*v, len)))
// //         }
// //         (ScalarValue::Float64(Some(v)), DataType::Float64) => {
// //             Ok(Arc::new(Float64Array::from_value(*v, len)))
// //         }
// //         (ScalarValue::Utf8(Some(v)), DataType::Utf8) => {
// //             Ok(Arc::new(StringArray::from(vec![v.as_str(); len])))
// //         }
// //         (ScalarValue::Boolean(Some(v)), DataType::Boolean) => {
// //             Ok(Arc::new(BooleanArray::from(vec![*v; len])))
// //         }
// //         _ => Err(crate::error::VelocityError::Internal(
// //             format!("Type mismatch: cannot convert {:?} to array of type {:?}", scalar, data_type)
// //         )),
// //     }
// // }

// // /// Convert an Arrow array element to ScalarValue
// // fn arrow_array_to_scalar(array: &ArrayRef, index: usize) -> Result<ScalarValue> {
// //     match array.data_type() {
// //         DataType::Int32 => {
// //             let array = array.as_any().downcast_ref::<Int32Array>().unwrap();
// //             Ok(ScalarValue::Int32(if array.is_null(index) { None } else { Some(array.value(index)) }))
// //         }
// //         DataType::Int64 => {
// //             let array = array.as_any().downcast_ref::<Int64Array>().unwrap();
// //             Ok(ScalarValue::Int64(if array.is_null(index) { None } else { Some(array.value(index)) }))
// //         }
// //         DataType::Float64 => {
// //             let array = array.as_any().downcast_ref::<Float64Array>().unwrap();
// //             Ok(ScalarValue::Float64(if array.is_null(index) { None } else { Some(array.value(index)) }))
// //         }
// //         DataType::Utf8 => {
// //             let array = array.as_any().downcast_ref::<StringArray>().unwrap();
// //             Ok(ScalarValue::Utf8(if array.is_null(index) { None } else { Some(array.value(index).to_string()) }))
// //         }
// //         DataType::Boolean => {
// //             let array = array.as_any().downcast_ref::<BooleanArray>().unwrap();
// //             Ok(ScalarValue::Boolean(if array.is_null(index) { None } else { Some(array.value(index)) }))
// //         }
// //         _ => Err(crate::error::VelocityError::Internal(
// //             format!("Unsupported data type for scalar conversion: {:?}", array.data_type())
// //         )),
// //     }
// // }

// // // ==================== PERFORMANCE OPTIMIZATION HELPERS ====================

// // /// Determine if batch-level SIMD should be used
// // fn should_use_batch_simd(array_len: usize) -> bool {
// //     // Use batch SIMD for sufficiently large arrays
// //     array_len >= 64
// // }

// // /// Determine if SIMD should be used based on value set size
// // fn should_use_simd(values_len: usize) -> bool {
// //     // Use SIMD only for sufficiently large sets
// //     values_len >= 16
// // }

// // // ==================== PHYSICAL EXPRESSION IMPLEMENTATIONS ====================

// // impl PhysicalExpr for InExpr {
// //     fn evaluate(&self, batch: &RecordBatch) -> Result<ColumnarValue> {
// //         self.evaluate_vectorized(batch)
// //     }

// //     fn data_type(&self, _input_schema: &SchemaRef) -> Result<DataType> {
// //         Ok(DataType::Boolean)
// //     }

// //     fn children(&self) -> Vec<Arc<dyn PhysicalExpr>> {
// //         vec![Arc::clone(&self.expr)]
// //     }

// //     fn to_string(&self) -> String {
// //         format!("In({} IN {:?})", self.expr.to_string(), self.values)
// //     }
// // }

// // impl VectorizedPhysicalExpr for InExpr {
// //     fn evaluate_vectorized(&self, batch: &RecordBatch) -> Result<ColumnarValue> {
// //         let value = self.expr.evaluate(batch)?;
        
// //         match value {
// //             ColumnarValue::Array(array) => {
// //                 let result = eval_in_array(
// //                     &array, 
// //                     &self.values,
// //                     &self.int32_set,
// //                     &self.int64_set, 
// //                     &self.string_set,
// //                     &self.float64_sorted,
// //                     self.has_null,
// //                     false, // invert = false for IN
// //                     self.float_epsilon,
// //                 )?;
// //                 Ok(ColumnarValue::Array(Arc::new(result)))
// //             }
// //             ColumnarValue::Scalar(scalar) => {
// //                 let result = self.contains_value_sql(&scalar);
// //                 Ok(ColumnarValue::Scalar(ScalarValue::Boolean(result)))
// //             }
// //         }
// //     }
// // }

// // impl PhysicalExpr for NotInExpr {
// //     fn evaluate(&self, batch: &RecordBatch) -> Result<ColumnarValue> {
// //         self.evaluate_vectorized(batch)
// //     }

// //     fn data_type(&self, _input_schema: &SchemaRef) -> Result<DataType> {
// //         Ok(DataType::Boolean)
// //     }

// //     fn children(&self) -> Vec<Arc<dyn PhysicalExpr>> {
// //         vec![Arc::clone(&self.expr)]
// //     }

// //     fn to_string(&self) -> String {
// //         format!("NotIn({} NOT IN {:?})", self.expr.to_string(), self.values)
// //     }
// // }

// // impl VectorizedPhysicalExpr for NotInExpr {
// //     fn evaluate_vectorized(&self, batch: &RecordBatch) -> Result<ColumnarValue> {
// //         let value = self.expr.evaluate(batch)?;
        
// //         match value {
// //             ColumnarValue::Array(array) => {
// //                 let result = eval_in_array(
// //                     &array, 
// //                     &self.values,
// //                     &self.int32_set,
// //                     &self.int64_set, 
// //                     &self.string_set,
// //                     &self.float64_sorted,
// //                     self.has_null,
// //                     true, // invert = true for NOT IN
// //                     self.float_epsilon,
// //                 )?;
// //                 Ok(ColumnarValue::Array(Arc::new(result)))
// //             }
// //             ColumnarValue::Scalar(scalar) => {
// //                 let result = self.not_contains_value_sql(&scalar);
// //                 Ok(ColumnarValue::Scalar(ScalarValue::Boolean(result)))
// //             }
// //         }
// //     }
// // }

// use std::sync::Arc;
// use std::collections::HashSet;
// use crate::{Result, datatypes::SchemaRef};
// use crate::expressions::{PhysicalExpr, ColumnarValue, ScalarValue};
// use crate::operators::VectorizedPhysicalExpr;
// use arrow::{datatypes::DataType, record_batch::RecordBatch, array::*};
// use arrow::compute::kernels::{cmp, boolean};

// #[derive(Debug, Clone)]
// pub struct InExpr {
//     expr: Arc<dyn PhysicalExpr>,
//     values: Vec<ScalarValue>,
//     // Precomputed optimizations
//     int32_set: Option<HashSet<i32>>,
//     int64_set: Option<HashSet<i64>>,
//     string_set: Option<HashSet<String>>,
//     // Float64 optimization: sorted array for binary search
//     float64_sorted: Vec<f64>,
//     // Track if any value is NULL for SQL semantics
//     has_null: bool,
//     // Configurable epsilon for Float64 comparisons
//     float_epsilon: f64,
// }

// impl InExpr {
//     pub fn new(expr: Arc<dyn PhysicalExpr>, values: Vec<ScalarValue>) -> Self {
//         Self::new_with_epsilon(expr, values, 1e-12)
//     }

//     pub fn new_with_epsilon(expr: Arc<dyn PhysicalExpr>, values: Vec<ScalarValue>, float_epsilon: f64) -> Self {
//         // Precompute optimizations during construction
//         let (int32_set, int64_set, string_set, float64_sorted, has_null) = 
//             Self::precompute_optimizations(&values);
        
//         Self { 
//             expr, 
//             values,
//             int32_set,
//             int64_set,
//             string_set,
//             float64_sorted,
//             has_null,
//             float_epsilon,
//         }
//     }

//     /// Precompute all optimizations upfront
//     fn precompute_optimizations(values: &[ScalarValue]) -> (
//         Option<HashSet<i32>>, 
//         Option<HashSet<i64>>, 
//         Option<HashSet<String>>,
//         Vec<f64>, // Sorted Float64 values for binary search
//         bool      // Track if any value is NULL
//     ) {
//         let mut int32_set = HashSet::new();
//         let mut int64_set = HashSet::new();
//         let mut string_set = HashSet::new();
//         let mut float64_values = Vec::new();
//         let mut has_null = false;

//         for value in values {
//             match value {
//                 ScalarValue::Int32(Some(v)) => { int32_set.insert(*v); }
//                 ScalarValue::Int64(Some(v)) => { int64_set.insert(*v); }
//                 ScalarValue::Utf8(Some(v)) => { string_set.insert(v.clone()); }
//                 ScalarValue::Float64(Some(v)) => { float64_values.push(*v); }
//                 ScalarValue::Int32(None) | ScalarValue::Int64(None) | 
//                 ScalarValue::Float64(None) | ScalarValue::Utf8(None) | 
//                 ScalarValue::Boolean(None) => {
//                     has_null = true; // SQL: NULL IN (...) -> NULL
//                 }
//                 _ => {} // Other types
//             }
//         }

//         // Sort Float64 values for binary search (O(log n) lookups)
//         float64_values.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));

//         (
//             if int32_set.is_empty() { None } else { Some(int32_set) },
//             if int64_set.is_empty() { None } else { Some(int64_set) },
//             if string_set.is_empty() { None } else { Some(string_set) },
//             float64_values,
//             has_null,
//         )
//     }

//     /// Check if ScalarValue is NULL (correct method)
//     fn is_scalar_null(value: &ScalarValue) -> bool {
//         match value {
//             ScalarValue::Int32(None) => true,
//             ScalarValue::Int64(None) => true,
//             ScalarValue::Float32(None) => true,
//             ScalarValue::Float64(None) => true,
//             ScalarValue::Utf8(None) => true,
//             ScalarValue::Boolean(None) => true,
//             _ => false,
//         }
//     }

//     /// Check if value is in the list with proper SQL NULL semantics
//     fn contains_value_sql(&self, value: &ScalarValue) -> Option<bool> {
//         // SQL semantics: if value is NULL, result is NULL
//         if Self::is_scalar_null(value) {
//             return None;
//         }

//         // SQL semantics: if list contains NULL and value not found, result is NULL
//         let mut found = false;
//         for list_value in &self.values {
//             if Self::is_scalar_null(list_value) {
//                 // Found NULL in the list
//                 if !found {
//                     // Value not found yet, result might be NULL
//                     continue;
//                 }
//             } else if list_value == value {
//                 found = true;
//                 break;
//             }
//         }

//         // SQL semantics:
//         // - If found: true
//         // - If not found but list has NULL: NULL  
//         // - If not found and no NULL in list: false
//         if found {
//             Some(true)
//         } else if self.has_null {
//             None
//         } else {
//             Some(false)
//         }
//     }

//     /// Get the float epsilon value for configurable precision
//     pub fn float_epsilon(&self) -> f64 {
//         self.float_epsilon
//     }

//     /// Set a new float epsilon value
//     pub fn set_float_epsilon(&mut self, epsilon: f64) {
//         self.float_epsilon = epsilon;
//     }
// }

// #[derive(Debug, Clone)]
// pub struct NotInExpr {
//     expr: Arc<dyn PhysicalExpr>,
//     values: Vec<ScalarValue>,
//     int32_set: Option<HashSet<i32>>,
//     int64_set: Option<HashSet<i64>>,
//     string_set: Option<HashSet<String>>,
//     float64_sorted: Vec<f64>,
//     has_null: bool,
//     float_epsilon: f64,
// }

// impl NotInExpr {
//     pub fn new(expr: Arc<dyn PhysicalExpr>, values: Vec<ScalarValue>) -> Self {
//         Self::new_with_epsilon(expr, values, 1e-12)
//     }

//     pub fn new_with_epsilon(expr: Arc<dyn PhysicalExpr>, values: Vec<ScalarValue>, float_epsilon: f64) -> Self {
//         let (int32_set, int64_set, string_set, float64_sorted, has_null) = 
//             InExpr::precompute_optimizations(&values);
        
//         Self { 
//             expr, 
//             values,
//             int32_set,
//             int64_set,
//             string_set,
//             float64_sorted,
//             has_null,
//             float_epsilon,
//         }
//     }

//     /// Check if value is NOT in the list with proper SQL NULL semantics
//     fn not_contains_value_sql(&self, value: &ScalarValue) -> Option<bool> {
//         // SQL semantics: if value is NULL, result is NULL
//         if InExpr::is_scalar_null(value) {
//             return None;
//         }

//         // SQL semantics: if list contains NULL and value not found, result is NULL
//         let mut found = false;
//         for list_value in &self.values {
//             if InExpr::is_scalar_null(list_value) {
//                 // Found NULL in the list
//                 if !found {
//                     // Value not found yet, result might be NULL
//                     continue;
//                 }
//             } else if list_value == value {
//                 found = true;
//                 break;
//             }
//         }

//         // SQL semantics:
//         // - If found: false
//         // - If not found but list has NULL: NULL
//         // - If not found and no NULL in list: true
//         if found {
//             Some(false)
//         } else if self.has_null {
//             None
//         } else {
//             Some(true)
//         }
//     }

//     /// Get the float epsilon value for configurable precision
//     pub fn float_epsilon(&self) -> f64 {
//         self.float_epsilon
//     }

//     /// Set a new float epsilon value
//     pub fn set_float_epsilon(&mut self, epsilon: f64) {
//         self.float_epsilon = epsilon;
//     }
// }

// // ==================== HIGH-PERFORMANCE HELPER FUNCTIONS ====================

// /// Generic IN evaluation with optimized code paths and SQL semantics
// fn eval_in_array(
//     array: &ArrayRef,
//     values: &[ScalarValue],
//     int32_set: &Option<HashSet<i32>>,
//     int64_set: &Option<HashSet<i64>>,
//     string_set: &Option<HashSet<String>>,
//     float64_sorted: &[f64],
//     has_null: bool,
//     invert: bool,
//     float_epsilon: f64,
// ) -> Result<BooleanArray> {
//     let len = array.len();
    
//     // Handle empty list
//     if values.is_empty() {
//         return Ok(BooleanArray::from(vec![invert; len]));
//     }

//     // Handle single value with Arrow kernels (fastest path)
//     if values.len() == 1 && !has_null {
//         return eval_single_value(array, &values[0], invert);
//     }

//     // For small sets, use linear search which can be faster than hash lookups
//     if values.len() < 16 {
//         return eval_small_set_linear(array, values, has_null, invert, float_epsilon);
//     }

//     // Multi-value with type-specific optimizations and SQL semantics
//     eval_multi_value_optimized(array, int32_set, int64_set, string_set, float64_sorted, has_null, invert, float_epsilon)
// }

// /// Single value comparison using Arrow kernels
// fn eval_single_value(
//     array: &ArrayRef,
//     value: &ScalarValue,
//     invert: bool,
// ) -> Result<BooleanArray> {
//     let compare_array = scalar_to_array_of_type(value, array.data_type(), array.len())?;
//     let eq_result = cmp::eq(array, &compare_array)?;
    
//     if invert {
//         boolean::not(&eq_result).map_err(|e| crate::error::VelocityError::ArrowError(e))
//     } else {
//         Ok(eq_result)
//     }
// }

// /// Linear search for small value sets (often faster for sets < 16 elements)
// fn eval_small_set_linear(
//     array: &ArrayRef,
//     values: &[ScalarValue],
//     has_null: bool,
//     invert: bool,
//     float_epsilon: f64,
// ) -> Result<BooleanArray> {
//     let mut builder = BooleanBuilder::new();
    
//     for i in 0..array.len() {
//         if array.is_null(i) {
//             builder.append_null();
//         } else {
//             let scalar_value = arrow_array_to_scalar(array, i)?;
//             let mut found = false;
            
//             // Linear search through values
//             for value in values {
//                 if InExpr::is_scalar_null(value) {
//                     continue; // Skip NULL values in search
//                 }
                
//                 if scalar_values_equal(&scalar_value, value, float_epsilon) {
//                     found = true;
//                     break;
//                 }
//             }
            
//             let result = if has_null && !found {
//                 None
//             } else {
//                 Some(if invert { !found } else { found })
//             };
            
//             builder.append_option(result);
//         }
//     }
    
//     Ok(builder.finish())
// }

// /// Compare scalar values with epsilon support for floats
// fn scalar_values_equal(a: &ScalarValue, b: &ScalarValue, epsilon: f64) -> bool {
//     match (a, b) {
//         (ScalarValue::Float64(Some(a_val)), ScalarValue::Float64(Some(b_val))) => {
//             (a_val - b_val).abs() < epsilon
//         }
//         (ScalarValue::Float32(Some(a_val)), ScalarValue::Float32(Some(b_val))) => {
//             (a_val - b_val).abs() < epsilon as f32
//         }
//         _ => a == b,
//     }
// }

// /// Multi-value evaluation with type-specific optimizations
// fn eval_multi_value_optimized(
//     array: &ArrayRef,
//     int32_set: &Option<HashSet<i32>>,
//     int64_set: &Option<HashSet<i64>>,
//     string_set: &Option<HashSet<String>>,
//     float64_sorted: &[f64],
//     has_null: bool,
//     invert: bool,
//     float_epsilon: f64,
// ) -> Result<BooleanArray> {
//     match array.data_type() {
//         DataType::Int32 => {
//             if let Some(set) = int32_set {
//                 // SIMD-optimized path for Int32
//                 eval_simd_or_hash_int32(array, set, has_null, invert)
//             } else {
//                 eval_fallback_with_semantics(array, has_null, invert)
//             }
//         }
//         DataType::Int64 => {
//             if let Some(set) = int64_set {
//                 // SIMD-optimized path for Int64
//                 eval_simd_or_hash_int64(array, set, has_null, invert)
//             } else {
//                 eval_fallback_with_semantics(array, has_null, invert)
//             }
//         }
//         DataType::Utf8 => {
//             if let Some(set) = string_set {
//                 // Hash-based lookup for strings (O(1) per element)
//                 eval_hash_based_string(array, set, has_null, invert)
//             } else {
//                 eval_fallback_with_semantics(array, has_null, invert)
//             }
//         }
//         DataType::Float64 => {
//             // Float64 uses optimized SIMD without epsilon for maximum performance
//             eval_float64_optimized_fast(array, float64_sorted, has_null, invert)
//         }
//         _ => eval_fallback_with_semantics(array, has_null, invert),
//     }
// }

// // ==================== OPTIMIZED TYPE-SPECIFIC IMPLEMENTATIONS ====================

// /// SIMD or hash-based lookup for Int32
// fn eval_simd_or_hash_int32(
//     array: &ArrayRef,
//     hash_set: &HashSet<i32>,
//     has_null: bool,
//     invert: bool,
// ) -> Result<BooleanArray> {
//     let array = array.as_any().downcast_ref::<Int32Array>().unwrap();
    
//     // Try SIMD first, fallback to hash-based
//     #[cfg(target_feature = "avx2")]
//     {
//         let values_vec: Vec<i32> = hash_set.iter().cloned().collect();
//         if let Ok(result) = simd_in_int32(array, &values_vec, has_null, invert) {
//             return Ok(result);
//         }
//     }
    
//     // Hash-based fallback
//     eval_hash_based_int32(array, hash_set, has_null, invert)
// }

// /// Hash-based lookup for Int32
// fn eval_hash_based_int32(
//     array: &Int32Array,
//     hash_set: &HashSet<i32>,
//     has_null: bool,
//     invert: bool,
// ) -> Result<BooleanArray> {
//     let mut builder = BooleanBuilder::new();
    
//     for i in 0..array.len() {
//         if array.is_null(i) {
//             // SQL: NULL IN (...) -> NULL
//             builder.append_null();
//         } else {
//             let val = array.value(i);
//             let found = hash_set.contains(&val);
            
//             // SQL semantics with NULL handling
//             let result = if has_null && !found {
//                 None // NULL IN (...) when not found but list has NULL
//             } else {
//                 Some(if invert { !found } else { found })
//             };
            
//             builder.append_option(result);
//         }
//     }
    
//     Ok(builder.finish())
// }

// /// SIMD or hash-based lookup for Int64
// fn eval_simd_or_hash_int64(
//     array: &ArrayRef,
//     hash_set: &HashSet<i64>,
//     has_null: bool,
//     invert: bool,
// ) -> Result<BooleanArray> {
//     let array = array.as_any().downcast_ref::<Int64Array>().unwrap();
    
//     // Try SIMD first, fallback to hash-based
//     #[cfg(target_feature = "avx2")]
//     {
//         let values_vec: Vec<i64> = hash_set.iter().cloned().collect();
//         if let Ok(result) = simd_in_int64(array, &values_vec, has_null, invert) {
//             return Ok(result);
//         }
//     }
    
//     // Hash-based implementation
//     eval_hash_based_int64(array, hash_set, has_null, invert)
// }

// /// Hash-based lookup for Int64
// fn eval_hash_based_int64(
//     array: &Int64Array,
//     hash_set: &HashSet<i64>,
//     has_null: bool,
//     invert: bool,
// ) -> Result<BooleanArray> {
//     let mut builder = BooleanBuilder::new();
    
//     for i in 0..array.len() {
//         if array.is_null(i) {
//             builder.append_null();
//         } else {
//             let val = array.value(i);
//             let found = hash_set.contains(&val);
            
//             let result = if has_null && !found {
//                 None
//             } else {
//                 Some(if invert { !found } else { found })
//             };
            
//             builder.append_option(result);
//         }
//     }
    
//     Ok(builder.finish())
// }

// /// Hash-based lookup for strings with SQL semantics
// fn eval_hash_based_string(
//     array: &ArrayRef,
//     hash_set: &HashSet<String>,
//     has_null: bool,
//     invert: bool,
// ) -> Result<BooleanArray> {
//     let array = array.as_any().downcast_ref::<StringArray>().unwrap();
//     let mut builder = BooleanBuilder::new();
    
//     for i in 0..array.len() {
//         if array.is_null(i) {
//             builder.append_null();
//         } else {
//             let val = array.value(i);
//             let found = hash_set.contains(val);
            
//             let result = if has_null && !found {
//                 None
//             } else {
//                 Some(if invert { !found } else { found })
//             };
            
//             builder.append_option(result);
//         }
//     }
    
//     Ok(builder.finish())
// }

// /// High-performance Float64 IN check without epsilon - assumes exact equality
// #[cfg(target_feature = "avx2")]
// fn simd_in_float64_fast(
//     array: &Float64Array,
//     values: &[f64],
//     has_null: bool,
//     invert: bool,
// ) -> Result<BooleanArray> {
//     use std::arch::x86_64::*;
    
//     let mut builder = BooleanBuilder::with_capacity(array.len());
//     let values_ptr = values.as_ptr();
//     let values_len = values.len();
    
//     // Sort and deduplicate values for better SIMD performance
//     let sorted_values = if values_len >= 16 {
//         let mut sorted: Vec<f64> = values.to_vec();
//         sorted.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
//         sorted.dedup_by(|a, b| a == b); // Remove exact duplicates
//         sorted
//     } else {
//         values.to_vec()
//     };
    
//     let sorted_ptr = sorted_values.as_ptr();
//     let sorted_len = sorted_values.len();
    
//     for i in 0..array.len() {
//         if array.is_null(i) {
//             builder.append_null();
//         } else {
//             let val = array.value(i);
//             let mut found = false;
            
//             // Process 4 values at a time with AVX2 - exact equality
//             let mut j = 0;
//             let simd_chunks = sorted_len / 4 * 4;
            
//             while j < simd_chunks {
//                 unsafe {
//                     let search_chunk = _mm256_loadu_pd(sorted_ptr.add(j));
//                     let val_vec = _mm256_set1_pd(val);
                    
//                     // Direct equality comparison - much faster than epsilon
//                     let mask = _mm256_cmp_pd(val_vec, search_chunk, _CMP_EQ_OQ);
                    
//                     if _mm256_movemask_pd(mask) != 0 {
//                         found = true;
//                         break;
//                     }
//                 }
//                 j += 4;
//             }
            
//             // Handle remaining values with binary search for exact equality
//             if !found && j < sorted_len {
//                 found = sorted_values[j..].binary_search_by(|probe| {
//                     probe.partial_cmp(&val).unwrap_or(std::cmp::Ordering::Equal)
//                 }).is_ok();
//             }
            
//             let result = if has_null && !found {
//                 None
//             } else {
//                 Some(if invert { !found } else { found })
//             };
            
//             builder.append_option(result);
//         }
//     }
    
//     Ok(builder.finish())
// }

// /// Enhanced Float64 evaluation with fast SIMD optimization
// fn eval_float64_optimized_fast(
//     array: &ArrayRef,
//     sorted_values: &[f64],
//     has_null: bool,
//     invert: bool,
// ) -> Result<BooleanArray> {
//     let array = array.as_any().downcast_ref::<Float64Array>().unwrap();
    
//     // Use fast SIMD without epsilon for maximum performance
//     #[cfg(target_feature = "avx2")]
//     {
//         if should_use_simd(sorted_values.len()) {
//             if let Ok(result) = simd_in_float64_fast(array, sorted_values, has_null, invert) {
//                 return Ok(result);
//             }
//         }
//     }
    
//     // Binary search fallback for exact equality
//     eval_float64_binary_search_exact(array, sorted_values, has_null, invert)
// }

// /// Improved Float64 binary search with exact equality for maximum performance
// fn eval_float64_binary_search_exact(
//     array: &Float64Array,
//     sorted_values: &[f64],
//     has_null: bool,
//     invert: bool,
// ) -> Result<BooleanArray> {
//     let mut builder = BooleanBuilder::new();
    
//     for i in 0..array.len() {
//         if array.is_null(i) {
//             builder.append_null();
//         } else {
//             let val = array.value(i);
//             let found = sorted_values.binary_search_by(|probe| {
//                 probe.partial_cmp(&val).unwrap_or(std::cmp::Ordering::Equal)
//             }).is_ok();
            
//             let result = if has_null && !found {
//                 None
//             } else {
//                 Some(if invert { !found } else { found })
//             };
            
//             builder.append_option(result);
//         }
//     }
    
//     Ok(builder.finish())
// }

// /// Fallback with proper SQL semantics
// fn eval_fallback_with_semantics(
//     array: &ArrayRef,
//     has_null: bool,
//     invert: bool,
// ) -> Result<BooleanArray> {
//     let mut builder = BooleanBuilder::new();
    
//     // For unsupported types or when we need full SQL semantics
//     for i in 0..array.len() {
//         if array.is_null(i) {
//             builder.append_null();
//         } else {
//             // Return NULL when list has NULL (SQL semantics)
//             builder.append_option(if has_null { None } else { Some(invert) });
//         }
//     }
    
//     Ok(builder.finish())
// }

// // ==================== SIMD IMPLEMENTATIONS ====================

// /// SIMD-optimized IN check for Int32 using AVX2
// #[cfg(target_feature = "avx2")]
// fn simd_in_int32(
//     array: &Int32Array,
//     values: &[i32],
//     has_null: bool,
//     invert: bool,
// ) -> Result<BooleanArray> {
//     use std::arch::x86_64::*;
    
//     let mut builder = BooleanBuilder::new();
//     let values_ptr = values.as_ptr();
//     let values_len = values.len();
    
//     // Ensure we have enough values for SIMD to be beneficial
//     if values_len < 8 {
//         return Err(crate::error::VelocityError::Internal(
//             "SIMD requires at least 8 values for Int32".to_string()
//         ));
//     }
    
//     for i in 0..array.len() {
//         if array.is_null(i) {
//             builder.append_null();
//         } else {
//             let val = array.value(i);
//             let mut found = false;
            
//             // Process 8 values at a time with AVX2
//             let mut j = 0;
//             let simd_chunks = values_len / 8 * 8; // Multiple of 8
            
//             while j < simd_chunks {
//                 unsafe {
//                     // Debug assertion for bounds checking
//                     debug_assert!(j + 8 <= values_len, "SIMD access out of bounds");
                    
//                     // _mm256_loadu_si256 is correct for unaligned access
//                     let search_chunk = _mm256_loadu_si256(values_ptr.add(j) as *const __m256i);
//                     let val_vec = _mm256_set1_epi32(val);
//                     let mask = _mm256_cmpeq_epi32(val_vec, search_chunk);
//                     if _mm256_movemask_epi8(mask) != 0 {
//                         found = true;
//                         break;
//                     }
//                 }
//                 j += 8;
//             }
            
//             // Handle remaining values (not multiple of 8)
//             if !found {
//                 for &search_val in &values[j..] {
//                     if val == search_val {
//                         found = true;
//                         break;
//                     }
//                 }
//             }
            
//             // SQL semantics with NULL handling
//             let result = if has_null && !found {
//                 None
//             } else {
//                 Some(if invert { !found } else { found })
//             };
            
//             builder.append_option(result);
//         }
//     }
    
//     Ok(builder.finish())
// }

// /// SIMD-optimized IN check for Int64 using AVX2
// #[cfg(target_feature = "avx2")]
// fn simd_in_int64(
//     array: &Int64Array,
//     values: &[i64],
//     has_null: bool,
//     invert: bool,
// ) -> Result<BooleanArray> {
//     use std::arch::x86_64::*;
    
//     let mut builder = BooleanBuilder::new();
//     let values_ptr = values.as_ptr();
//     let values_len = values.len();
    
//     // Ensure we have enough values for SIMD to be beneficial
//     if values_len < 4 {
//         return Err(crate::error::VelocityError::Internal(
//             "SIMD requires at least 4 values for Int64".to_string()
//         ));
//     }
    
//     for i in 0..array.len() {
//         if array.is_null(i) {
//             builder.append_null();
//         } else {
//             let val = array.value(i);
//             let mut found = false;
            
//             // Process 4 values at a time with AVX2 (64-bit values)
//             let mut j = 0;
//             let simd_chunks = values_len / 4 * 4; // Multiple of 4
            
//             while j < simd_chunks {
//                 unsafe {
//                     // Debug assertion for bounds checking
//                     debug_assert!(j + 4 <= values_len, "SIMD access out of bounds");
                    
//                     let search_chunk = _mm256_loadu_si256(values_ptr.add(j) as *const __m256i);
//                     let val_vec = _mm256_set1_epi64x(val);
//                     let mask = _mm256_cmpeq_epi64(val_vec, search_chunk);
//                     if _mm256_movemask_epi8(mask) != 0 {
//                         found = true;
//                         break;
//                     }
//                 }
//                 j += 4;
//             }
            
//             // Handle remaining values (not multiple of 4)
//             if !found {
//                 for &search_val in &values[j..] {
//                     if val == search_val {
//                         found = true;
//                         break;
//                     }
//                 }
//             }
            
//             // SQL semantics with NULL handling
//             let result = if has_null && !found {
//                 None
//             } else {
//                 Some(if invert { !found } else { found })
//             };
            
//             builder.append_option(result);
//         }
//     }
    
//     Ok(builder.finish())
// }

// // ==================== BATCH-LEVEL VECTORIZATION ====================

// /// Batch-level SIMD for Int32 - processes multiple array elements simultaneously
// #[cfg(target_feature = "avx2")]
// fn batch_simd_in_int32(
//     array: &Int32Array,
//     values: &[i32],
//     has_null: bool,
//     invert: bool,
// ) -> Result<BooleanArray> {
//     use std::arch::x86_64::*;
    
//     let mut builder = BooleanBuilder::with_capacity(array.len());
//     let values_ptr = values.as_ptr();
//     let values_len = values.len();
    
//     if values_len < 8 {
//         return eval_hash_based_int32(array, &values.iter().cloned().collect(), has_null, invert);
//     }
    
//     let mut i = 0;
//     let array_len = array.len();
    
//     // Process 8 array elements at a time
//     while i + 8 <= array_len {
//         // Check if any of the next 8 elements are NULL
//         let mut any_null = false;
//         for j in 0..8 {
//             if array.is_null(i + j) {
//                 any_null = true;
//                 break;
//             }
//         }
        
//         if any_null {
//             // Handle NULL elements individually
//             for j in 0..8 {
//                 if array.is_null(i + j) {
//                     builder.append_null();
//                 } else {
//                     let val = array.value(i + j);
//                     let found = unsafe { simd_contains_value_i32(values_ptr, values_len, val) };
                    
//                     let result = if has_null && !found {
//                         None
//                     } else {
//                         Some(if invert { !found } else { found })
//                     };
                    
//                     builder.append_option(result);
//                 }
//             }
//         } else {
//             // All 8 elements are non-NULL, process with batch SIMD
//             unsafe {
//                 let mut results = [false; 8];
                
//                 // Load 8 array values
//                 let array_chunk = _mm256_loadu_si256(array.value_slice(i, 8).as_ptr() as *const __m256i);
                
//                 // Check each value against the value set
//                 for k in 0..8 {
//                     // Extract each element from the SIMD register
//                     let val = _mm256_extract_epi32(array_chunk, k as i32);
//                     results[k] = simd_contains_value_i32(values_ptr, values_len, val);
//                 }
                
//                 // Build results with SQL semantics
//                 for k in 0..8 {
//                     let result = if has_null && !results[k] {
//                         None
//                     } else {
//                         Some(if invert { !results[k] } else { results[k] })
//                     };
//                     builder.append_option(result);
//                 }
//             }
//         }
        
//         i += 8;
//     }
    
//     // Handle remaining elements
//     for idx in i..array_len {
//         if array.is_null(idx) {
//             builder.append_null();
//         } else {
//             let val = array.value(idx);
//             let found = unsafe { simd_contains_value_i32(values_ptr, values_len, val) };
            
//             let result = if has_null && !found {
//                 None
//             } else {
//                 Some(if invert { !found } else { found })
//             };
            
//             builder.append_option(result);
//         }
//     }
    
//     Ok(builder.finish())
// }

// /// Helper function for SIMD value containment check
// #[cfg(target_feature = "avx2")]
// unsafe fn simd_contains_value_i32(values_ptr: *const i32, values_len: usize, target: i32) -> bool {
//     use std::arch::x86_64::*;
    
//     let mut j = 0;
//     let simd_chunks = values_len / 8 * 8;
    
//     while j < simd_chunks {
//         let search_chunk = _mm256_loadu_si256(values_ptr.add(j) as *const __m256i);
//         let val_vec = _mm256_set1_epi32(target);
//         let mask = _mm256_cmpeq_epi32(val_vec, search_chunk);
        
//         if _mm256_movemask_epi8(mask) != 0 {
//             return true;
//         }
//         j += 8;
//     }
    
//     // Handle remaining values
//     for k in j..values_len {
//         if *values_ptr.add(k) == target {
//             return true;
//         }
//     }
    
//     false
// }

// // ==================== RUNTIME SIMD DETECTION ====================

// /// Runtime SIMD detection wrapper for Int32
// #[cfg(target_feature = "avx2")]
// fn simd_in_int32_runtime(
//     array: &Int32Array,
//     values: &[i32],
//     has_null: bool,
//     invert: bool,
// ) -> Result<BooleanArray> {
//     // Runtime AVX2 detection
//     if is_x86_feature_detected!("avx2") && should_use_simd(values.len()) {
//         unsafe { simd_in_int32_avx2(array, values, has_null, invert) }
//     } else {
//         simd_in_int32_fallback(array, values, has_null, invert)
//     }
// }

// #[cfg(target_feature = "avx2")]
// #[target_feature(enable = "avx2")]
// unsafe fn simd_in_int32_avx2(
//     array: &Int32Array,
//     values: &[i32],
//     has_null: bool,
//     invert: bool,
// ) -> Result<BooleanArray> {
//     simd_in_int32(array, values, has_null, invert)
// }

// #[cfg(target_feature = "avx2")]
// fn simd_in_int32_fallback(
//     array: &Int32Array,
//     values: &[i32],
//     has_null: bool,
//     invert: bool,
// ) -> Result<BooleanArray> {
//     let mut builder = BooleanBuilder::new();
    
//     for i in 0..array.len() {
//         if array.is_null(i) {
//             builder.append_null();
//         } else {
//             let val = array.value(i);
//             let found = values.contains(&val);
            
//             let result = if has_null && !found {
//                 None
//             } else {
//                 Some(if invert { !found } else { found })
//             };
            
//             builder.append_option(result);
//         }
//     }
    
//     Ok(builder.finish())
// }

// // ==================== HELPER FUNCTIONS ====================

// fn scalar_to_array_of_type(scalar: &ScalarValue, data_type: &DataType, len: usize) -> Result<ArrayRef> {
//     match (scalar, data_type) {
//         (ScalarValue::Int32(Some(v)), DataType::Int32) => {
//             Ok(Arc::new(Int32Array::from_value(*v, len)))
//         }
//         (ScalarValue::Int64(Some(v)), DataType::Int64) => {
//             Ok(Arc::new(Int64Array::from_value(*v, len)))
//         }
//         (ScalarValue::Float64(Some(v)), DataType::Float64) => {
//             Ok(Arc::new(Float64Array::from_value(*v, len)))
//         }
//         (ScalarValue::Utf8(Some(v)), DataType::Utf8) => {
//             Ok(Arc::new(StringArray::from(vec![v.as_str(); len])))
//         }
//         (ScalarValue::Boolean(Some(v)), DataType::Boolean) => {
//             Ok(Arc::new(BooleanArray::from(vec![*v; len])))
//         }
//         _ => Err(crate::error::VelocityError::Internal(
//             format!("Type mismatch: cannot convert {:?} to array of type {:?}", scalar, data_type)
//         )),
//     }
// }

// /// Convert an Arrow array element to ScalarValue
// fn arrow_array_to_scalar(array: &ArrayRef, index: usize) -> Result<ScalarValue> {
//     match array.data_type() {
//         DataType::Int32 => {
//             let array = array.as_any().downcast_ref::<Int32Array>().unwrap();
//             Ok(ScalarValue::Int32(if array.is_null(index) { None } else { Some(array.value(index)) }))
//         }
//         DataType::Int64 => {
//             let array = array.as_any().downcast_ref::<Int64Array>().unwrap();
//             Ok(ScalarValue::Int64(if array.is_null(index) { None } else { Some(array.value(index)) }))
//         }
//         DataType::Float64 => {
//             let array = array.as_any().downcast_ref::<Float64Array>().unwrap();
//             Ok(ScalarValue::Float64(if array.is_null(index) { None } else { Some(array.value(index)) }))
//         }
//         DataType::Utf8 => {
//             let array = array.as_any().downcast_ref::<StringArray>().unwrap();
//             Ok(ScalarValue::Utf8(if array.is_null(index) { None } else { Some(array.value(index).to_string()) }))
//         }
//         DataType::Boolean => {
//             let array = array.as_any().downcast_ref::<BooleanArray>().unwrap();
//             Ok(ScalarValue::Boolean(if array.is_null(index) { None } else { Some(array.value(index)) }))
//         }
//         _ => Err(crate::error::VelocityError::Internal(
//             format!("Unsupported data type for scalar conversion: {:?}", array.data_type())
//         )),
//     }
// }

// // ==================== PERFORMANCE OPTIMIZATION HELPERS ====================

// /// Determine if batch-level SIMD should be used
// fn should_use_batch_simd(array_len: usize) -> bool {
//     // Use batch SIMD for sufficiently large arrays
//     array_len >= 64
// }

// /// Determine if SIMD should be used based on value set size
// fn should_use_simd(values_len: usize) -> bool {
//     // Use SIMD only for sufficiently large sets
//     values_len >= 16
// }

// // ==================== PHYSICAL EXPRESSION IMPLEMENTATIONS ====================

// impl PhysicalExpr for InExpr {
//     fn evaluate(&self, batch: &RecordBatch) -> Result<ColumnarValue> {
//         self.evaluate_vectorized(batch)
//     }

//     fn data_type(&self, _input_schema: &SchemaRef) -> Result<DataType> {
//         Ok(DataType::Boolean)
//     }

//     fn children(&self) -> Vec<Arc<dyn PhysicalExpr>> {
//         vec![Arc::clone(&self.expr)]
//     }

//     fn to_string(&self) -> String {
//         format!("In({} IN {:?})", self.expr.to_string(), self.values)
//     }
// }

// impl VectorizedPhysicalExpr for InExpr {
//     fn evaluate_vectorized(&self, batch: &RecordBatch) -> Result<ColumnarValue> {
//         let value = self.expr.evaluate(batch)?;
        
//         match value {
//             ColumnarValue::Array(array) => {
//                 let result = eval_in_array(
//                     &array, 
//                     &self.values,
//                     &self.int32_set,
//                     &self.int64_set, 
//                     &self.string_set,
//                     &self.float64_sorted,
//                     self.has_null,
//                     false, // invert = false for IN
//                     self.float_epsilon,
//                 )?;
//                 Ok(ColumnarValue::Array(Arc::new(result)))
//             }
//             ColumnarValue::Scalar(scalar) => {
//                 let result = self.contains_value_sql(&scalar);
//                 Ok(ColumnarValue::Scalar(ScalarValue::Boolean(result)))
//             }
//         }
//     }
// }

// impl PhysicalExpr for NotInExpr {
//     fn evaluate(&self, batch: &RecordBatch) -> Result<ColumnarValue> {
//         self.evaluate_vectorized(batch)
//     }

//     fn data_type(&self, _input_schema: &SchemaRef) -> Result<DataType> {
//         Ok(DataType::Boolean)
//     }

//     fn children(&self) -> Vec<Arc<dyn PhysicalExpr>> {
//         vec![Arc::clone(&self.expr)]
//     }

//     fn to_string(&self) -> String {
//         format!("NotIn({} NOT IN {:?})", self.expr.to_string(), self.values)
//     }
// }

// impl VectorizedPhysicalExpr for NotInExpr {
//     fn evaluate_vectorized(&self, batch: &RecordBatch) -> Result<ColumnarValue> {
//         let value = self.expr.evaluate(batch)?;
        
//         match value {
//             ColumnarValue::Array(array) => {
//                 let result = eval_in_array(
//                     &array, 
//                     &self.values,
//                     &self.int32_set,
//                     &self.int64_set, 
//                     &self.string_set,
//                     &self.float64_sorted,
//                     self.has_null,
//                     true, // invert = true for NOT IN
//                     self.float_epsilon,
//                 )?;
//                 Ok(ColumnarValue::Array(Arc::new(result)))
//             }
//             ColumnarValue::Scalar(scalar) => {
//                 let result = self.not_contains_value_sql(&scalar);
//                 Ok(ColumnarValue::Scalar(ScalarValue::Boolean(result)))
//             }
//         }
//     }
// }

use std::sync::Arc;
use std::collections::HashSet;
use crate::{Result, datatypes::SchemaRef};
use crate::expressions::{PhysicalExpr, ColumnarValue, ScalarValue};
use crate::operators::VectorizedPhysicalExpr;
use arrow::{datatypes::DataType, record_batch::RecordBatch, array::*};
use arrow::compute::kernels::{cmp, boolean};

#[derive(Debug, Clone)]
pub struct InExpr {
    expr: Arc<dyn PhysicalExpr>,
    values: Vec<ScalarValue>,
    // Precomputed optimizations
    int32_set: Option<HashSet<i32>>,
    int64_set: Option<HashSet<i64>>,
    string_set: Option<HashSet<String>>,
    // Float64 optimization: sorted array for binary search
    float64_sorted: Vec<f64>,
    // Track if any value is NULL for SQL semantics
    has_null: bool,
    // Configurable epsilon for Float64 comparisons
    float_epsilon: f64,
}

impl InExpr {
    pub fn new(expr: Arc<dyn PhysicalExpr>, values: Vec<ScalarValue>) -> Self {
        Self::new_with_epsilon(expr, values, 1e-12)
    }

    pub fn new_with_epsilon(expr: Arc<dyn PhysicalExpr>, values: Vec<ScalarValue>, float_epsilon: f64) -> Self {
        // Precompute optimizations during construction
        let (int32_set, int64_set, string_set, float64_sorted, has_null) = 
            Self::precompute_optimizations(&values);
        
        Self { 
            expr, 
            values,
            int32_set,
            int64_set,
            string_set,
            float64_sorted,
            has_null,
            float_epsilon,
        }
    }

    /// Precompute all optimizations upfront
    fn precompute_optimizations(values: &[ScalarValue]) -> (
        Option<HashSet<i32>>, 
        Option<HashSet<i64>>, 
        Option<HashSet<String>>,
        Vec<f64>, // Sorted Float64 values for binary search
        bool      // Track if any value is NULL
    ) {
        let mut int32_set = HashSet::new();
        let mut int64_set = HashSet::new();
        let mut string_set = HashSet::new();
        let mut float64_values = Vec::new();
        let mut has_null = false;

        for value in values {
            match value {
                ScalarValue::Int32(Some(v)) => { int32_set.insert(*v); }
                ScalarValue::Int64(Some(v)) => { int64_set.insert(*v); }
                ScalarValue::Utf8(Some(v)) => { string_set.insert(v.clone()); }
                ScalarValue::Float64(Some(v)) => { float64_values.push(*v); }
                ScalarValue::Int32(None) | ScalarValue::Int64(None) | 
                ScalarValue::Float64(None) | ScalarValue::Utf8(None) | 
                ScalarValue::Boolean(None) => {
                    has_null = true; // SQL: NULL IN (...) -> NULL
                }
                _ => {} // Other types
            }
        }

        // Sort Float64 values for binary search (O(log n) lookups)
        float64_values.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));

        (
            if int32_set.is_empty() { None } else { Some(int32_set) },
            if int64_set.is_empty() { None } else { Some(int64_set) },
            if string_set.is_empty() { None } else { Some(string_set) },
            float64_values,
            has_null,
        )
    }

    /// Check if ScalarValue is NULL (correct method)
    fn is_scalar_null(value: &ScalarValue) -> bool {
        match value {
            ScalarValue::Int32(None) => true,
            ScalarValue::Int64(None) => true,
            ScalarValue::Float32(None) => true,
            ScalarValue::Float64(None) => true,
            ScalarValue::Utf8(None) => true,
            ScalarValue::Boolean(None) => true,
            _ => false,
        }
    }

    /// Check if value is in the list with proper SQL NULL semantics
    fn contains_value_sql(&self, value: &ScalarValue) -> Option<bool> {
        // SQL semantics: if value is NULL, result is NULL
        if Self::is_scalar_null(value) {
            return None;
        }

        // SQL semantics: if list contains NULL and value not found, result is NULL
        let mut found = false;
        for list_value in &self.values {
            if Self::is_scalar_null(list_value) {
                // Found NULL in the list
                if !found {
                    // Value not found yet, result might be NULL
                    continue;
                }
            } else if list_value == value {
                found = true;
                break;
            }
        }

        // SQL semantics:
        // - If found: true
        // - If not found but list has NULL: NULL  
        // - If not found and no NULL in list: false
        if found {
            Some(true)
        } else if self.has_null {
            None
        } else {
            Some(false)
        }
    }

    /// Get the float epsilon value for configurable precision
    pub fn float_epsilon(&self) -> f64 {
        self.float_epsilon
    }

    /// Set a new float epsilon value
    pub fn set_float_epsilon(&mut self, epsilon: f64) {
        self.float_epsilon = epsilon;
    }
}

#[derive(Debug, Clone)]
pub struct NotInExpr {
    expr: Arc<dyn PhysicalExpr>,
    values: Vec<ScalarValue>,
    int32_set: Option<HashSet<i32>>,
    int64_set: Option<HashSet<i64>>,
    string_set: Option<HashSet<String>>,
    float64_sorted: Vec<f64>,
    has_null: bool,
    float_epsilon: f64,
}

impl NotInExpr {
    pub fn new(expr: Arc<dyn PhysicalExpr>, values: Vec<ScalarValue>) -> Self {
        Self::new_with_epsilon(expr, values, 1e-12)
    }

    pub fn new_with_epsilon(expr: Arc<dyn PhysicalExpr>, values: Vec<ScalarValue>, float_epsilon: f64) -> Self {
        let (int32_set, int64_set, string_set, float64_sorted, has_null) = 
            InExpr::precompute_optimizations(&values);
        
        Self { 
            expr, 
            values,
            int32_set,
            int64_set,
            string_set,
            float64_sorted,
            has_null,
            float_epsilon,
        }
    }

    /// Check if value is NOT in the list with proper SQL NULL semantics
    fn not_contains_value_sql(&self, value: &ScalarValue) -> Option<bool> {
        // SQL semantics: if value is NULL, result is NULL
        if InExpr::is_scalar_null(value) {
            return None;
        }

        // SQL semantics: if list contains NULL and value not found, result is NULL
        let mut found = false;
        for list_value in &self.values {
            if InExpr::is_scalar_null(list_value) {
                // Found NULL in the list
                if !found {
                    // Value not found yet, result might be NULL
                    continue;
                }
            } else if list_value == value {
                found = true;
                break;
            }
        }

        // SQL semantics:
        // - If found: false
        // - If not found but list has NULL: NULL
        // - If not found and no NULL in list: true
        if found {
            Some(false)
        } else if self.has_null {
            None
        } else {
            Some(true)
        }
    }

    /// Get the float epsilon value for configurable precision
    pub fn float_epsilon(&self) -> f64 {
        self.float_epsilon
    }

    /// Set a new float epsilon value
    pub fn set_float_epsilon(&mut self, epsilon: f64) {
        self.float_epsilon = epsilon;
    }
}

// ==================== HIGH-PERFORMANCE HELPER FUNCTIONS ====================

/// Generic IN evaluation with optimized code paths and SQL semantics
fn eval_in_array(
    array: &ArrayRef,
    values: &[ScalarValue],
    int32_set: &Option<HashSet<i32>>,
    int64_set: &Option<HashSet<i64>>,
    string_set: &Option<HashSet<String>>,
    float64_sorted: &[f64],
    has_null: bool,
    invert: bool,
    float_epsilon: f64,
) -> Result<BooleanArray> {
    let len = array.len();
    
    // Handle empty list
    if values.is_empty() {
        return Ok(BooleanArray::from(vec![invert; len]));
    }

    // Handle single value with Arrow kernels (fastest path)
    if values.len() == 1 && !has_null {
        return eval_single_value(array, &values[0], invert);
    }

    // For small sets, use linear search which can be faster than hash lookups
    if values.len() < 16 {
        return eval_small_set_linear(array, values, has_null, invert, float_epsilon);
    }

    // Multi-value with type-specific optimizations and SQL semantics
    eval_multi_value_optimized(array, int32_set, int64_set, string_set, float64_sorted, has_null, invert, float_epsilon)
}

/// Single value comparison using Arrow kernels
fn eval_single_value(
    array: &ArrayRef,
    value: &ScalarValue,
    invert: bool,
) -> Result<BooleanArray> {
    let compare_array = scalar_to_array_of_type(value, array.data_type(), array.len())?;
    let eq_result = cmp::eq(array, &compare_array)?;
    
    if invert {
        boolean::not(&eq_result).map_err(|e| crate::error::VelocityError::ArrowError(e))
    } else {
        Ok(eq_result)
    }
}

/// Linear search for small value sets (often faster for sets < 16 elements)
fn eval_small_set_linear(
    array: &ArrayRef,
    values: &[ScalarValue],
    has_null: bool,
    invert: bool,
    float_epsilon: f64,
) -> Result<BooleanArray> {
    let mut builder = BooleanBuilder::new();
    
    for i in 0..array.len() {
        if array.is_null(i) {
            builder.append_null();
        } else {
            let scalar_value = arrow_array_to_scalar(array, i)?;
            let mut found = false;
            
            // Linear search through values
            for value in values {
                if InExpr::is_scalar_null(value) {
                    continue; // Skip NULL values in search
                }
                
                if scalar_values_equal(&scalar_value, value, float_epsilon) {
                    found = true;
                    break;
                }
            }
            
            let result = if has_null && !found {
                None
            } else {
                Some(if invert { !found } else { found })
            };
            
            builder.append_option(result);
        }
    }
    
    Ok(builder.finish())
}

/// Compare scalar values with epsilon support for floats
fn scalar_values_equal(a: &ScalarValue, b: &ScalarValue, epsilon: f64) -> bool {
    match (a, b) {
        (ScalarValue::Float64(Some(a_val)), ScalarValue::Float64(Some(b_val))) => {
            (a_val - b_val).abs() < epsilon
        }
        (ScalarValue::Float32(Some(a_val)), ScalarValue::Float32(Some(b_val))) => {
            (a_val - b_val).abs() < epsilon as f32
        }
        _ => a == b,
    }
}

/// Multi-value evaluation with type-specific optimizations
fn eval_multi_value_optimized(
    array: &ArrayRef,
    int32_set: &Option<HashSet<i32>>,
    int64_set: &Option<HashSet<i64>>,
    string_set: &Option<HashSet<String>>,
    float64_sorted: &[f64],
    has_null: bool,
    invert: bool,
    float_epsilon: f64,
) -> Result<BooleanArray> {
    match array.data_type() {
        DataType::Int32 => {
            if let Some(set) = int32_set {
                // Enhanced SIMD with batch optimization
                eval_simd_or_hash_int32(array, set, has_null, invert)
            } else {
                eval_fallback_with_semantics(array, has_null, invert)
            }
        }
        DataType::Int64 => {
            if let Some(set) = int64_set {
                // SIMD-optimized path for Int64
                eval_simd_or_hash_int64(array, set, has_null, invert)
            } else {
                eval_fallback_with_semantics(array, has_null, invert)
            }
        }
        DataType::Float32 => {
            // Convert ScalarValue to f32 array for SIMD
            let float32_values: Vec<f32> = float64_sorted.iter().map(|&v| v as f32).collect();
            eval_float32_optimized(array, &float32_values, has_null, invert, float_epsilon as f32)
        }
        DataType::Float64 => {
            // Enhanced Float64 with fast SIMD support (no epsilon)
            eval_float64_optimized_fast(array, float64_sorted, has_null, invert)
        }
        DataType::Utf8 => {
            if let Some(set) = string_set {
                // Hash-based lookup for strings (O(1) per element)
                eval_hash_based_string(array, set, has_null, invert)
            } else {
                eval_fallback_with_semantics(array, has_null, invert)
            }
        }
        _ => eval_fallback_with_semantics(array, has_null, invert),
    }
}

// ==================== OPTIMIZED TYPE-SPECIFIC IMPLEMENTATIONS ====================

/// Enhanced SIMD or hash-based lookup for Int32 with batch optimization
fn eval_simd_or_hash_int32(
    array: &ArrayRef,
    hash_set: &HashSet<i32>,
    has_null: bool,
    invert: bool,
) -> Result<BooleanArray> {
    let array = array.as_any().downcast_ref::<Int32Array>().unwrap();
    
    // Only use SIMD for sufficiently large sets and arrays
    if should_use_simd(hash_set.len()) && should_use_batch_simd(array.len()) {
        #[cfg(target_feature = "avx2")]
        {
            let values_vec: Vec<i32> = hash_set.iter().cloned().collect();
            if let Ok(result) = batch_simd_in_int32(array, &values_vec, has_null, invert) {
                return Ok(result);
            }
            // Fall through to per-element SIMD if batch fails
        }
    }
    
    // Use per-element SIMD for medium-sized arrays
    if should_use_simd(hash_set.len()) {
        #[cfg(target_feature = "avx2")]
        {
            let values_vec: Vec<i32> = hash_set.iter().cloned().collect();
            if let Ok(result) = simd_in_int32(array, &values_vec, has_null, invert) {
                return Ok(result);
            }
        }
    }
    
    // Hash-based fallback
    eval_hash_based_int32(array, hash_set, has_null, invert)
}

/// Enhanced Float64 evaluation with fast SIMD support (no epsilon)
fn eval_float64_optimized_fast(
    array: &ArrayRef,
    sorted_values: &[f64],
    has_null: bool,
    invert: bool,
) -> Result<BooleanArray> {
    let array = array.as_any().downcast_ref::<Float64Array>().unwrap();
    
    // Use fast SIMD without epsilon for maximum performance
    #[cfg(target_feature = "avx2")]
    {
        if should_use_simd(sorted_values.len()) {
            if let Ok(result) = simd_in_float64_fast(array, sorted_values, has_null, invert) {
                return Ok(result);
            }
        }
    }
    
    // Binary search fallback for exact equality
    eval_float64_binary_search_exact(array, sorted_values, has_null, invert)
}

/// Enhanced Float32 evaluation with SIMD support
fn eval_float32_optimized(
    array: &ArrayRef,
    values: &[f32],
    has_null: bool,
    invert: bool,
    epsilon: f32,
) -> Result<BooleanArray> {
    let array = array.as_any().downcast_ref::<Float32Array>().unwrap();
    
    if should_use_simd(values.len()) {
        #[cfg(target_feature = "avx2")]
        {
            if let Ok(result) = simd_in_float32(array, values, has_null, invert, epsilon) {
                return Ok(result);
            }
        }
    }
    
    // Linear search with epsilon for Float32
    let mut builder = BooleanBuilder::new();
    for i in 0..array.len() {
        if array.is_null(i) {
            builder.append_null();
        } else {
            let val = array.value(i);
            let mut found = false;
            
            for &search_val in values {
                if (val - search_val).abs() < epsilon {
                    found = true;
                    break;
                }
            }
            
            let result = if has_null && !found {
                None
            } else {
                Some(if invert { !found } else { found })
            };
            
            builder.append_option(result);
        }
    }
    
    Ok(builder.finish())
}

/// Hash-based lookup for Int32
fn eval_hash_based_int32(
    array: &Int32Array,
    hash_set: &HashSet<i32>,
    has_null: bool,
    invert: bool,
) -> Result<BooleanArray> {
    let mut builder = BooleanBuilder::new();
    
    for i in 0..array.len() {
        if array.is_null(i) {
            // SQL: NULL IN (...) -> NULL
            builder.append_null();
        } else {
            let val = array.value(i);
            let found = hash_set.contains(&val);
            
            // SQL semantics with NULL handling
            let result = if has_null && !found {
                None // NULL IN (...) when not found but list has NULL
            } else {
                Some(if invert { !found } else { found })
            };
            
            builder.append_option(result);
        }
    }
    
    Ok(builder.finish())
}

/// SIMD or hash-based lookup for Int64
fn eval_simd_or_hash_int64(
    array: &ArrayRef,
    hash_set: &HashSet<i64>,
    has_null: bool,
    invert: bool,
) -> Result<BooleanArray> {
    let array = array.as_any().downcast_ref::<Int64Array>().unwrap();
    
    // Only use SIMD for sufficiently large sets
    if should_use_simd(hash_set.len()) {
        #[cfg(target_feature = "avx2")]
        {
            let values_vec: Vec<i64> = hash_set.iter().cloned().collect();
            if let Ok(result) = simd_in_int64(array, &values_vec, has_null, invert) {
                return Ok(result);
            }
            // Fall through to hash-based if SIMD fails
        }
    }
    
    // Hash-based implementation
    eval_hash_based_int64(array, hash_set, has_null, invert)
}

/// Hash-based lookup for Int64
fn eval_hash_based_int64(
    array: &Int64Array,
    hash_set: &HashSet<i64>,
    has_null: bool,
    invert: bool,
) -> Result<BooleanArray> {
    let mut builder = BooleanBuilder::new();
    
    for i in 0..array.len() {
        if array.is_null(i) {
            builder.append_null();
        } else {
            let val = array.value(i);
            let found = hash_set.contains(&val);
            
            let result = if has_null && !found {
                None
            } else {
                Some(if invert { !found } else { found })
            };
            
            builder.append_option(result);
        }
    }
    
    Ok(builder.finish())
}

/// Hash-based lookup for strings with SQL semantics
fn eval_hash_based_string(
    array: &ArrayRef,
    hash_set: &HashSet<String>,
    has_null: bool,
    invert: bool,
) -> Result<BooleanArray> {
    let array = array.as_any().downcast_ref::<StringArray>().unwrap();
    let mut builder = BooleanBuilder::new();
    
    for i in 0..array.len() {
        if array.is_null(i) {
            builder.append_null();
        } else {
            let val = array.value(i);
            let found = hash_set.contains(val);
            
            let result = if has_null && !found {
                None
            } else {
                Some(if invert { !found } else { found })
            };
            
            builder.append_option(result);
        }
    }
    
    Ok(builder.finish())
}

/// High-performance Float64 IN check without epsilon - assumes exact equality
#[cfg(target_feature = "avx2")]
fn simd_in_float64_fast(
    array: &Float64Array,
    values: &[f64],
    has_null: bool,
    invert: bool,
) -> Result<BooleanArray> {
    use std::arch::x86_64::*;
    
    let mut builder = BooleanBuilder::with_capacity(array.len());
    let values_ptr = values.as_ptr();
    let values_len = values.len();
    
    // Sort and deduplicate values for better SIMD performance
    let sorted_values = if values_len >= 16 {
        let mut sorted: Vec<f64> = values.to_vec();
        sorted.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
        sorted.dedup_by(|a, b| a == b); // Remove exact duplicates
        sorted
    } else {
        values.to_vec()
    };
    
    let sorted_ptr = sorted_values.as_ptr();
    let sorted_len = sorted_values.len();
    
    for i in 0..array.len() {
        if array.is_null(i) {
            builder.append_null();
        } else {
            let val = array.value(i);
            let mut found = false;
            
            // Process 4 values at a time with AVX2 - exact equality
            let mut j = 0;
            let simd_chunks = sorted_len / 4 * 4;
            
            while j < simd_chunks {
                unsafe {
                    let search_chunk = _mm256_loadu_pd(sorted_ptr.add(j));
                    let val_vec = _mm256_set1_pd(val);
                    
                    // Direct equality comparison - much faster than epsilon
                    let mask = _mm256_cmp_pd(val_vec, search_chunk, _CMP_EQ_OQ);
                    
                    if _mm256_movemask_pd(mask) != 0 {
                        found = true;
                        break;
                    }
                }
                j += 4;
            }
            
            // Handle remaining values with binary search for exact equality
            if !found && j < sorted_len {
                found = sorted_values[j..].binary_search_by(|probe| {
                    probe.partial_cmp(&val).unwrap_or(std::cmp::Ordering::Equal)
                }).is_ok();
            }
            
            let result = if has_null && !found {
                None
            } else {
                Some(if invert { !found } else { found })
            };
            
            builder.append_option(result);
        }
    }
    
    Ok(builder.finish())
}

/// Improved Float64 binary search with exact equality for maximum performance
fn eval_float64_binary_search_exact(
    array: &Float64Array,
    sorted_values: &[f64],
    has_null: bool,
    invert: bool,
) -> Result<BooleanArray> {
    let mut builder = BooleanBuilder::new();
    
    for i in 0..array.len() {
        if array.is_null(i) {
            builder.append_null();
        } else {
            let val = array.value(i);
            let found = sorted_values.binary_search_by(|probe| {
                probe.partial_cmp(&val).unwrap_or(std::cmp::Ordering::Equal)
            }).is_ok();
            
            let result = if has_null && !found {
                None
            } else {
                Some(if invert { !found } else { found })
            };
            
            builder.append_option(result);
        }
    }
    
    Ok(builder.finish())
}

/// Fallback with proper SQL semantics
fn eval_fallback_with_semantics(
    array: &ArrayRef,
    has_null: bool,
    invert: bool,
) -> Result<BooleanArray> {
    let mut builder = BooleanBuilder::new();
    
    // For unsupported types or when we need full SQL semantics
    for i in 0..array.len() {
        if array.is_null(i) {
            builder.append_null();
        } else {
            // Return NULL when list has NULL (SQL semantics)
            builder.append_option(if has_null { None } else { Some(invert) });
        }
    }
    
    Ok(builder.finish())
}

// ==================== SIMD IMPLEMENTATIONS ====================

/// SIMD-optimized IN check for Int32 using AVX2
#[cfg(target_feature = "avx2")]
fn simd_in_int32(
    array: &Int32Array,
    values: &[i32],
    has_null: bool,
    invert: bool,
) -> Result<BooleanArray> {
    use std::arch::x86_64::*;
    
    let mut builder = BooleanBuilder::new();
    let values_ptr = values.as_ptr();
    let values_len = values.len();
    
    // Ensure we have enough values for SIMD to be beneficial
    if values_len < 8 {
        return Err(crate::error::VelocityError::Internal(
            "SIMD requires at least 8 values for Int32".to_string()
        ));
    }
    
    for i in 0..array.len() {
        if array.is_null(i) {
            builder.append_null();
        } else {
            let val = array.value(i);
            let mut found = false;
            
            // Process 8 values at a time with AVX2
            let mut j = 0;
            let simd_chunks = values_len / 8 * 8; // Multiple of 8
            
            while j < simd_chunks {
                unsafe {
                    // Debug assertion for bounds checking
                    debug_assert!(j + 8 <= values_len, "SIMD access out of bounds");
                    
                    // _mm256_loadu_si256 is correct for unaligned access
                    let search_chunk = _mm256_loadu_si256(values_ptr.add(j) as *const __m256i);
                    let val_vec = _mm256_set1_epi32(val);
                    let mask = _mm256_cmpeq_epi32(val_vec, search_chunk);
                    if _mm256_movemask_epi8(mask) != 0 {
                        found = true;
                        break;
                    }
                }
                j += 8;
            }
            
            // Handle remaining values (not multiple of 8)
            if !found {
                for &search_val in &values[j..] {
                    if val == search_val {
                        found = true;
                        break;
                    }
                }
            }
            
            // SQL semantics with NULL handling
            let result = if has_null && !found {
                None
            } else {
                Some(if invert { !found } else { found })
            };
            
            builder.append_option(result);
        }
    }
    
    Ok(builder.finish())
}

/// SIMD-optimized IN check for Int64 using AVX2
#[cfg(target_feature = "avx2")]
fn simd_in_int64(
    array: &Int64Array,
    values: &[i64],
    has_null: bool,
    invert: bool,
) -> Result<BooleanArray> {
    use std::arch::x86_64::*;
    
    let mut builder = BooleanBuilder::new();
    let values_ptr = values.as_ptr();
    let values_len = values.len();
    
    // Ensure we have enough values for SIMD to be beneficial
    if values_len < 4 {
        return Err(crate::error::VelocityError::Internal(
            "SIMD requires at least 4 values for Int64".to_string()
        ));
    }
    
    for i in 0..array.len() {
        if array.is_null(i) {
            builder.append_null();
        } else {
            let val = array.value(i);
            let mut found = false;
            
            // Process 4 values at a time with AVX2 (64-bit values)
            let mut j = 0;
            let simd_chunks = values_len / 4 * 4; // Multiple of 4
            
            while j < simd_chunks {
                unsafe {
                    // Debug assertion for bounds checking
                    debug_assert!(j + 4 <= values_len, "SIMD access out of bounds");
                    
                    let search_chunk = _mm256_loadu_si256(values_ptr.add(j) as *const __m256i);
                    let val_vec = _mm256_set1_epi64x(val);
                    let mask = _mm256_cmpeq_epi64(val_vec, search_chunk);
                    if _mm256_movemask_epi8(mask) != 0 {
                        found = true;
                        break;
                    }
                }
                j += 4;
            }
            
            // Handle remaining values (not multiple of 4)
            if !found {
                for &search_val in &values[j..] {
                    if val == search_val {
                        found = true;
                        break;
                    }
                }
            }
            
            // SQL semantics with NULL handling
            let result = if has_null && !found {
                None
            } else {
                Some(if invert { !found } else { found })
            };
            
            builder.append_option(result);
        }
    }
    
    Ok(builder.finish())
}

/// SIMD-optimized IN check for Float32 using AVX2
#[cfg(target_feature = "avx2")]
fn simd_in_float32(
    array: &Float32Array,
    values: &[f32],
    has_null: bool,
    invert: bool,
    epsilon: f32,
) -> Result<BooleanArray> {
    use std::arch::x86_64::*;
    
    let mut builder = BooleanBuilder::new();
    let values_ptr = values.as_ptr();
    let values_len = values.len();
    
    // Ensure we have enough values for SIMD to be beneficial
    if values_len < 8 {
        return Err(crate::error::VelocityError::Internal(
            "SIMD requires at least 8 values for Float32".to_string()
        ));
    }
    
    let epsilon_vec = _mm256_set1_ps(epsilon);
    
    for i in 0..array.len() {
        if array.is_null(i) {
            builder.append_null();
        } else {
            let val = array.value(i);
            let mut found = false;
            
            // Process 8 values at a time with AVX2
            let mut j = 0;
            let simd_chunks = values_len / 8 * 8;
            
            while j < simd_chunks {
                unsafe {
                    debug_assert!(j + 8 <= values_len, "SIMD access out of bounds");
                    
                    let search_chunk = _mm256_loadu_ps(values_ptr.add(j));
                    let val_vec = _mm256_set1_ps(val);
                    
                    // Calculate absolute difference: |val - search_val|
                    let diff = _mm256_sub_ps(val_vec, search_chunk);
                    let abs_diff = _mm256_andnot_ps(_mm256_set1_ps(-0.0), diff); // Mask out sign bit
                    
                    // Compare with epsilon: abs_diff < epsilon
                    let mask = _mm256_cmp_ps(abs_diff, epsilon_vec, _CMP_LT_OQ);
                    
                    if _mm256_movemask_ps(mask) != 0 {
                        found = true;
                        break;
                    }
                }
                j += 8;
            }
            
            // Handle remaining values
            if !found {
                for &search_val in &values[j..] {
                    if (val - search_val).abs() < epsilon {
                        found = true;
                        break;
                    }
                }
            }
            
            let result = if has_null && !found {
                None
            } else {
                Some(if invert { !found } else { found })
            };
            
            builder.append_option(result);
        }
    }
    
    Ok(builder.finish())
}

// ==================== BATCH-LEVEL VECTORIZATION ====================

/// Batch-level SIMD for Int32 - processes multiple array elements simultaneously
#[cfg(target_feature = "avx2")]
fn batch_simd_in_int32(
    array: &Int32Array,
    values: &[i32],
    has_null: bool,
    invert: bool,
) -> Result<BooleanArray> {
    use std::arch::x86_64::*;
    
    let mut builder = BooleanBuilder::with_capacity(array.len());
    let values_ptr = values.as_ptr();
    let values_len = values.len();
    
    if values_len < 8 {
        return eval_hash_based_int32(array, &values.iter().cloned().collect(), has_null, invert);
    }
    
    let mut i = 0;
    let array_len = array.len();
    
    // Process 8 array elements at a time
    while i + 8 <= array_len {
        // Check if any of the next 8 elements are NULL
        let mut any_null = false;
        for j in 0..8 {
            if array.is_null(i + j) {
                any_null = true;
                break;
            }
        }
        
        if any_null {
            // Handle NULL elements individually
            for j in 0..8 {
                if array.is_null(i + j) {
                    builder.append_null();
                } else {
                    let val = array.value(i + j);
                    let found = unsafe { simd_contains_value_i32(values_ptr, values_len, val) };
                    
                    let result = if has_null && !found {
                        None
                    } else {
                        Some(if invert { !found } else { found })
                    };
                    
                    builder.append_option(result);
                }
            }
        } else {
            // All 8 elements are non-NULL, process with batch SIMD
            unsafe {
                let mut results = [false; 8];
                
                // Load 8 array values
                let array_chunk = _mm256_loadu_si256(array.value_slice(i, 8).as_ptr() as *const __m256i);
                
                // Check each value against the value set
                for k in 0..8 {
                    // Extract each element from the SIMD register
                    let val = _mm256_extract_epi32(array_chunk, k as i32);
                    results[k] = simd_contains_value_i32(values_ptr, values_len, val);
                }
                
                // Build results with SQL semantics
                for k in 0..8 {
                    let result = if has_null && !results[k] {
                        None
                    } else {
                        Some(if invert { !results[k] } else { results[k] })
                    };
                    builder.append_option(result);
                }
            }
        }
        
        i += 8;
    }
    
    // Handle remaining elements
    for idx in i..array_len {
        if array.is_null(idx) {
            builder.append_null();
        } else {
            let val = array.value(idx);
            let found = unsafe { simd_contains_value_i32(values_ptr, values_len, val) };
            
            let result = if has_null && !found {
                None
            } else {
                Some(if invert { !found } else { found })
            };
            
            builder.append_option(result);
        }
    }
    
    Ok(builder.finish())
}

/// Helper function for SIMD value containment check
#[cfg(target_feature = "avx2")]
unsafe fn simd_contains_value_i32(values_ptr: *const i32, values_len: usize, target: i32) -> bool {
    use std::arch::x86_64::*;
    
    let mut j = 0;
    let simd_chunks = values_len / 8 * 8;
    
    while j < simd_chunks {
        let search_chunk = _mm256_loadu_si256(values_ptr.add(j) as *const __m256i);
        let val_vec = _mm256_set1_epi32(target);
        let mask = _mm256_cmpeq_epi32(val_vec, search_chunk);
        
        if _mm256_movemask_epi8(mask) != 0 {
            return true;
        }
        j += 8;
    }
    
    // Handle remaining values
    for k in j..values_len {
        if *values_ptr.add(k) == target {
            return true;
        }
    }
    
    false
}

// ==================== RUNTIME SIMD DETECTION ====================

/// Runtime SIMD detection wrapper for Int32
#[cfg(target_feature = "avx2")]
fn simd_in_int32_runtime(
    array: &Int32Array,
    values: &[i32],
    has_null: bool,
    invert: bool,
) -> Result<BooleanArray> {
    // Runtime AVX2 detection
    if is_x86_feature_detected!("avx2") && should_use_simd(values.len()) {
        unsafe { simd_in_int32_avx2(array, values, has_null, invert) }
    } else {
        simd_in_int32_fallback(array, values, has_null, invert)
    }
}

#[cfg(target_feature = "avx2")]
#[target_feature(enable = "avx2")]
unsafe fn simd_in_int32_avx2(
    array: &Int32Array,
    values: &[i32],
    has_null: bool,
    invert: bool,
) -> Result<BooleanArray> {
    simd_in_int32(array, values, has_null, invert)
}

#[cfg(target_feature = "avx2")]
fn simd_in_int32_fallback(
    array: &Int32Array,
    values: &[i32],
    has_null: bool,
    invert: bool,
) -> Result<BooleanArray> {
    let mut builder = BooleanBuilder::new();
    
    for i in 0..array.len() {
        if array.is_null(i) {
            builder.append_null();
        } else {
            let val = array.value(i);
            let found = values.contains(&val);
            
            let result = if has_null && !found {
                None
            } else {
                Some(if invert { !found } else { found })
            };
            
            builder.append_option(result);
        }
    }
    
    Ok(builder.finish())
}

// ==================== HELPER FUNCTIONS ====================

fn scalar_to_array_of_type(scalar: &ScalarValue, data_type: &DataType, len: usize) -> Result<ArrayRef> {
    match (scalar, data_type) {
        (ScalarValue::Int32(Some(v)), DataType::Int32) => {
            Ok(Arc::new(Int32Array::from_value(*v, len)))
        }
        (ScalarValue::Int64(Some(v)), DataType::Int64) => {
            Ok(Arc::new(Int64Array::from_value(*v, len)))
        }
        (ScalarValue::Float64(Some(v)), DataType::Float64) => {
            Ok(Arc::new(Float64Array::from_value(*v, len)))
        }
        (ScalarValue::Utf8(Some(v)), DataType::Utf8) => {
            Ok(Arc::new(StringArray::from(vec![v.as_str(); len])))
        }
        (ScalarValue::Boolean(Some(v)), DataType::Boolean) => {
            Ok(Arc::new(BooleanArray::from(vec![*v; len])))
        }
        _ => Err(crate::error::VelocityError::Internal(
            format!("Type mismatch: cannot convert {:?} to array of type {:?}", scalar, data_type)
        )),
    }
}

/// Convert an Arrow array element to ScalarValue
fn arrow_array_to_scalar(array: &ArrayRef, index: usize) -> Result<ScalarValue> {
    match array.data_type() {
        DataType::Int32 => {
            let array = array.as_any().downcast_ref::<Int32Array>().unwrap();
            Ok(ScalarValue::Int32(if array.is_null(index) { None } else { Some(array.value(index)) }))
        }
        DataType::Int64 => {
            let array = array.as_any().downcast_ref::<Int64Array>().unwrap();
            Ok(ScalarValue::Int64(if array.is_null(index) { None } else { Some(array.value(index)) }))
        }
        DataType::Float64 => {
            let array = array.as_any().downcast_ref::<Float64Array>().unwrap();
            Ok(ScalarValue::Float64(if array.is_null(index) { None } else { Some(array.value(index)) }))
        }
        DataType::Utf8 => {
            let array = array.as_any().downcast_ref::<StringArray>().unwrap();
            Ok(ScalarValue::Utf8(if array.is_null(index) { None } else { Some(array.value(index).to_string()) }))
        }
        DataType::Boolean => {
            let array = array.as_any().downcast_ref::<BooleanArray>().unwrap();
            Ok(ScalarValue::Boolean(if array.is_null(index) { None } else { Some(array.value(index)) }))
        }
        _ => Err(crate::error::VelocityError::Internal(
            format!("Unsupported data type for scalar conversion: {:?}", array.data_type())
        )),
    }
}

// ==================== PERFORMANCE OPTIMIZATION HELPERS ====================

/// Determine if batch-level SIMD should be used
fn should_use_batch_simd(array_len: usize) -> bool {
    // Use batch SIMD for sufficiently large arrays
    array_len >= 64
}

/// Determine if SIMD should be used based on value set size
fn should_use_simd(values_len: usize) -> bool {
    // Use SIMD only for sufficiently large sets
    values_len >= 16
}

// ==================== PHYSICAL EXPRESSION IMPLEMENTATIONS ====================

impl PhysicalExpr for InExpr {
    fn evaluate(&self, batch: &RecordBatch) -> Result<ColumnarValue> {
        self.evaluate_vectorized(batch)
    }

    fn data_type(&self, _input_schema: &SchemaRef) -> Result<DataType> {
        Ok(DataType::Boolean)
    }

    fn children(&self) -> Vec<Arc<dyn PhysicalExpr>> {
        vec![Arc::clone(&self.expr)]
    }

    fn to_string(&self) -> String {
        format!("In({} IN {:?})", self.expr.to_string(), self.values)
    }
}

impl VectorizedPhysicalExpr for InExpr {
    fn evaluate_vectorized(&self, batch: &RecordBatch) -> Result<ColumnarValue> {
        let value = self.expr.evaluate(batch)?;
        
        match value {
            ColumnarValue::Array(array) => {
                let result = eval_in_array(
                    &array, 
                    &self.values,
                    &self.int32_set,
                    &self.int64_set, 
                    &self.string_set,
                    &self.float64_sorted,
                    self.has_null,
                    false, // invert = false for IN
                    self.float_epsilon,
                )?;
                Ok(ColumnarValue::Array(Arc::new(result)))
            }
            ColumnarValue::Scalar(scalar) => {
                let result = self.contains_value_sql(&scalar);
                Ok(ColumnarValue::Scalar(ScalarValue::Boolean(result)))
            }
        }
    }
}

impl PhysicalExpr for NotInExpr {
    fn evaluate(&self, batch: &RecordBatch) -> Result<ColumnarValue> {
        self.evaluate_vectorized(batch)
    }

    fn data_type(&self, _input_schema: &SchemaRef) -> Result<DataType> {
        Ok(DataType::Boolean)
    }

    fn children(&self) -> Vec<Arc<dyn PhysicalExpr>> {
        vec![Arc::clone(&self.expr)]
    }

    fn to_string(&self) -> String {
        format!("NotIn({} NOT IN {:?})", self.expr.to_string(), self.values)
    }
}

impl VectorizedPhysicalExpr for NotInExpr {
    fn evaluate_vectorized(&self, batch: &RecordBatch) -> Result<ColumnarValue> {
        let value = self.expr.evaluate(batch)?;
        
        match value {
            ColumnarValue::Array(array) => {
                let result = eval_in_array(
                    &array, 
                    &self.values,
                    &self.int32_set,
                    &self.int64_set, 
                    &self.string_set,
                    &self.float64_sorted,
                    self.has_null,
                    true, // invert = true for NOT IN
                    self.float_epsilon,
                )?;
                Ok(ColumnarValue::Array(Arc::new(result)))
            }
            ColumnarValue::Scalar(scalar) => {
                let result = self.not_contains_value_sql(&scalar);
                Ok(ColumnarValue::Scalar(ScalarValue::Boolean(result)))
            }
        }
    }
}