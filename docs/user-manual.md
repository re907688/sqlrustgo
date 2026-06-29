# SQLRustGo 用户手册

## 快速开始

### 1. 安装依赖

确保已安装 Rust 工具链（>= 1.70）：

```bash
rustc --version
cargo --version
```

### 2. 构建项目

```bash
git clone https://github.com/minzuuniversity/sqlrustgo.git
cd sqlrustgo
cargo build --release
```

### 3. 运行测试

```bash
cargo test
```

## 支持的 SQL 语句

### CREATE TABLE

```sql
CREATE TABLE users (
    id INT,
    name TEXT,
    age INT
);
```

### INSERT

```sql
INSERT INTO users (id, name, age) VALUES (1, 'Alice', 25);
```

### SELECT

```sql
SELECT * FROM users;
SELECT id, name FROM users WHERE age >= 18;
SELECT * FROM users ORDER BY age DESC LIMIT 10;
```

### UPDATE

```sql
UPDATE users SET age = 26 WHERE id = 1;
```

### DELETE

```sql
DELETE FROM users WHERE id = 1;
```

## 架构说明

SQLRustGo 采用三层架构：

1. **解析层**: 将 SQL 文本解析为 AST
2. **执行层**: 执行查询计划
3. **存储层**: 管理数据的持久化

## API 文档

### Parser

```rust
use sqlrustgo::parser::parser::Parser;

let mut parser = Parser::new("SELECT * FROM users");
let stmt = parser.parse().unwrap();
```

### StorageEngine

```rust
use sqlrustgo::storage::StorageEngine;
use sqlrustgo::types::{Column, DataType, Schema, Row, Value};

let mut engine = StorageEngine::new("data");
let schema = Schema::new(vec![
    Column { name: "id".to_string(), data_type: DataType::Integer },
]);
engine.create_table("users", schema).unwrap();
```
