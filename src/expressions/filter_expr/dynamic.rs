use std::sync::Arc;
use crate::{Result, datatypes::SchemaRef};
use crate::expressions::{PhysicalExpr, ColumnarValue};
use crate::operators::VectorizedPhysicalExpr;
use arrow::{datatypes::DataType, record_batch::RecordBatch};

pub struct DynamicFilterExpr {
    func: Arc<dyn Fn(&RecordBatch) -> Result<arrow::array::BooleanArray> + Send + Sync>,
}

impl DynamicFilterExpr {
    pub fn new(func: Arc<dyn Fn(&RecordBatch) -> Result<arrow::array::BooleanArray> + Send + Sync>) -> Self {
        Self { func }
    }

    /// Create a dynamic filter from a vectorized comparison
    pub fn from_comparison<F>(compare_fn: F) -> Self 
    where
        F: Fn(&RecordBatch) -> Result<arrow::array::BooleanArray> + Send + Sync + 'static,
    {
        Self {
            func: Arc::new(compare_fn),
        }
    }

    /// Create a dynamic filter that uses Arrow kernels internally
    pub fn vectorized_comparison(
        left_col: String,
        right_col: String,
        op: ComparisonOp,
    ) -> Self {
        let func = move |batch: &RecordBatch| -> Result<arrow::array::BooleanArray> {
            use arrow::compute::kernels::cmp::{gt, gt_eq, lt, lt_eq, eq, neq};
            
            let left_array = batch
                .column_by_name(&left_col)
                .ok_or_else(|| crate::error::VelocityError::Internal(format!("Column {} not found", left_col)))?;
            
            let right_array = batch
                .column_by_name(&right_col)
                .ok_or_else(|| crate::error::VelocityError::Internal(format!("Column {} not found", right_col)))?;

            let result = match op {
                ComparisonOp::Gt => gt(left_array, right_array)?,
                ComparisonOp::GtEq => gt_eq(left_array, right_array)?,
                ComparisonOp::Lt => lt(left_array, right_array)?,
                ComparisonOp::LtEq => lt_eq(left_array, right_array)?,
                ComparisonOp::Eq => eq(left_array, right_array)?,
                ComparisonOp::Neq => neq(left_array, right_array)?,
            };

            Ok(result)
        };

        Self::new(Arc::new(func))
    }
}

#[derive(Debug, Clone, Copy)]
pub enum ComparisonOp {
    Gt,
    GtEq,
    Lt,
    LtEq,
    Eq,
    Neq,
}

impl std::fmt::Debug for DynamicFilterExpr {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "DynamicFilterExpr")
    }
}

impl Clone for DynamicFilterExpr {
    fn clone(&self) -> Self {
        Self {
            func: Arc::clone(&self.func),
        }
    }
}

impl PhysicalExpr for DynamicFilterExpr {
    fn evaluate(&self, batch: &RecordBatch) -> Result<ColumnarValue> {
        // Use vectorized evaluation by default
        self.evaluate_vectorized(batch)
    }

    fn data_type(&self, _input_schema: &SchemaRef) -> Result<DataType> {
        Ok(DataType::Boolean)
    }

    fn to_string(&self) -> String {
        "DynamicFilter()".to_string()
    }
}

impl VectorizedPhysicalExpr for DynamicFilterExpr {
    fn evaluate_vectorized(&self, batch: &RecordBatch) -> Result<ColumnarValue> {
        let result = (self.func)(batch)?;
        Ok(ColumnarValue::Array(Arc::new(result)))
    }
}