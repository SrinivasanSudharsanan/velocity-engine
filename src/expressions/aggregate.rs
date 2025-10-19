use std::sync::Arc;
use crate::{Result, datatypes::SchemaRef};
use crate::expressions::{PhysicalExpr, ColumnarValue};
use arrow::{datatypes::DataType, record_batch::RecordBatch};

pub struct AggregateExpr {
    name: String,
    expr: Arc<dyn PhysicalExpr>,
}

impl AggregateExpr {
    pub fn new(name: String, expr: Arc<dyn PhysicalExpr>) -> Self {
        Self { name, expr }
    }
}

impl std::fmt::Debug for AggregateExpr {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "AggregateExpr({})", self.name)
    }
}

impl Clone for AggregateExpr {
    fn clone(&self) -> Self {
        Self {
            name: self.name.clone(),
            expr: Arc::clone(&self.expr),
        }
    }
}

impl PhysicalExpr for AggregateExpr {
    fn evaluate(&self, _batch: &RecordBatch) -> Result<ColumnarValue> {
        Err(crate::error::VelocityError::NotSupported(
            "Aggregate expressions not yet implemented".to_string()
        ))
    }

    fn data_type(&self, _input_schema: &SchemaRef) -> Result<DataType> {
        Err(crate::error::VelocityError::NotSupported(
            "Aggregate expressions not yet implemented".to_string()
        ))
    }

    fn children(&self) -> Vec<Arc<dyn PhysicalExpr>> {
        vec![Arc::clone(&self.expr)]
    }

    fn to_string(&self) -> String {
        format!("Aggregate({})", self.name)
    }
}