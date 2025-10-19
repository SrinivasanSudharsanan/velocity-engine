use velocity_engine::*;
use velocity_engine::expressions::*;
use arrow::array::{Int32Array, StringArray, BooleanArray};
use arrow::datatypes::{Field, Schema, DataType};
use arrow::record_batch::RecordBatch;
use std::sync::Arc;

fn create_test_batch() -> RecordBatch {
    let schema = Arc::new(Schema::new(vec![
        Field::new("id", DataType::Int32, false),
        Field::new("name", DataType::Utf8, false),
        Field::new("age", DataType::Int32, false),
    ]));

    RecordBatch::try_new(
        schema,
        vec![
            Arc::new(Int32Array::from(vec![1, 2, 3])),
            Arc::new(StringArray::from(vec!["Alice", "Bob", "Charlie"])),
            Arc::new(Int32Array::from(vec![25, 30, 35])),
        ],
    ).unwrap()
}

#[test]
fn test_column_expression() {
    let batch = create_test_batch();
    let col_expr = Column::new("age".to_string(), DataType::Int32);
    
    let result = col_expr.evaluate(&batch).unwrap();
    
    match result {
        ColumnarValue::Array(array) => {
            let int_array = array.as_any().downcast_ref::<Int32Array>().unwrap();
            assert_eq!(int_array.values(), &[25, 30, 35]);
        }
        _ => panic!("Expected array result"),
    }
}

#[test]
fn test_literal_expression() {
    let batch = create_test_batch();
    let lit_expr = Literal::new(ScalarValue::Int32(Some(42)));
    
    let result = lit_expr.evaluate(&batch).unwrap();
    
    match result {
        ColumnarValue::Array(array) => {
            let int_array = array.as_any().downcast_ref::<Int32Array>().unwrap();
            assert_eq!(int_array.values(), &[42, 42, 42]);
        }
        _ => panic!("Expected array result"),
    }
}

#[test]
fn test_binary_expression_gt() {
    let batch = create_test_batch();
    
    let age_col = Arc::new(Column::new("age".to_string(), DataType::Int32));
    let age_lit = Arc::new(Literal::new(ScalarValue::Int32(Some(30))));
    let binary_expr = BinaryExpr::new(
        age_col, 
        age_lit, 
        BinaryOperator::Gt
    );
    
    let result = binary_expr.evaluate(&batch).unwrap();
    
    match result {
        ColumnarValue::Array(array) => {
            let bool_array = array.as_any().downcast_ref::<BooleanArray>().unwrap();
            let expected = vec![Some(false), Some(false), Some(true)];
            assert_eq!(bool_array.iter().collect::<Vec<_>>(), expected);
        }
        _ => panic!("Expected array result"),
    }
}