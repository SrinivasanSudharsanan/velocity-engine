use std::sync::Arc;
use crate::{Result, datatypes::SchemaRef};
use crate::expressions::{PhysicalExpr, ColumnarValue};
use arrow::{datatypes::DataType, record_batch::RecordBatch};
use arrow::compute::kernels::cmp::*;

#[derive(Debug, Clone)]
pub struct ColumnComparisonExpr {
    left_column: Arc<dyn PhysicalExpr>,
    right_column: Arc<dyn PhysicalExpr>, 
    op: ColumnComparisonOperator,
}

#[derive(Debug, Clone)]
pub enum ColumnComparisonOperator {
    Eq,    // =
    Neq,   // !=
    Gt,    // >
    Lt,    // <
    GtEq,  // >=
    LtEq,  // <=
}

impl ColumnComparisonExpr {
    pub fn new(
        left_column: Arc<dyn PhysicalExpr>,
        right_column: Arc<dyn PhysicalExpr>, 
        op: ColumnComparisonOperator,
    ) -> Self {
        Self {
            left_column,
            right_column,
            op,
        }
    }
    
    // Convenience constructors
    pub fn equals(left: Arc<dyn PhysicalExpr>, right: Arc<dyn PhysicalExpr>) -> Self {
        Self::new(left, right, ColumnComparisonOperator::Eq)
    }
    
    pub fn not_equals(left: Arc<dyn PhysicalExpr>, right: Arc<dyn PhysicalExpr>) -> Self {
        Self::new(left, right, ColumnComparisonOperator::Neq)
    }
    
    pub fn greater_than(left: Arc<dyn PhysicalExpr>, right: Arc<dyn PhysicalExpr>) -> Self {
        Self::new(left, right, ColumnComparisonOperator::Gt)
    }
    
    pub fn less_than(left: Arc<dyn PhysicalExpr>, right: Arc<dyn PhysicalExpr>) -> Self {
        Self::new(left, right, ColumnComparisonOperator::Lt)
    }
    
    pub fn greater_than_equal(left: Arc<dyn PhysicalExpr>, right: Arc<dyn PhysicalExpr>) -> Self {
        Self::new(left, right, ColumnComparisonOperator::GtEq)
    }
    
    pub fn less_than_equal(left: Arc<dyn PhysicalExpr>, right: Arc<dyn PhysicalExpr>) -> Self {
        Self::new(left, right, ColumnComparisonOperator::LtEq)
    }
}

impl PhysicalExpr for ColumnComparisonExpr {
    fn evaluate(&self, batch: &RecordBatch) -> Result<ColumnarValue> {
        let left_value = self.left_column.evaluate(batch)?;
        let right_value = self.right_column.evaluate(batch)?;
        
        match (&left_value, &right_value) {
            (ColumnarValue::Array(left_array), ColumnarValue::Array(right_array)) => {
                // Use Arrow compute kernels for column-to-column comparison
                let result = match self.op {
                    ColumnComparisonOperator::Eq => eq(left_array, right_array),
                    ColumnComparisonOperator::Neq => neq(left_array, right_array),
                    ColumnComparisonOperator::Gt => gt(left_array, right_array),
                    ColumnComparisonOperator::Lt => lt(left_array, right_array),
                    ColumnComparisonOperator::GtEq => gt_eq(left_array, right_array),
                    ColumnComparisonOperator::LtEq => lt_eq(left_array, right_array),
                }.map_err(crate::error::VelocityError::ArrowError)?;
                
                Ok(ColumnarValue::Array(Arc::new(result)))
            }
            _ => Err(crate::error::VelocityError::Internal(
                "Column comparisons require array operations".to_string()
            )),
        }
    }

    fn data_type(&self, _input_schema: &SchemaRef) -> Result<DataType> {
        Ok(DataType::Boolean)
    }

    fn children(&self) -> Vec<Arc<dyn PhysicalExpr>> {
        vec![Arc::clone(&self.left_column), Arc::clone(&self.right_column)]
    }

    fn to_string(&self) -> String {
        let op_str = match self.op {
            ColumnComparisonOperator::Eq => "=",
            ColumnComparisonOperator::Neq => "!=",
            ColumnComparisonOperator::Gt => ">",
            ColumnComparisonOperator::Lt => "<",
            ColumnComparisonOperator::GtEq => ">=",
            ColumnComparisonOperator::LtEq => "<=",
        };
        format!(
            "ColumnComparison({} {} {})", 
            self.left_column.to_string(), 
            op_str, 
            self.right_column.to_string()
        )
    }
}