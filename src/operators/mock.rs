use std::pin::Pin;
use std::sync::Arc;
use std::task::{Context, Poll};

use arrow::array::{BooleanArray, Int32Array, StringArray};
use arrow::datatypes::{DataType, Field, Schema};
use arrow::record_batch::RecordBatch;
use futures::stream::{Stream, StreamExt};

use super::filter::{
    ColumnarValue, ExecutionPlan, PhysicalExpr, RecordBatchStream, 
    SendableRecordBatchStream, TaskContext, VelocityError, Result, SchemaRef
};

/// Mock PhysicalExpr that always returns true
#[derive(Debug)]
pub struct AlwaysTrueExpr;

impl PhysicalExpr for AlwaysTrueExpr {
    fn evaluate(&self, batch: &RecordBatch) -> Result<ColumnarValue> {
        // Create a boolean array with all true values
        let len = batch.num_rows();
        let mut builder = BooleanArray::builder(len);
        for _ in 0..len {
            builder.append_value(true);
        }
        Ok(ColumnarValue::Array(Arc::new(builder.finish())))
    }

    fn data_type(&self, _input_schema: &Schema) -> Result<DataType> {
        Ok(DataType::Boolean)
    }
}

/// Mock ExecutionPlan that returns test data
#[derive(Debug)]
pub struct MockExec {
    schema: SchemaRef,
    data: Vec<RecordBatch>,
}

impl MockExec {
    pub fn new() -> Self {
        let schema = Arc::new(Schema::new(vec![
            Field::new("id", DataType::Int32, false),
            Field::new("name", DataType::Utf8, false),
        ]));
        
        let batch1 = RecordBatch::try_new(
            schema.clone(),
            vec![
                Arc::new(Int32Array::from(vec![1, 2, 3])),
                Arc::new(StringArray::from(vec!["Alice", "Bob", "Charlie"])),
            ],
        ).unwrap();
        
        let batch2 = RecordBatch::try_new(
            schema.clone(),
            vec![
                Arc::new(Int32Array::from(vec![4, 5])),
                Arc::new(StringArray::from(vec!["David", "Eve"])),
            ],
        ).unwrap();

        Self {
            schema,
            data: vec![batch1, batch2],
        }
    }
}

impl ExecutionPlan for MockExec {
    fn execute(&self, _partition: usize, _context: Arc<TaskContext>) -> Result<SendableRecordBatchStream> {
        let data = self.data.clone();
        Ok(Box::pin(MockStream {
            schema: self.schema.clone(),
            data: data.into_iter(),
        }))
    }

    fn schema(&self) -> SchemaRef {
        self.schema.clone()
    }
}

/// Mock stream for test data
struct MockStream {
    schema: SchemaRef,
    data: std::vec::IntoIter<RecordBatch>,
}

impl Stream for MockStream {
    type Item = Result<RecordBatch>;

    fn poll_next(mut self: Pin<&mut Self>, _cx: &mut Context<'_>) -> Poll<Option<Self::Item>> {
        match self.data.next() {
            Some(batch) => Poll::Ready(Some(Ok(batch))),
            None => Poll::Ready(None),
        }
    }
}

impl RecordBatchStream for MockStream {
    fn schema(&self) -> SchemaRef {
        self.schema.clone()
    }
}