use std::pin::Pin;
use std::task::{Context, Poll};
use futures::stream::Stream;
use crate::{Result, TaskContext, datatypes::SchemaRef};
use super::{ExecutionPlan, RecordBatchStream, SendableRecordBatchStream};
use arrow::record_batch::RecordBatch;

#[derive(Clone)]
pub struct MockExecutionPlan {
    schema: SchemaRef,
    batches: Vec<RecordBatch>,
}

impl MockExecutionPlan {
    pub fn new(schema: SchemaRef, batches: Vec<RecordBatch>) -> Self {
        Self { schema, batches }
    }
}

impl ExecutionPlan for MockExecutionPlan {
    fn execute(&self, _partition: usize, _context: std::sync::Arc<TaskContext>) -> Result<SendableRecordBatchStream> {
        Ok(Box::pin(MockRecordBatchStream {
            schema: self.schema.clone(),
            batches: self.batches.clone(),
            index: 0,
        }))
    }

    fn schema(&self) -> SchemaRef {
        self.schema.clone()
    }
}

struct MockRecordBatchStream {
    schema: SchemaRef,
    batches: Vec<RecordBatch>,
    index: usize,
}

impl Stream for MockRecordBatchStream {
    type Item = Result<RecordBatch>;

    fn poll_next(mut self: Pin<&mut Self>, _cx: &mut Context<'_>) -> Poll<Option<Self::Item>> {
        if self.index < self.batches.len() {
            let batch = self.batches[self.index].clone();
            self.index += 1;
            Poll::Ready(Some(Ok(batch)))
        } else {
            Poll::Ready(None)
        }
    }
}

impl RecordBatchStream for MockRecordBatchStream {
    fn schema(&self) -> SchemaRef {
        self.schema.clone()
    }
}