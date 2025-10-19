// // use arrow::array::{Array, PrimitiveArray, BooleanArray};
// // use arrow::datatypes::ArrowPrimitiveType;
// // use arrow::compute::filter;
// // use datafusion::error::{DataFusionError, Result};

// // /// SIMD-optimized array operations
// // pub struct SimdArrays;

// // impl SimdArrays {
// //     /// SIMD filter on primitive arrays - simplified version using Arrow's implementation
// //     pub fn filter_primitive_simd<T>(
// //         array: &PrimitiveArray<T>,
// //         filter_mask: &BooleanArray,
// //     ) -> Result<PrimitiveArray<T>>
// //     where
// //         T: ArrowPrimitiveType,
// //     {
// //         // Use Arrow's implementation as fallback for now
// //         Ok(filter::filter(array, filter_mask)?)
// //     }
// // }

// // /// SIMD-optimized comparison operations
// // pub struct SimdComparisons;

// // impl SimdComparisons {
// //     /// Compare two primitive arrays - fallback to scalar for now
// //     pub fn compare_arrays_simd<T>(
// //         left: &PrimitiveArray<T>,
// //         right: &PrimitiveArray<T>,
// //         op: &str,
// //     ) -> Result<BooleanArray>
// //     where
// //         T: ArrowPrimitiveType,
// //         T::Native: PartialOrd,
// //     {
// //         if left.len() != right.len() {
// //             return Err(DataFusionError::Internal(
// //                 "Arrays must have same length for comparison".to_string()
// //             ));
// //         }
        
// //         // Fallback to scalar comparison for now
// //         Self::compare_arrays_scalar(left, right, op)
// //     }
    
// //     /// Scalar fallback for array comparisons
// //     fn compare_arrays_scalar<T>(
// //         left: &PrimitiveArray<T>,
// //         right: &PrimitiveArray<T>,
// //         op: &str,
// //     ) -> Result<BooleanArray>
// //     where
// //         T: ArrowPrimitiveType,
// //         T::Native: PartialOrd,
// //     {
// //         use arrow::array::BooleanBuilder;
// //         let mut builder = BooleanBuilder::with_capacity(left.len());
        
// //         for i in 0..left.len() {
// //             let result = match op {
// //                 "gt" => left.value(i) > right.value(i),
// //                 "lt" => left.value(i) < right.value(i),
// //                 "eq" => left.value(i) == right.value(i),
// //                 "neq" => left.value(i) != right.value(i),
// //                 _ => return Err(DataFusionError::NotImplemented(
// //                     format!("Operation '{}' not supported", op)
// //                 )),
// //             };
// //             builder.append_value(result);
// //         }
        
// //         Ok(builder.finish())
// //     }
// // }

// use arrow::array::{PrimitiveArray, BooleanArray};
// use arrow::datatypes::ArrowPrimitiveType;
// use arrow::compute::kernels::filter;
// use datafusion::error::{DataFusionError, Result};

// /// SIMD-optimized array operations
// pub struct SimdArrays;

// impl SimdArrays {
//     /// SIMD filter on primitive arrays - simplified version using Arrow's implementation
//     pub fn filter_primitive_simd<T>(
//         array: &PrimitiveArray<T>,
//         filter_mask: &BooleanArray,
//     ) -> Result<PrimitiveArray<T>>
//     where
//         T: ArrowPrimitiveType,
//     {
//         // Use Arrow's implementation as fallback for now
//         let filtered = filter::filter(array, filter_mask)?;
        
//         // Downcast the result to the specific primitive array type
//         filtered
//             .as_any()
//             .downcast_ref::<PrimitiveArray<T>>()
//             .ok_or_else(|| DataFusionError::Internal("Failed to downcast filtered array".to_string()))
//             .map(|arr| arr.clone())
//     }
// }

// /// SIMD-optimized comparison operations
// pub struct SimdComparisons;

// impl SimdComparisons {
//     /// Compare two primitive arrays - fallback to scalar for now
//     pub fn compare_arrays_simd<T>(
//         left: &PrimitiveArray<T>,
//         right: &PrimitiveArray<T>,
//         op: &str,
//     ) -> Result<BooleanArray>
//     where
//         T: ArrowPrimitiveType,
//         T::Native: PartialOrd,
//     {
//         if left.len() != right.len() {
//             return Err(DataFusionError::Internal(
//                 "Arrays must have same length for comparison".to_string()
//             ));
//         }
        
//         // Fallback to scalar comparison for now
//         Self::compare_arrays_scalar(left, right, op)
//     }
    
//     /// Scalar fallback for array comparisons
//     fn compare_arrays_scalar<T>(
//         left: &PrimitiveArray<T>,
//         right: &PrimitiveArray<T>,
//         op: &str,
//     ) -> Result<BooleanArray>
//     where
//         T: ArrowPrimitiveType,
//         T::Native: PartialOrd,
//     {
//         use arrow::array::BooleanBuilder;
//         let mut builder = BooleanBuilder::with_capacity(left.len());
        
//         for i in 0..left.len() {
//             let result = match op {
//                 "gt" => left.value(i) > right.value(i),
//                 "lt" => left.value(i) < right.value(i),
//                 "eq" => left.value(i) == right.value(i),
//                 "neq" => left.value(i) != right.value(i),
//                 _ => return Err(DataFusionError::NotImplemented(
//                     format!("Operation '{}' not supported", op)
//                 )),
//             };
//             builder.append_value(result);
//         }
        
//         Ok(builder.finish())
//     }
// }