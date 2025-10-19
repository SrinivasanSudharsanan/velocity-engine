use std::sync::Arc;
use crate::{Result, TaskContext, datatypes::SchemaRef};
use crate::execution_plan::{ExecutionPlan, SendableRecordBatchStream};

pub struct Projection {
    #[allow(dead_code)]
    expr: Vec<Arc<dyn crate::expressions::PhysicalExpr>>,
    input: Arc<dyn ExecutionPlan>,
    schema: SchemaRef,
}

impl Projection {
    pub fn try_new(
        expr: Vec<Arc<dyn crate::expressions::PhysicalExpr>>,
        input: Arc<dyn ExecutionPlan>,
        schema: SchemaRef,
    ) -> Result<Self> {
        Ok(Self { expr, input, schema })
    }
}

impl ExecutionPlan for Projection {
    fn execute(&self, _partition: usize, _context: Arc<TaskContext>) -> Result<SendableRecordBatchStream> {
        Err(crate::error::VelocityError::NotSupported(
            "Projection operator not yet implemented".to_string()
        ))
    }

    fn schema(&self) -> SchemaRef {
        self.schema.clone()
    }

    fn children(&self) -> Vec<Arc<dyn ExecutionPlan>> {
        vec![Arc::clone(&self.input)]
    }
}

impl crate::operators::Operator for Projection {
    fn name(&self) -> &str {
        "Projection"
    }
}