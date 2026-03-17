# cubrid-rs-test

A minimal working example for [cubrid-labs/cubrid-rs](https://github.com/cubrid-labs/cubrid-rs), a pure-Rust native driver for CUBRID.

## Prerequisites

- Rust 1.75+
- Docker

## Running

### 1. Start CUBRID

```bash
sudo docker compose up -d
```

Wait until the container is healthy (~30 seconds):

```bash
sudo docker compose ps
# STATUS should show: Up X minutes (healthy)
```

### 2. Find the container IP

Port binding may not work depending on your Docker/WSL2 setup. Use the container's internal IP directly:

```bash
sudo docker inspect cubrid-rs-test-cubrid-1 --format '{{json .NetworkSettings.Networks}}' \
  | grep -o '"IPAddress":"[^"]*"'
```

### 3. Run the example

```bash
CUBRID_URL="cubrid://dba:@<container-ip>:33000/demodb" cargo run
```

If port 33000 is accessible on localhost, you can skip the env var:

```bash
cargo run  # defaults to cubrid://dba:@localhost:33000/demodb
```

## What the example tests

| Feature | Description |
|---|---|
| Connect & ping | Connect to CUBRID and retrieve the server version |
| DDL | `CREATE TABLE` / `DROP TABLE` |
| Parameterized INSERT | `client.execute(sql, &[Value::from(...)])` |
| NULL value | `Value::Null` |
| SELECT | `client.query()` with typed extraction (`as_i64`, `as_f64`, `as_str`) |
| Prepared statement | `client.prepare()` + `stmt.query_with()` |
| Transaction | `set_auto_commit(false)` → INSERT → `rollback()` |

## Expected output

```
Connecting to: cubrid://dba:@172.18.0.2:33000/demodb
Connected!
Server version: 11.2...
Table created.
Inserted 'Alice' (affected rows: 1)
Inserted 'Bob' (affected rows: 1)
Inserted 'Charlie' (affected rows: 1)

Columns: ["id", "name", "score"]
Row count: 4
  id=1, name=Alice, score=95.5
  id=2, name=Bob, score=82.0
  id=3, name=Charlie, score=77.3
  id=4, name=Unknown, score=NULL

--- Prepared statement ---
  Alice -> Double(95.5)
  Bob -> Double(82.0)

--- Transaction rollback demo ---
Inserted 'Rolled' row (will be rolled back)
Row count after rollback: 4 (should be 4)

Done!
```

## Notes

- The library is fetched directly from the GitHub repo (no published crate yet).
- `Statement::query()` always returns an error in the current implementation — use `query_with(&mut client, params)` instead. This appears to be an oversight in the AI-generated code.
