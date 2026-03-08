# NYC Yellow Taxi 2025 Analysis - DataFusion Rust

Processes **full 2025** NYC Yellow Taxi data (12 Parquet files).

**What it does:**
- Loads all monthly Parquet files into DataFusion
- Agg1: Trips count, total revenue, avg fare **by pickup month** (DataFrame API + SQL)
- Agg2: Trip count, avg tip, tip/total ratio **by payment type** (DataFrame API + SQL)

**Dataset**: [NYC TLC](https://www.nyc.gov/site/tlc/about/tlc-trip-record-data.page)

**Download data**: yellow_tripdata_2025-##.parquet → \`data/\`

**Run**: \`cargo run\`

**Agg1 Meaning**: Monthly business trends (highest trips/revenue months).

**Agg2 Meaning**: Credit (1) vs Cash (2) tipping patterns - credit tips more.

![Full 2025 Output](screenshots/output.png)
