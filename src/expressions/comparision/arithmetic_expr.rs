use std::sync::Arc;
use crate::{Result, datatypes::SchemaRef};
use crate::expressions::{PhysicalExpr, ColumnarValue, ScalarValue};
use arrow::{datatypes::DataType, record_batch::RecordBatch, array::*};

#[derive(Debug, Clone)]
pub enum ArithmeticOperator {
    Add,        // +
    Subtract,   // -
    Multiply,   // *
    Divide,     // /
    Modulo,     // %
}

#[derive(Debug, Clone)]
pub struct ArithmeticExpr {
    left: Arc<dyn PhysicalExpr>,
    right: Arc<dyn PhysicalExpr>,
    op: ArithmeticOperator,
}

impl ArithmeticExpr {
    pub fn new(
        left: Arc<dyn PhysicalExpr>,
        right: Arc<dyn PhysicalExpr>,
        op: ArithmeticOperator,
    ) -> Self {
        Self { left, right, op }
    }

    // Convenience constructors
    pub fn add(left: Arc<dyn PhysicalExpr>, right: Arc<dyn PhysicalExpr>) -> Self {
        Self::new(left, right, ArithmeticOperator::Add)
    }

    pub fn subtract(left: Arc<dyn PhysicalExpr>, right: Arc<dyn PhysicalExpr>) -> Self {
        Self::new(left, right, ArithmeticOperator::Subtract)
    }

    pub fn multiply(left: Arc<dyn PhysicalExpr>, right: Arc<dyn PhysicalExpr>) -> Self {
        Self::new(left, right, ArithmeticOperator::Multiply)
    }

    pub fn divide(left: Arc<dyn PhysicalExpr>, right: Arc<dyn PhysicalExpr>) -> Self {
        Self::new(left, right, ArithmeticOperator::Divide)
    }

    pub fn modulo(left: Arc<dyn PhysicalExpr>, right: Arc<dyn PhysicalExpr>) -> Self {
        Self::new(left, right, ArithmeticOperator::Modulo)
    }

    // Manual implementation of arithmetic operations
    fn compute_arrays(&self, left_array: &ArrayRef, right_array: &ArrayRef) -> Result<ArrayRef> {
        match (left_array.data_type(), right_array.data_type()) {
            (DataType::Int32, DataType::Int32) => {
                let left = left_array.as_any().downcast_ref::<Int32Array>().unwrap();
                let right = right_array.as_any().downcast_ref::<Int32Array>().unwrap();
                
                let result: Int32Array = (0..left.len())
                    .map(|i| {
                        if left.is_null(i) || right.is_null(i) {
                            None
                        } else {
                            let l_val = left.value(i);
                            let r_val = right.value(i);
                            Some(match self.op {
                                ArithmeticOperator::Add => l_val + r_val,
                                ArithmeticOperator::Subtract => l_val - r_val,
                                ArithmeticOperator::Multiply => l_val * r_val,
                                ArithmeticOperator::Divide => {
                                    if r_val == 0 { return None; }
                                    l_val / r_val
                                }
                                ArithmeticOperator::Modulo => {
                                    if r_val == 0 { return None; }
                                    l_val % r_val
                                }
                            })
                        }
                    })
                    .collect();
                
                Ok(Arc::new(result))
            }
            (DataType::Int64, DataType::Int64) => {
                let left = left_array.as_any().downcast_ref::<Int64Array>().unwrap();
                let right = right_array.as_any().downcast_ref::<Int64Array>().unwrap();
                
                let result: Int64Array = (0..left.len())
                    .map(|i| {
                        if left.is_null(i) || right.is_null(i) {
                            None
                        } else {
                            let l_val = left.value(i);
                            let r_val = right.value(i);
                            Some(match self.op {
                                ArithmeticOperator::Add => l_val + r_val,
                                ArithmeticOperator::Subtract => l_val - r_val,
                                ArithmeticOperator::Multiply => l_val * r_val,
                                ArithmeticOperator::Divide => {
                                    if r_val == 0 { return None; }
                                    l_val / r_val
                                }
                                ArithmeticOperator::Modulo => {
                                    if r_val == 0 { return None; }
                                    l_val % r_val
                                }
                            })
                        }
                    })
                    .collect();
                
                Ok(Arc::new(result))
            }
            (DataType::Float32, DataType::Float32) => {
                let left = left_array.as_any().downcast_ref::<Float32Array>().unwrap();
                let right = right_array.as_any().downcast_ref::<Float32Array>().unwrap();
                
                let result: Float32Array = (0..left.len())
                    .map(|i| {
                        if left.is_null(i) || right.is_null(i) {
                            None
                        } else {
                            let l_val = left.value(i);
                            let r_val = right.value(i);
                            Some(match self.op {
                                ArithmeticOperator::Add => l_val + r_val,
                                ArithmeticOperator::Subtract => l_val - r_val,
                                ArithmeticOperator::Multiply => l_val * r_val,
                                ArithmeticOperator::Divide => {
                                    if r_val == 0.0 { return None; }
                                    l_val / r_val
                                }
                                ArithmeticOperator::Modulo => l_val % r_val,
                            })
                        }
                    })
                    .collect();
                
                Ok(Arc::new(result))
            }
            (DataType::Float64, DataType::Float64) => {
                let left = left_array.as_any().downcast_ref::<Float64Array>().unwrap();
                let right = right_array.as_any().downcast_ref::<Float64Array>().unwrap();
                
                let result: Float64Array = (0..left.len())
                    .map(|i| {
                        if left.is_null(i) || right.is_null(i) {
                            None
                        } else {
                            let l_val = left.value(i);
                            let r_val = right.value(i);
                            Some(match self.op {
                                ArithmeticOperator::Add => l_val + r_val,
                                ArithmeticOperator::Subtract => l_val - r_val,
                                ArithmeticOperator::Multiply => l_val * r_val,
                                ArithmeticOperator::Divide => {
                                    if r_val == 0.0 { return None; }
                                    l_val / r_val
                                }
                                ArithmeticOperator::Modulo => l_val % r_val,
                            })
                        }
                    })
                    .collect();
                
                Ok(Arc::new(result))
            }
            (left_type, right_type) => {
                Err(crate::error::VelocityError::NotSupported(
                    format!("Arithmetic operation not supported for types: {:?} and {:?}", 
                           left_type, right_type)
                ))
            }
        }
    }

    // Helper function to perform arithmetic operations on scalars
    fn compute_scalars(&self, left: &ScalarValue, right: &ScalarValue) -> Result<ScalarValue> {
        match (left, right) {
            (ScalarValue::Int32(Some(l)), ScalarValue::Int32(Some(r))) => {
                let result = match self.op {
                    ArithmeticOperator::Add => l + r,
                    ArithmeticOperator::Subtract => l - r,
                    ArithmeticOperator::Multiply => l * r,
                    ArithmeticOperator::Divide => {
                        if *r == 0 {
                            return Err(crate::error::VelocityError::Execution(
                                "Division by zero".to_string()
                            ));
                        }
                        l / r
                    }
                    ArithmeticOperator::Modulo => {
                        if *r == 0 {
                            return Err(crate::error::VelocityError::Execution(
                                "Modulo by zero".to_string()
                            ));
                        }
                        l % r
                    }
                };
                Ok(ScalarValue::Int32(Some(result)))
            }
            (ScalarValue::Int64(Some(l)), ScalarValue::Int64(Some(r))) => {
                let result = match self.op {
                    ArithmeticOperator::Add => l + r,
                    ArithmeticOperator::Subtract => l - r,
                    ArithmeticOperator::Multiply => l * r,
                    ArithmeticOperator::Divide => {
                        if *r == 0 {
                            return Err(crate::error::VelocityError::Execution(
                                "Division by zero".to_string()
                            ));
                        }
                        l / r
                    }
                    ArithmeticOperator::Modulo => {
                        if *r == 0 {
                            return Err(crate::error::VelocityError::Execution(
                                "Modulo by zero".to_string()
                            ));
                        }
                        l % r
                    }
                };
                Ok(ScalarValue::Int64(Some(result)))
            }
            (ScalarValue::Float32(Some(l)), ScalarValue::Float32(Some(r))) => {
                let result = match self.op {
                    ArithmeticOperator::Add => l + r,
                    ArithmeticOperator::Subtract => l - r,
                    ArithmeticOperator::Multiply => l * r,
                    ArithmeticOperator::Divide => {
                        if *r == 0.0 {
                            return Err(crate::error::VelocityError::Execution(
                                "Division by zero".to_string()
                            ));
                        }
                        l / r
                    }
                    ArithmeticOperator::Modulo => l % r,
                };
                Ok(ScalarValue::Float32(Some(result)))
            }
            (ScalarValue::Float64(Some(l)), ScalarValue::Float64(Some(r))) => {
                let result = match self.op {
                    ArithmeticOperator::Add => l + r,
                    ArithmeticOperator::Subtract => l - r,
                    ArithmeticOperator::Multiply => l * r,
                    ArithmeticOperator::Divide => {
                        if *r == 0.0 {
                            return Err(crate::error::VelocityError::Execution(
                                "Division by zero".to_string()
                            ));
                        }
                        l / r
                    }
                    ArithmeticOperator::Modulo => l % r,
                };
                Ok(ScalarValue::Float64(Some(result)))
            }
            _ => Err(crate::error::VelocityError::NotSupported(
                format!("Arithmetic operation not supported for scalar types: {:?} and {:?}", 
                       left.data_type(), right.data_type())
            ))
        }
    }
}

impl PhysicalExpr for ArithmeticExpr {
    fn evaluate(&self, batch: &RecordBatch) -> Result<ColumnarValue> {
        let left_value = self.left.evaluate(batch)?;
        let right_value = self.right.evaluate(batch)?;

        match (&left_value, &right_value) {
            (ColumnarValue::Array(left_array), ColumnarValue::Array(right_array)) => {
                let result_array = self.compute_arrays(left_array, right_array)?;
                Ok(ColumnarValue::Array(result_array))
            }
            (ColumnarValue::Scalar(left_scalar), ColumnarValue::Scalar(right_scalar)) => {
                let result_scalar = self.compute_scalars(left_scalar, right_scalar)?;
                Ok(ColumnarValue::Scalar(result_scalar))
            }
            (ColumnarValue::Array(array), ColumnarValue::Scalar(scalar)) => {
                // Broadcast scalar to array
                let num_rows = array.len();
                let scalar_array: ArrayRef = match scalar {
                    ScalarValue::Int32(Some(v)) => {
                        Arc::new(Int32Array::from(vec![*v; num_rows]))
                    }
                    ScalarValue::Int64(Some(v)) => {
                        Arc::new(Int64Array::from(vec![*v; num_rows]))
                    }
                    ScalarValue::Float32(Some(v)) => {
                        Arc::new(Float32Array::from(vec![*v; num_rows]))
                    }
                    ScalarValue::Float64(Some(v)) => {
                        Arc::new(Float64Array::from(vec![*v; num_rows]))
                    }
                    _ => return Err(crate::error::VelocityError::NotSupported(
                        format!("Unsupported scalar type for arithmetic: {:?}", scalar.data_type())
                    )),
                };
                let result_array = self.compute_arrays(array, &scalar_array)?;
                Ok(ColumnarValue::Array(result_array))
            }
            (ColumnarValue::Scalar(scalar), ColumnarValue::Array(array)) => {
                // Broadcast scalar to array
                let num_rows = array.len();
                let scalar_array: ArrayRef = match scalar {
                    ScalarValue::Int32(Some(v)) => {
                        Arc::new(Int32Array::from(vec![*v; num_rows]))
                    }
                    ScalarValue::Int64(Some(v)) => {
                        Arc::new(Int64Array::from(vec![*v; num_rows]))
                    }
                    ScalarValue::Float32(Some(v)) => {
                        Arc::new(Float32Array::from(vec![*v; num_rows]))
                    }
                    ScalarValue::Float64(Some(v)) => {
                        Arc::new(Float64Array::from(vec![*v; num_rows]))
                    }
                    _ => return Err(crate::error::VelocityError::NotSupported(
                        format!("Unsupported scalar type for arithmetic: {:?}", scalar.data_type())
                    )),
                };
                let result_array = self.compute_arrays(&scalar_array, array)?;
                Ok(ColumnarValue::Array(result_array))
            }
        }
    }

    fn data_type(&self, input_schema: &SchemaRef) -> Result<DataType> {
        let left_type = self.left.data_type(input_schema)?;
        let _right_type = self.right.data_type(input_schema)?;
        
        // For arithmetic operations, we need to determine the result type
        // Simple approach: use the left operand's type
        // More sophisticated: implement type coercion
        Ok(left_type)
    }

    fn children(&self) -> Vec<Arc<dyn PhysicalExpr>> {
        vec![Arc::clone(&self.left), Arc::clone(&self.right)]
    }

    fn to_string(&self) -> String {
        let op_str = match self.op {
            ArithmeticOperator::Add => "+",
            ArithmeticOperator::Subtract => "-",
            ArithmeticOperator::Multiply => "*",
            ArithmeticOperator::Divide => "/",
            ArithmeticOperator::Modulo => "%",
        };
        format!(
            "Arithmetic({} {} {})", 
            self.left.to_string(), 
            op_str, 
            self.right.to_string()
        )
    }
}