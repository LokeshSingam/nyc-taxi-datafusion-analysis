use datafusion::prelude::*;
use anyhow::Result;

#[tokio::main]
async fn main() -> Result<()> {
    let ctx = SessionContext::new();
    // Loads ALL parquet files in data/
    ctx.register_parquet("taxi", "data", ParquetReadOptions::default()).await?;

    println!("=== 1. Trips & Revenue by Month - DataFrame API ===");
    let df1 = ctx.sql("
        SELECT EXTRACT(month FROM tpep_pickup_datetime) pickup_month,
               COUNT(*) trip_count,
               SUM(total_amount) total_revenue,
               AVG(fare_amount) avg_fare
        FROM taxi GROUP BY pickup_month ORDER BY pickup_month ASC
    ").await?;
    df1.show().await?;

    println!("\n=== 1. Trips & Revenue by Month - SQL ===");
    ctx.sql("
        SELECT EXTRACT(month FROM tpep_pickup_datetime) pickup_month,
               COUNT(*) trip_count,
               SUM(total_amount) total_revenue,
               AVG(fare_amount) avg_fare
        FROM taxi GROUP BY pickup_month ORDER BY pickup_month ASC
    ").await?.show().await?;

    println!("\n=== 2. Tip Behavior by Payment - DataFrame API ===");
    let df2 = ctx.sql("
        SELECT payment_type,
               COUNT(*) trip_count,
               AVG(tip_amount) avg_tip,
               SUM(tip_amount)/SUM(total_amount) tip_rate
        FROM taxi GROUP BY payment_type ORDER BY trip_count DESC
    ").await?;
    df2.show().await?;

    println!("\n=== 2. Tip Behavior by Payment - SQL ===");
    ctx.sql("
        SELECT payment_type,
               COUNT(*) trip_count,
               AVG(tip_amount) avg_tip,
               SUM(tip_amount)/SUM(total_amount) tip_rate
        FROM taxi GROUP BY payment_type ORDER BY trip_count DESC
    ").await?.show().await?;

    println!("\n✓ All aggregations (2025 full year) completed!");
    Ok(())
}
