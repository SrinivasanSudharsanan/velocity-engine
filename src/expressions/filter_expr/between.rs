use std::sync::Arc;
use crate::{Result, datatypes::SchemaRef};
use crate::expressions::{PhysicalExpr, ColumnarValue, ScalarValue};
// Import from operators where we defined the trait
use crate::operators::VectorizedPhysicalExpr;
use arrow::{datatypes::DataType, record_batch::RecordBatch, array::*};
// CORRECT Arrow imports
use arrow::compute::kernels::boolean;
use arrow::compute::kernels::cmp::{gt_eq, lt_eq};

#[derive(Debug, Clone)]
pub struct BetweenExpr {
    expr: Arc<dyn PhysicalExpr>,
    lower: ScalarValue,
    upper: ScalarValue,
}

impl BetweenExpr {
    pub fn new(expr: Arc<dyn PhysicalExpr>, lower: ScalarValue, upper: ScalarValue) -> Self {
        Self { expr, lower, upper }
    }

    /// Convert scalar bounds to arrays of the same size as input
    fn bounds_to_arrays(&self, array: &ArrayRef, len: usize) -> Result<(ArrayRef, ArrayRef)> {
        let lower_array = match &self.lower {
            ScalarValue::Int32(Some(v)) => Arc::new(Int32Array::from_value(*v, len)) as ArrayRef,
            ScalarValue::Int64(Some(v)) => Arc::new(Int64Array::from_value(*v, len)) as ArrayRef,
            ScalarValue::Float64(Some(v)) => Arc::new(Float64Array::from_value(*v, len)) as ArrayRef,
            ScalarValue::Int32(None) => Arc::new(Int32Array::new_null(len)) as ArrayRef,
            ScalarValue::Int64(None) => Arc::new(Int64Array::new_null(len)) as ArrayRef,
            ScalarValue::Float64(None) => Arc::new(Float64Array::new_null(len)) as ArrayRef,
            _ => return Err(crate::error::VelocityError::NotSupported(
                format!("Unsupported lower bound type: {:?}", self.lower)
            )),
        };

        let upper_array = match &self.upper {
            ScalarValue::Int32(Some(v)) => Arc::new(Int32Array::from_value(*v, len)) as ArrayRef,
            ScalarValue::Int64(Some(v)) => Arc::new(Int64Array::from_value(*v, len)) as ArrayRef,
            ScalarValue::Float64(Some(v)) => Arc::new(Float64Array::from_value(*v, len)) as ArrayRef,
            ScalarValue::Int32(None) => Arc::new(Int32Array::new_null(len)) as ArrayRef,
            ScalarValue::Int64(None) => Arc::new(Int64Array::new_null(len)) as ArrayRef,
            ScalarValue::Float64(None) => Arc::new(Float64Array::new_null(len)) as ArrayRef,
            _ => return Err(crate::error::VelocityError::NotSupported(
                format!("Unsupported upper bound type: {:?}", self.upper)
            )),
        };

        // Ensure bounds match the expression type
        if lower_array.data_type() != array.data_type() || upper_array.data_type() != array.data_type() {
            return Err(crate::error::VelocityError::Internal(
                "Bound types must match expression type".to_string()
            ));
        }

        Ok((lower_array, upper_array))
    }
}

impl PhysicalExpr for BetweenExpr {
    fn evaluate(&self, batch: &RecordBatch) -> Result<ColumnarValue> {
        // Default to vectorized evaluation for better performance
        self.evaluate_vectorized(batch)
    }

    fn data_type(&self, _input_schema: &SchemaRef) -> Result<DataType> {
        Ok(DataType::Boolean)
    }

    fn children(&self) -> Vec<Arc<dyn PhysicalExpr>> {
        vec![Arc::clone(&self.expr)]
    }

    fn to_string(&self) -> String {
        format!("Between({} BETWEEN {:?} AND {:?})", self.expr.to_string(), self.lower, self.upper)
    }
}

impl VectorizedPhysicalExpr for BetweenExpr {
    fn evaluate_vectorized(&self, batch: &RecordBatch) -> Result<ColumnarValue> {
        let value = self.expr.evaluate(batch)?; // Use regular evaluate for now
        
        match value {
            ColumnarValue::Array(array) => {
                let len = array.len();
                let (lower_array, upper_array) = self.bounds_to_arrays(&array, len)?;

                // Use Arrow's vectorized comparison kernels - CORRECT IMPORTS
                let result = match array.data_type() {
                    DataType::Int32 => {
                        let array = array.as_any().downcast_ref::<Int32Array>().unwrap();
                        let lower = lower_array.as_any().downcast_ref::<Int32Array>().unwrap();
                        let upper = upper_array.as_any().downcast_ref::<Int32Array>().unwrap();
                        
                        // Vectorized: (value >= lower) AND (value <= upper)
                        let ge_result = gt_eq(array, lower)?;
                        let le_result = lt_eq(array, upper)?;
                        boolean::and(&ge_result, &le_result)?
                    }
                    DataType::Int64 => {
                        let array = array.as_any().downcast_ref::<Int64Array>().unwrap();
                        let lower = lower_array.as_any().downcast_ref::<Int64Array>().unwrap();
                        let upper = upper_array.as_any().downcast_ref::<Int64Array>().unwrap();
                        
                        let ge_result = gt_eq(array, lower)?;
                        let le_result = lt_eq(array, upper)?;
                        boolean::and(&ge_result, &le_result)?
                    }
                    DataType::Float64 => {
                        let array = array.as_any().downcast_ref::<Float64Array>().unwrap();
                        let lower = lower_array.as_any().downcast_ref::<Float64Array>().unwrap();
                        let upper = upper_array.as_any().downcast_ref::<Float64Array>().unwrap();
                        
                        let ge_result = gt_eq(array, lower)?;
                        let le_result = lt_eq(array, upper)?;
                        boolean::and(&ge_result, &le_result)?
                    }
                    _ => return Err(crate::error::VelocityError::NotSupported(
                        format!("BETWEEN not supported for type: {:?}", array.data_type())
                    )),
                };
                
                Ok(ColumnarValue::Array(Arc::new(result)))
            }
            ColumnarValue::Scalar(scalar) => {
                // Keep scalar evaluation for scalar inputs
                let result = match (scalar, &self.lower, &self.upper) {
                    (ScalarValue::Int32(Some(v)), ScalarValue::Int32(Some(l)), ScalarValue::Int32(Some(u))) => {
                        v >= *l && v <= *u
                    }
                    (ScalarValue::Int64(Some(v)), ScalarValue::Int64(Some(l)), ScalarValue::Int64(Some(u))) => {
                        v >= *l && v <= *u
                    }
                    (ScalarValue::Float64(Some(v)), ScalarValue::Float64(Some(l)), ScalarValue::Float64(Some(u))) => {
                        v >= *l && v <= *u
                    }
                    _ => false,
                };
                Ok(ColumnarValue::Scalar(ScalarValue::Boolean(Some(result))))
            }
        }
    }
}