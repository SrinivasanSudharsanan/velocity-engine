use std::pin::Pin;
use std::sync::Arc;
use std::task::{Context, Poll};
use futures::stream::{Stream, StreamExt};
use arrow::{record_batch::RecordBatch, array::{BooleanArray, Array}, datatypes::SchemaRef};
use arrow::compute::filter_record_batch;
use arrow::util::bit_util;

use crate::{Result, TaskContext};
use crate::execution_plan::{ExecutionPlan, RecordBatchStream, SendableRecordBatchStream};
use crate::expressions::PhysicalExpr;

#[derive(Clone)]
pub struct VelocityFilter {
    predicate: Arc<dyn PhysicalExpr>,
    input: Arc<dyn ExecutionPlan>,
}

impl VelocityFilter {
    pub fn try_new(
        predicate: Arc<dyn PhysicalExpr>,
        input: Arc<dyn ExecutionPlan>,
    ) -> Result<Self> {
        let predicate_type = predicate.data_type(&input.schema())?;
        if predicate_type != arrow::datatypes::DataType::Boolean {
            return Err(crate::error::VelocityError::Plan(format!(
                "Filter predicate must return boolean, got {:?}",
                predicate_type
            )));
        }

        Ok(Self { predicate, input })
    }

    pub fn predicate(&self) -> &Arc<dyn PhysicalExpr> {
        &self.predicate
    }

    pub fn input(&self) -> &Arc<dyn ExecutionPlan> {
        &self.input
    }

    /// Vectorized batch filtering using Arrow kernels
    fn filter_batch_vectorized(
        batch: &RecordBatch,
        predicate: &Arc<dyn PhysicalExpr>,
    ) -> Result<Option<RecordBatch>> {
        let predicate_result = predicate.evaluate(batch)?;
        
        let boolean_array = match predicate_result {
            crate::expressions::ColumnarValue::Array(array) => {
                array
                    .as_any()
                    .downcast_ref::<BooleanArray>()
                    .ok_or_else(|| {
                        crate::error::VelocityError::Internal("Predicate must evaluate to boolean array".to_string())
                    })?
                    .clone()
            }
            crate::expressions::ColumnarValue::Scalar(scalar) => {
                // Handle scalar case efficiently - create constant array
                match scalar {
                    crate::expressions::ScalarValue::Boolean(Some(true)) => {
                        // All rows match - return original batch
                        return Ok(Some(batch.clone()));
                    }
                    crate::expressions::ScalarValue::Boolean(Some(false)) => {
                        // No rows match - return empty
                        return Ok(None);
                    }
                    crate::expressions::ScalarValue::Boolean(None) => {
                        // NULL scalar - treat as all false for now
                        return Ok(None);
                    }
                    _ => {
                        return Err(crate::error::VelocityError::Internal(
                            "Predicate must evaluate to boolean".to_string(),
                        ))
                    }
                }
            }
        };
        
        // ==================== OPTIMIZED BITMAP CHECK ====================
        let any_true = Self::has_any_true(&boolean_array);
        if !any_true {
            return Ok(None);
        }
        
        // ==================== ARROW KERNEL FILTERING ====================
        let filtered_batch = filter_record_batch(batch, &boolean_array)?;
        Ok(Some(filtered_batch))
    }

    /// Efficient bitmap-level check for any true values - Arrow 56.2 compatible
/// Fully vectorized check for any true values using 64-bit chunks
/// Truly vectorized check using 64-bit word operations
fn has_any_true(boolean_array: &BooleanArray) -> bool {
    let len = boolean_array.len();
    
    // Early exit for all-null case
    if boolean_array.null_count() == len {
        return false;
    }

    let values_data = boolean_array.values().values();
    let nulls_data = boolean_array.nulls().map(|n| n.buffer().as_slice());

    // Calculate byte boundaries
    let full_bytes = len / 8;
    let remainder_bits = len % 8;

    // Check full bytes first (fast path)
    for byte_idx in 0..full_bytes {
        let byte_val = values_data[byte_idx];
        
        // Apply null mask if needed
        if let Some(nulls) = nulls_data {
            let null_byte = nulls[byte_idx];
            if (byte_val & null_byte) != 0 {
                return true;
            }
        } else if byte_val != 0 {
            return true;
        }
    }

    // Check remaining bits
    if remainder_bits > 0 {
        let last_byte = values_data[full_bytes];
        let mask = (1 << remainder_bits) - 1;
        let byte_val = last_byte & mask;
        
        if let Some(nulls) = nulls_data {
            let null_byte = nulls[full_bytes] & mask;
            if (byte_val & null_byte) != 0 {
                return true;
            }
        } else if byte_val != 0 {
            return true;
        }
    }

    false
}
    /// Fallback method for compatibility
    fn filter_batch(
        batch: &RecordBatch,
        predicate: &Arc<dyn PhysicalExpr>,
    ) -> Result<Option<RecordBatch>> {
        Self::filter_batch_vectorized(batch, predicate)
    }
}

impl ExecutionPlan for VelocityFilter {
    fn execute(&self, partition: usize, context: Arc<TaskContext>) -> Result<SendableRecordBatchStream> {
        let input_stream = self.input.execute(partition, context)?;
        
        Ok(Box::pin(VelocityFilterStream {
            schema: self.schema(),
            predicate: Arc::clone(&self.predicate),
            input: input_stream,
        }))
    }

    fn schema(&self) -> SchemaRef {
        self.input.schema()
    }

    fn children(&self) -> Vec<Arc<dyn ExecutionPlan>> {
        vec![Arc::clone(&self.input)]
    }
}

impl crate::operators::Operator for VelocityFilter {
    fn name(&self) -> &str {
        "VelocityFilter"
    }
}

struct VelocityFilterStream {
    schema: SchemaRef,
    predicate: Arc<dyn PhysicalExpr>,
    input: SendableRecordBatchStream,
}

impl Stream for VelocityFilterStream {
    type Item = Result<RecordBatch>;

    fn poll_next(mut self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Option<Self::Item>> {
        loop {
            match self.input.poll_next_unpin(cx) {
                Poll::Ready(Some(Ok(batch))) => {
                    match VelocityFilter::filter_batch_vectorized(&batch, &self.predicate) {
                        Ok(Some(filtered_batch)) => return Poll::Ready(Some(Ok(filtered_batch))),
                        Ok(None) => continue,
                        Err(e) => return Poll::Ready(Some(Err(e))),
                    }
                }
                Poll::Ready(Some(Err(e))) => return Poll::Ready(Some(Err(e))),
                Poll::Ready(None) => return Poll::Ready(None),
                Poll::Pending => return Poll::Pending,
            }
        }
    }
}

impl RecordBatchStream for VelocityFilterStream {
    fn schema(&self) -> SchemaRef {
        self.schema.clone()
    }
}

// ==================== SIMPLIFIED VECTORIZED EXPRESSION TRAIT ====================

/// Extension trait for vectorized expression evaluation
pub trait VectorizedPhysicalExpr: PhysicalExpr {
    fn evaluate_vectorized(&self, batch: &RecordBatch) -> Result<crate::expressions::ColumnarValue>;
}

// ==================== COMPATIBILITY LAYER ====================

// impl<T> VectorizedPhysicalExpr for T 
// where 
//     T: PhysicalExpr + Send + Sync,
// {
//     fn evaluate_vectorized(&self, batch: &RecordBatch) -> Result<crate::expressions::ColumnarValue> {
//         self.evaluate(batch)
//     }
// }

// ==================== UTILITY FUNCTION FOR SCALAR TO ARRAY ====================

/// Helper to convert ScalarValue to array of specified size
pub fn scalar_to_array(scalar: &crate::expressions::ScalarValue, size: usize) -> Result<arrow::array::ArrayRef> {
    use arrow::array::{BooleanArray, Int32Array, Int64Array, Float32Array, Float64Array, StringArray};
    
    match scalar {
        crate::expressions::ScalarValue::Boolean(Some(val)) => {
            let array = BooleanArray::from(vec![*val; size]);
            Ok(Arc::new(array))
        }
        crate::expressions::ScalarValue::Int32(Some(val)) => {
            let array = Int32Array::from(vec![*val; size]);
            Ok(Arc::new(array))
        }
        crate::expressions::ScalarValue::Int64(Some(val)) => {
            let array = Int64Array::from(vec![*val; size]);
            Ok(Arc::new(array))
        }
        crate::expressions::ScalarValue::Float32(Some(val)) => {
            let array = Float32Array::from(vec![*val; size]);
            Ok(Arc::new(array))
        }
        crate::expressions::ScalarValue::Float64(Some(val)) => {
            let array = Float64Array::from(vec![*val; size]);
            Ok(Arc::new(array))
        }
        crate::expressions::ScalarValue::Utf8(Some(val)) => {
            let array = StringArray::from(vec![val.as_str(); size]);
            Ok(Arc::new(array))
        }
        _ => Err(crate::error::VelocityError::Internal(
            format!("Unsupported scalar type for vectorized conversion: {:?}", scalar)
        )),
    }
}