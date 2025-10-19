use std::sync::Arc;
use arrow::datatypes::DataType;
use arrow::array::Array;
use crate::{Result, datatypes::SchemaRef};
use crate::expressions::{PhysicalExpr, ColumnarValue};
use arrow::record_batch::RecordBatch;
use arrow::array::ArrayRef;

/// Base trait for all scalar functions
pub trait ScalarFunction: Send + Sync + std::fmt::Debug {
    fn name(&self) -> &str;
    fn return_type(&self, input_types: &[DataType]) -> Result<DataType>;
    fn supports_null(&self) -> bool { true }
    fn category(&self) -> FunctionCategory {
        FunctionCategory::General
    }
    
    /// Evaluate the function with given arguments
    fn evaluate(&self, args: &[ColumnarValue]) -> Result<ColumnarValue>;
}

#[derive(Debug, Clone, PartialEq)]
pub enum FunctionCategory {
    String,
    Mathematical,
    DateTime,
    Conditional,
    Aggregate,
    Conversion,
    General,
}

#[derive(Debug, Clone)]
pub struct ScalarFunctionExpr {
    pub func: Arc<dyn ScalarFunction>,
    pub args: Vec<Arc<dyn PhysicalExpr>>,
    pub return_type: DataType,
}

impl ScalarFunctionExpr {
    pub fn new(func: Arc<dyn ScalarFunction>, args: Vec<Arc<dyn PhysicalExpr>>, return_type: DataType) -> Self {
        Self { func, args, return_type }
    }
}

impl PhysicalExpr for ScalarFunctionExpr {
    fn evaluate(&self, batch: &RecordBatch) -> Result<ColumnarValue> {
        let mut evaluated_args = Vec::with_capacity(self.args.len());
        for arg in &self.args {
            evaluated_args.push(arg.evaluate(batch)?);
        }
        
        // Delegate to the function's evaluation logic
        self.func.evaluate(&evaluated_args)
    }

    fn data_type(&self, _input_schema: &SchemaRef) -> Result<DataType> {
        Ok(self.return_type.clone())
    }

    fn children(&self) -> Vec<Arc<dyn PhysicalExpr>> {
        self.args.clone()
    }

    fn to_string(&self) -> String {
        let args_str = self.args.iter().map(|arg| arg.to_string()).collect::<Vec<_>>().join(", ");
        format!("{}({})", self.func.name(), args_str)
    }
}

/// Simple utility functions that don't require to_array_of_size
pub mod utils {
    use super::*;
    
    /// Get the length for array operations
    pub fn get_array_length(args: &[ColumnarValue]) -> Result<usize> {
        for arg in args {
            if let ColumnarValue::Array(array) = arg {
                return Ok(array.len());
            }
        }
        Ok(1) // Default to 1 if no arrays found (scalar-only case)
    }
    
    /// Check if all arguments are of the same type
    pub fn check_all_same_type(args: &[ColumnarValue], expected: &DataType) -> Result<()> {
        for arg in args {
            let arg_type = match arg {
                ColumnarValue::Array(array) => array.data_type(),
                ColumnarValue::Scalar(scalar) => &scalar.data_type(),
            };
            if arg_type != expected {
                return Err(crate::error::VelocityError::Execution(
                    format!("Expected type {:?}, got {:?}", expected, arg_type)
                ));
            }
        }
        Ok(())
    }
}