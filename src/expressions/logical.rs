use std::sync::Arc;
use crate::{Result, datatypes::SchemaRef};
use crate::expressions::{PhysicalExpr, ColumnarValue};
use arrow::{datatypes::DataType, record_batch::RecordBatch, array::BooleanArray};

pub struct AndExpr {
    left: Arc<dyn PhysicalExpr>,
    right: Arc<dyn PhysicalExpr>,
}

impl AndExpr {
    pub fn new(left: Arc<dyn PhysicalExpr>, right: Arc<dyn PhysicalExpr>) -> Self {
        Self { left, right }
    }
}

impl std::fmt::Debug for AndExpr {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "AndExpr")
    }
}

impl Clone for AndExpr {
    fn clone(&self) -> Self {
        Self {
            left: Arc::clone(&self.left),
            right: Arc::clone(&self.right),
        }
    }
}

impl PhysicalExpr for AndExpr {
    fn evaluate(&self, batch: &RecordBatch) -> Result<ColumnarValue> {
        let left_value = self.left.evaluate(batch)?;
        let right_value = self.right.evaluate(batch)?;

        match (&left_value, &right_value) {
            (ColumnarValue::Array(left_array), ColumnarValue::Array(right_array)) => {
                let left_bool = left_array.as_any().downcast_ref::<BooleanArray>()
                    .ok_or_else(|| crate::error::VelocityError::Internal("AND requires boolean arrays".to_string()))?;
                let right_bool = right_array.as_any().downcast_ref::<BooleanArray>()
                    .ok_or_else(|| crate::error::VelocityError::Internal("AND requires boolean arrays".to_string()))?;
                
                // Use boolean kernel for AND
                use arrow::compute::kernels::boolean::and;
                let result = and(left_bool, right_bool)
                    .map_err(crate::error::VelocityError::ArrowError)?;
                
                Ok(ColumnarValue::Array(Arc::new(result)))
            }
            _ => Err(crate::error::VelocityError::Internal(
                "AND requires array operations".to_string()
            )),
        }
    }

    fn data_type(&self, _input_schema: &SchemaRef) -> Result<DataType> {
        Ok(DataType::Boolean)
    }

    fn children(&self) -> Vec<Arc<dyn PhysicalExpr>> {
        vec![Arc::clone(&self.left), Arc::clone(&self.right)]
    }

    fn to_string(&self) -> String {
        format!("And({} AND {})", self.left.to_string(), self.right.to_string())
    }
}

pub struct OrExpr {
    left: Arc<dyn PhysicalExpr>,
    right: Arc<dyn PhysicalExpr>,
}

impl OrExpr {
    pub fn new(left: Arc<dyn PhysicalExpr>, right: Arc<dyn PhysicalExpr>) -> Self {
        Self { left, right }
    }
}

impl std::fmt::Debug for OrExpr {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "OrExpr")
    }
}

impl Clone for OrExpr {
    fn clone(&self) -> Self {
        Self {
            left: Arc::clone(&self.left),
            right: Arc::clone(&self.right),
        }
    }
}

impl PhysicalExpr for OrExpr {
    fn evaluate(&self, batch: &RecordBatch) -> Result<ColumnarValue> {
        let left_value = self.left.evaluate(batch)?;
        let right_value = self.right.evaluate(batch)?;

        match (&left_value, &right_value) {
            (ColumnarValue::Array(left_array), ColumnarValue::Array(right_array)) => {
                let left_bool = left_array.as_any().downcast_ref::<BooleanArray>()
                    .ok_or_else(|| crate::error::VelocityError::Internal("OR requires boolean arrays".to_string()))?;
                let right_bool = right_array.as_any().downcast_ref::<BooleanArray>()
                    .ok_or_else(|| crate::error::VelocityError::Internal("OR requires boolean arrays".to_string()))?;
                
                // Use boolean kernel for OR
                use arrow::compute::kernels::boolean::or;
                let result = or(left_bool, right_bool)
                    .map_err(crate::error::VelocityError::ArrowError)?;
                
                Ok(ColumnarValue::Array(Arc::new(result)))
            }
            _ => Err(crate::error::VelocityError::Internal(
                "OR requires array operations".to_string()
            )),
        }
    }

    fn data_type(&self, _input_schema: &SchemaRef) -> Result<DataType> {
        Ok(DataType::Boolean)
    }

    fn children(&self) -> Vec<Arc<dyn PhysicalExpr>> {
        vec![Arc::clone(&self.left), Arc::clone(&self.right)]
    }

    fn to_string(&self) -> String {
        format!("Or({} OR {})", self.left.to_string(), self.right.to_string())
    }
}

pub struct NotExpr {
    expr: Arc<dyn PhysicalExpr>,
}

impl NotExpr {
    pub fn new(expr: Arc<dyn PhysicalExpr>) -> Self {
        Self { expr }
    }
}

impl std::fmt::Debug for NotExpr {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "NotExpr")
    }
}

impl Clone for NotExpr {
    fn clone(&self) -> Self {
        Self {
            expr: Arc::clone(&self.expr),
        }
    }
}

impl PhysicalExpr for NotExpr {
    fn evaluate(&self, batch: &RecordBatch) -> Result<ColumnarValue> {
        let expr_value = self.expr.evaluate(batch)?;

        match expr_value {
            ColumnarValue::Array(array) => {
                let bool_array = array.as_any().downcast_ref::<BooleanArray>()
                    .ok_or_else(|| crate::error::VelocityError::Internal("NOT requires boolean array".to_string()))?;
                
                // Use boolean kernel for NOT
                use arrow::compute::kernels::boolean::not;
                let result = not(bool_array)
                    .map_err(crate::error::VelocityError::ArrowError)?;
                
                Ok(ColumnarValue::Array(Arc::new(result)))
            }
            _ => Err(crate::error::VelocityError::Internal(
                "NOT requires array operation".to_string()
            )),
        }
    }

    fn data_type(&self, _input_schema: &SchemaRef) -> Result<DataType> {
        Ok(DataType::Boolean)
    }

    fn children(&self) -> Vec<Arc<dyn PhysicalExpr>> {
        vec![Arc::clone(&self.expr)]
    }

    fn to_string(&self) -> String {
        format!("Not(NOT {})", self.expr.to_string())
    }
}