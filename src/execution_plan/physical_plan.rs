use crate::{Result, TaskContext};
use crate::datatypes::SchemaRef;
use super::stream::SendableRecordBatchStream;
use std::fmt;

pub trait ExecutionPlan: Send + Sync {
    fn execute(&self, partition: usize, context: std::sync::Arc<TaskContext>) -> Result<SendableRecordBatchStream>;
    fn schema(&self) -> SchemaRef;
    fn children(&self) -> Vec<std::sync::Arc<dyn ExecutionPlan>> {
        vec![]
    }
    fn output_partitioning(&self) -> Partitioning {
        Partitioning::UnknownPartitioning(1)
    }
    fn statistics(&self) -> Statistics {
        Statistics::default()
    }
}

#[derive(Clone)]
pub enum Partitioning {
    UnknownPartitioning(usize),
    RoundRobinBatch(usize),
    Hash(Vec<std::sync::Arc<dyn crate::expressions::PhysicalExpr>>, usize),
}

// Manual Debug implementation for Partitioning
impl fmt::Debug for Partitioning {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Partitioning::UnknownPartitioning(n) => write!(f, "UnknownPartitioning({})", n),
            Partitioning::RoundRobinBatch(n) => write!(f, "RoundRobinBatch({})", n),
            Partitioning::Hash(exprs, n) => {
                write!(f, "Hash([")?;
                for (i, expr) in exprs.iter().enumerate() {
                    if i > 0 {
                        write!(f, ", ")?;
                    }
                    write!(f, "{}", expr.to_string())?;
                }
                write!(f, "], {})", n)
            }
        }
    }
}

#[derive(Debug, Clone, Default)]
pub struct Statistics {
    pub num_rows: Option<usize>,
    pub total_byte_size: Option<usize>,
    pub column_statistics: Option<Vec<ColumnStatistics>>,
}

#[derive(Debug, Clone)]
pub struct ColumnStatistics {
    pub null_count: Option<usize>,
    pub min_value: Option<crate::expressions::ScalarValue>,
    pub max_value: Option<crate::expressions::ScalarValue>,
    pub distinct_count: Option<usize>,
}