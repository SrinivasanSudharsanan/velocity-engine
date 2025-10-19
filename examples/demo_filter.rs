use velocity_engine::*;
use velocity_engine::operators::filter::VelocityFilter;
use velocity_engine::execution_plan::mock::MockExecutionPlan;
use arrow::array::{Int32Array, StringArray, BooleanArray};
use arrow::datatypes::{Field, Schema, DataType};
use arrow::record_batch::RecordBatch;
use futures::stream::StreamExt;
use std::sync::Arc;

#[tokio::main]
async fn main() -> Result<()> {
    println!("🚀 Velocity Engine Filter Demo");
    println!("===============================");
    
    // Create test data
    let schema = Arc::new(Schema::new(vec![
        Field::new("id", DataType::Int32, false),
        Field::new("name", DataType::Utf8, false),
        Field::new("age", DataType::Int32, false),
        Field::new("active", DataType::Boolean, false),
    ]));

    let batch = RecordBatch::try_new(
        schema.clone(),
        vec![
            Arc::new(Int32Array::from(vec![1, 2, 3, 4, 5])),
            Arc::new(StringArray::from(vec!["Alice", "Bob", "Charlie", "David", "Eve"])),
            Arc::new(Int32Array::from(vec![25, 30, 35, 40, 45])),
            Arc::new(BooleanArray::from(vec![true, false, true, false, true])),
        ],
    )?;

    println!("📊 Original Data ({} rows):", batch.num_rows());
    print_batch(&batch);

    // Create input execution plan
    let input = Arc::new(MockExecutionPlan::new(schema.clone(), vec![batch]));
    
    // Demo 1: Filter age > 30
    println!("\n🔍 Filter: age > 30");
    let age_filter = create_age_filter(input.clone())?;
    let result = execute_filter(age_filter).await?;
    println!("✅ Result: {} rows", result);
    
    // Demo 2: Filter active = true
    println!("\n🔍 Filter: active = true");
    let active_filter = create_active_filter(input.clone())?;
    let result = execute_filter(active_filter).await?;
    println!("✅ Result: {} rows", result);
    
    // Demo 3: Combined filter: age > 30 AND active = true
    println!("\n🔍 Filter: age > 30 AND active = true");
    let combined_filter = create_combined_filter(input.clone())?;
    let result = execute_filter(combined_filter).await?;
    println!("✅ Result: {} rows", result);

    Ok(())
}

fn create_age_filter(input: Arc<dyn ExecutionPlan>) -> Result<VelocityFilter> {
    let age_col = Arc::new(Column::new("age".to_string(), DataType::Int32));
    let age_lit = Arc::new(Literal::new(ScalarValue::Int32(Some(30))));
    let predicate = Arc::new(BinaryExpr::new(
        age_col, 
        age_lit, 
        BinaryOperator::Gt
    ));
    
    VelocityFilter::try_new(predicate, input)
}

fn create_active_filter(input: Arc<dyn ExecutionPlan>) -> Result<VelocityFilter> {
    let active_col = Arc::new(Column::new("active".to_string(), DataType::Boolean));
    let active_lit = Arc::new(Literal::new(ScalarValue::Boolean(Some(true))));
    let predicate = Arc::new(BinaryExpr::new(
        active_col, 
        active_lit, 
        BinaryOperator::Eq
    ));
    
    VelocityFilter::try_new(predicate, input)
}

fn create_combined_filter(input: Arc<dyn ExecutionPlan>) -> Result<VelocityFilter> {
    let age_col = Arc::new(Column::new("age".to_string(), DataType::Int32));
    let age_lit = Arc::new(Literal::new(ScalarValue::Int32(Some(30))));
    let age_condition = Arc::new(BinaryExpr::new(
        age_col, 
        age_lit, 
        BinaryOperator::Gt
    ));
    
    let active_col = Arc::new(Column::new("active".to_string(), DataType::Boolean));
    let active_lit = Arc::new(Literal::new(ScalarValue::Boolean(Some(true))));
    let active_condition = Arc::new(BinaryExpr::new(
        active_col, 
        active_lit, 
        BinaryOperator::Eq
    ));
    
    let predicate = Arc::new(AndExpr::new(age_condition, active_condition));
    
    VelocityFilter::try_new(predicate, input)
}

async fn execute_filter(filter: VelocityFilter) -> Result<usize> {
    let context = Arc::new(TaskContext::default());
    let mut stream = filter.execute(0, context)?;
    let mut count = 0;
    
    while let Some(batch) = stream.next().await {
        let batch = batch?;
        count += batch.num_rows();
        
        // Print filtered results for demo
        if count == batch.num_rows() { // Only print first batch for demo
            print_batch(&batch);
        }
    }
    
    Ok(count)
}

fn print_batch(batch: &RecordBatch) {
    let id_array = batch.column(0).as_any().downcast_ref::<Int32Array>().unwrap();
    let name_array = batch.column(1).as_any().downcast_ref::<StringArray>().unwrap();
    let age_array = batch.column(2).as_any().downcast_ref::<Int32Array>().unwrap();
    let active_array = batch.column(3).as_any().downcast_ref::<BooleanArray>().unwrap();
    
    println!("| id | name    | age | active |");
    println!("|----|---------|-----|--------|");
    
    for i in 0..batch.num_rows() {
        let id = id_array.value(i);
        let name = name_array.value(i);
        let age = age_array.value(i);
        let active = if active_array.value(i) { "✓" } else { "✗" };
        
        println!("| {:2} | {:7} | {:3} | {:6} |", id, name, age, active);
    }
}