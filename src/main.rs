use cubrid_client::Client;
use cubrid_protocol::value::Value;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    // Change the DSN to match your CUBRID instance
    // Format: cubrid://user:password@host:port/database
    let dsn = std::env::var("CUBRID_URL")
        .unwrap_or_else(|_| "cubrid://dba:@localhost:33000/demodb".to_string());

    println!("Connecting to: {dsn}");
    let mut client = Client::connect(&dsn)?;
    println!("Connected!");

    // Ping / get DB version
    let version = client.ping()?;
    println!("Server version: {version}");

    // Create a test table
    client.execute("DROP TABLE IF EXISTS rust_test", &[])?;
    client.execute(
        "CREATE TABLE rust_test (
            id    INT AUTO_INCREMENT PRIMARY KEY,
            name  VARCHAR(100),
            score DOUBLE
        )",
        &[],
    )?;
    println!("Table created.");

    // Insert rows using parameterized query
    for (name, score) in [("Alice", 95.5), ("Bob", 82.0), ("Charlie", 77.3)] {
        let affected = client.execute(
            "INSERT INTO rust_test (name, score) VALUES (?, ?)",
            &[Value::from(name), Value::from(score)],
        )?;
        println!("Inserted '{name}' (affected rows: {affected})");
    }

    // Insert a NULL value
    client.execute(
        "INSERT INTO rust_test (name, score) VALUES (?, ?)",
        &[Value::from("Unknown"), Value::Null],
    )?;

    // Query all rows
    let result = client.query("SELECT id, name, score FROM rust_test ORDER BY id", &[])?;
    println!("\nColumns: {:?}", result.column_names());
    println!("Row count: {}", result.len());
    for row in &result.rows {
        let id    = row[0].as_i64().unwrap_or(-1);
        let name  = row[1].as_str().unwrap_or("NULL");
        let score = row[2].as_f64().map(|v| format!("{v:.1}")).unwrap_or("NULL".into());
        println!("  id={id}, name={name}, score={score}");
    }

    // Prepared statement demo
    println!("\n--- Prepared statement ---");
    let mut stmt = client.prepare("SELECT name, score FROM rust_test WHERE score > ?")?;
    let filtered = stmt.query_with(&mut client, &[Value::from(80.0f64)])?;
    for row in &filtered.rows {
        println!("  {} -> {:?}", row[0].as_str().unwrap_or("?"), row[1]);
    }
    stmt.close(&mut client)?;

    // Transaction demo
    println!("\n--- Transaction rollback demo ---");
    client.set_auto_commit(false);
    client.execute(
        "INSERT INTO rust_test (name, score) VALUES (?, ?)",
        &[Value::from("Rolled"), Value::from(0.0f64)],
    )?;
    println!("Inserted 'Rolled' row (will be rolled back)");
    client.rollback()?;
    client.set_auto_commit(true);

    let count_result = client.query("SELECT COUNT(*) FROM rust_test", &[])?;
    let count = count_result.rows[0][0].as_i64().unwrap_or(-1);
    println!("Row count after rollback: {count} (should be 4)");

    // Cleanup
    client.execute("DROP TABLE rust_test", &[])?;
    client.close()?;
    println!("\nDone!");
    Ok(())
}
