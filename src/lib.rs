pub mod error;
pub mod context;
pub mod datatypes;
pub mod execution_plan;
pub mod expressions;
pub mod operators;

pub use error::{VelocityError, Result};
pub use context::{TaskContext, SessionConfig};
pub use datatypes::{SchemaRef, FieldSpec};
pub use execution_plan::{ExecutionPlan, RecordBatchStream, SendableRecordBatchStream};
pub use expressions::{PhysicalExpr, ColumnarValue, ScalarValue};
pub use operators::Operator;

// Re-export common arrow types for convenience
pub use arrow;
pub use futures;

// Re-export specific expression types for easier usage
pub use expressions::{
    column::Column,
    literal::Literal,
    binary::{BinaryExpr, BinaryOperator},
    logical::{AndExpr, OrExpr, NotExpr},
};