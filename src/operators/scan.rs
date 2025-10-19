use std::sync::Arc;
use crate::{Result, TaskContext, datatypes::SchemaRef};
use crate::execution_plan::{ExecutionPlan, SendableRecordBatchStream};

pub struct Scan {
    schema: SchemaRef,
}

impl Scan {
    pub fn try_new(schema: SchemaRef) -> Result<Self> {
        Ok(Self { schema })
    }
}

impl ExecutionPlan for Scan {
    fn execute(&self, _partition: usize, _context: Arc<TaskContext>) -> Result<SendableRecordBatchStream> {
        Err(crate::error::VelocityError::NotSupported(
            "Scan operator not yet implemented".to_string()
        ))
    }

    fn schema(&self) -> SchemaRef {
        self.schema.clone()
    }

    fn children(&self) -> Vec<Arc<dyn ExecutionPlan>> {
        vec![]
    }
}

impl crate::operators::Operator for Scan {
    fn name(&self) -> &str {
        "Scan"
    }
}