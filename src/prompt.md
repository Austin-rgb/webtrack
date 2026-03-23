Develop a macro, 'paginate', which takes:

- pagination {page, limit}
- raw sql
- database connection instance
- values of placeholders []

```rust
paginate!(db,ReturnType,pagination, sql,..placeholder_values)
```

and creates the sql code required to count the selection result

```rust
// Extract table name and selection queries
let count_sql = getCountQuery("[sql]")//generate the count query by replacing the selection rows with 'SELECT COUNT(*)

```

The macro should then create a block of code of the following form:
where:

- ReturnType => The the type to be returned

```rust

        let count = sqlx::query_scalar!(
            "[count_sql]",
            [..placeholder_values]
        )
        .fetch_one(&self.pool)
        .await?;
        let items = sqlx::query_as!(ReturnType,"[sql] LIMIT ? OFFSET ?",[..placeholder_values], pagination.limit, pagination.offset
            )
            .fetch_all(&self.pool)
            .await?

        return Paginated(
            items,
            PaginationResponse::new(count as u32, pagination),
        )
```
