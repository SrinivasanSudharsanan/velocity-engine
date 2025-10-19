use std::sync::Arc;
use crate::{Result, datatypes::SchemaRef};
use crate::expressions::{PhysicalExpr, ColumnarValue};
use arrow::{datatypes::DataType, record_batch::RecordBatch};

#[derive(Debug, Clone)]
pub enum BinaryOperator {
    Eq,
    Neq,
    Gt,
    Lt,
    GtEq,
    LtEq,
}

pub struct BinaryExpr {
    left: Arc<dyn PhysicalExpr>,
    right: Arc<dyn PhysicalExpr>,
    op: BinaryOperator,
}

impl BinaryExpr {
    pub fn new(left: Arc<dyn PhysicalExpr>, right: Arc<dyn PhysicalExpr>, op: BinaryOperator) -> Self {
        Self { left, right, op }
    }
}

impl std::fmt::Debug for BinaryExpr {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "BinaryExpr")
    }
}

impl Clone for BinaryExpr {
    fn clone(&self) -> Self {
        Self {
            left: Arc::clone(&self.left),
            right: Arc::clone(&self.right),
            op: self.op.clone(),
        }
    }
}

impl PhysicalExpr for BinaryExpr {
    fn evaluate(&self, batch: &RecordBatch) -> Result<ColumnarValue> {
        let left_value = self.left.evaluate(batch)?;
        let right_value = self.right.evaluate(batch)?;

        match (&left_value, &right_value) {
            (ColumnarValue::Array(left_array), ColumnarValue::Array(right_array)) => {
                // Use the comparison kernels directly
                use arrow::compute::kernels::cmp::*;
                
                let result = match self.op {
                    BinaryOperator::Eq => eq(left_array, right_array),
                    BinaryOperator::Neq => neq(left_array, right_array),
                    BinaryOperator::Gt => gt(left_array, right_array),
                    BinaryOperator::Lt => lt(left_array, right_array),
                    BinaryOperator::GtEq => gt_eq(left_array, right_array),
                    BinaryOperator::LtEq => lt_eq(left_array, right_array),
                }.map_err(crate::error::VelocityError::ArrowError)?;
                
                Ok(ColumnarValue::Array(Arc::new(result)))
            }
            _ => Err(crate::error::VelocityError::Internal(
                "Scalar operations not yet implemented".to_string()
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
        let op_str = match self.op {
            BinaryOperator::Eq => "=",
            BinaryOperator::Neq => "!=",
            BinaryOperator::Gt => ">",
            BinaryOperator::Lt => "<",
            BinaryOperator::GtEq => ">=",
            BinaryOperator::LtEq => "<=",
        };
        format!("BinaryExpr({} {} {})", self.left.to_string(), op_str, self.right.to_string())
    }
}