use velocity_engine::*;
use velocity_engine::operators::filter::VelocityFilter;
use velocity_engine::execution_plan::mock::MockExecutionPlan;
use arrow::array::{Int32Array, StringArray, BooleanArray};
use arrow::datatypes::{Field, Schema, DataType};
use arrow::record_batch::RecordBatch;
use futures::stream::StreamExt;
use std::sync::Arc;

#[tokio::test]
async fn test_basic_filter_age_gt_35() {
    let schema = Arc::new(Schema::new(vec![
        Field::new("id", DataType::Int32, false),
        Field::new("name", DataType::Utf8, false),
        Field::new("age", DataType::Int32, false),
        Field::new("active", DataType::Boolean, false),
    ]));

    let batch = RecordBatch::try_new(
        schema.clone(),
        vec![
            Arc::new(Int32Array::from(vec![1, 2, 3, 4])),
            Arc::new(StringArray::from(vec!["Alice", "Bob", "Charlie", "David"])),
            Arc::new(Int32Array::from(vec![25, 30, 35, 40])), // Ages: 25, 30, 35, 40
            Arc::new(BooleanArray::from(vec![true, false, true, false])),
        ],
    ).unwrap();

    let input = Arc::new(MockExecutionPlan::new(schema, vec![batch]));
    
    // Create filter: age > 35
    let age_col = Arc::new(Column::new("age".to_string(), DataType::Int32));
    let age_lit = Arc::new(Literal::new(ScalarValue::Int32(Some(35))));
    let predicate = Arc::new(BinaryExpr::new(
        age_col, 
        age_lit, 
        BinaryOperator::Gt
    ));
    
    let filter = VelocityFilter::try_new(predicate, input).unwrap();
    let context = Arc::new(TaskContext::default());
    
    let mut stream = filter.execute(0, context).unwrap();
    let mut result_count = 0;
    let mut ages_found = Vec::new();
    
    while let Some(batch) = stream.next().await {
        let batch = batch.unwrap();
        let age_array = batch.column(2).as_any().downcast_ref::<Int32Array>().unwrap();
        
        // Verify all ages are > 35 and collect them for debugging
        for age in age_array.iter().flatten() {
            assert!(age > 35, "Age {} should be greater than 35", age);
            ages_found.push(age);
        }
        
        result_count += batch.num_rows();
    }
    
    println!("Found ages: {:?}", ages_found); // Debug output
    assert_eq!(result_count, 1, "Should have exactly 1 row with age > 35 (only age 40)");
}

#[tokio::test]
async fn test_string_equality_filter() {
    let schema = Arc::new(Schema::new(vec![
        Field::new("id", DataType::Int32, false),
        Field::new("name", DataType::Utf8, false),
        Field::new("age", DataType::Int32, false),
    ]));

    let batch = RecordBatch::try_new(
        schema.clone(),
        vec![
            Arc::new(Int32Array::from(vec![1, 2, 3])),
            Arc::new(StringArray::from(vec!["Alice", "Bob", "Charlie"])),
            Arc::new(Int32Array::from(vec![25, 30, 35])),
        ],
    ).unwrap();

    let input = Arc::new(MockExecutionPlan::new(schema, vec![batch]));
    
    // Create filter: name = 'Alice'
    let name_col = Arc::new(Column::new("name".to_string(), DataType::Utf8));
    let name_lit = Arc::new(Literal::new(ScalarValue::Utf8(Some("Alice".to_string()))));
    let predicate = Arc::new(BinaryExpr::new(
        name_col, 
        name_lit, 
        BinaryOperator::Eq
    ));
    
    let filter = VelocityFilter::try_new(predicate, input).unwrap();
    let context = Arc::new(TaskContext::default());
    
    let mut stream = filter.execute(0, context).unwrap();
    let mut result_count = 0;
    
    while let Some(batch) = stream.next().await {
        let batch = batch.unwrap();
        let name_array = batch.column(1).as_any().downcast_ref::<StringArray>().unwrap();
        
        // Verify all names are 'Alice'
        for name in name_array.iter().flatten() {
            assert_eq!(name, "Alice", "Name should be 'Alice'");
        }
        
        result_count += batch.num_rows();
    }
    
    assert_eq!(result_count, 1, "Should have exactly 1 row with name 'Alice'");
}