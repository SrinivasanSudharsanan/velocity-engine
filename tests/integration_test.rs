use velocity_engine::*;
use velocity_engine::operators::filter::VelocityFilter;
use velocity_engine::execution_plan::mock::MockExecutionPlan;
use velocity_engine::expressions::*;
use arrow::array::{Int32Array, StringArray, ArrayRef};
use arrow::datatypes::{Field, Schema, DataType};
use arrow::record_batch::RecordBatch;
use futures::stream::StreamExt;
use std::sync::Arc;

#[tokio::test]
async fn test_end_to_end_filter_pipeline() {
    // Create larger test dataset
    let schema = Arc::new(Schema::new(vec![
        Field::new("employee_id", DataType::Int32, false),
        Field::new("department", DataType::Utf8, false),
        Field::new("salary", DataType::Int32, false),
    ]));

    let batches = vec![
        RecordBatch::try_new(
            schema.clone(),
            vec![
                Arc::new(Int32Array::from(vec![1, 2, 3, 4])),
                Arc::new(StringArray::from(vec!["Engineering", "Sales", "Engineering", "Marketing"])),
                Arc::new(Int32Array::from(vec![80000, 60000, 90000, 50000])),
            ],
        ).unwrap(),
        RecordBatch::try_new(
            schema.clone(),
            vec![
                Arc::new(Int32Array::from(vec![5, 6, 7, 8])),
                Arc::new(StringArray::from(vec!["Engineering", "Sales", "Engineering", "HR"])),
                Arc::new(Int32Array::from(vec![95000, 65000, 85000, 45000])),
            ],
        ).unwrap(),
    ];

    let input = Arc::new(MockExecutionPlan::new(schema, batches));
    
    // Complex filter: department = 'Engineering' AND salary > 80000
    let dept_col = Arc::new(expressions::column::Column::new("department".to_string(), DataType::Utf8));
    let dept_lit = Arc::new(expressions::literal::Literal::new(ScalarValue::Utf8(Some("Engineering".to_string()))));
    let dept_condition = Arc::new(expressions::binary::BinaryExpr::new(
        dept_col, 
        dept_lit, 
        expressions::binary::BinaryOperator::Eq
    ));
    
    let salary_col = Arc::new(expressions::column::Column::new("salary".to_string(), DataType::Int32));
    let salary_lit = Arc::new(expressions::literal::Literal::new(ScalarValue::Int32(Some(80000))));
    let salary_condition = Arc::new(expressions::binary::BinaryExpr::new(
        salary_col, 
        salary_lit, 
        expressions::binary::BinaryOperator::Gt
    ));
    
    let predicate = Arc::new(expressions::logical::AndExpr::new(dept_condition, salary_condition));
    
    let filter = VelocityFilter::try_new(predicate, input).unwrap();
    let context = Arc::new(TaskContext::default());
    
    let mut stream = filter.execute(0, context).unwrap();
    let mut result_count = 0;
    let mut total_salary = 0;
    
    while let Some(batch) = stream.next().await {
        let batch = batch.unwrap();
        
        let dept_array = batch.column(1).as_any().downcast_ref::<StringArray>().unwrap();
        let salary_array = batch.column(2).as_any().downcast_ref::<Int32Array>().unwrap();
        
        // Verify all rows match the filter conditions
        for (dept, salary) in dept_array.iter().zip(salary_array.iter()) {
            let dept_val = dept.unwrap();
            let salary_val = salary.unwrap();
            
            assert_eq!(dept_val, "Engineering");
            assert!(salary_val > 80000);
            
            total_salary += salary_val;
        }
        
        result_count += batch.num_rows();
    }
    
    assert_eq!(result_count, 3, "Should have 3 engineering employees with salary > 80000");
    assert!(total_salary > 0, "Total salary should be positive");
}