# 架构设计文档

## 1. 概述

SQLRustGo 采用模块化架构设计，分为解析层、执行层和存储层三个核心模块。各模块通过明确的接口进行通信，实现关注点分离。

## 2. 架构图

```mermaid
graph TB
    subgraph Parser[解析层]
        A[SQL Text] --> B[Lexer]
        B --> C[Token Stream]
        C --> D[Parser]
        D --> E[AST]
    end
    subgraph Planner[计划层]
        E --> F[Logical Plan]
        F --> G[Physical Plan]
    end
    subgraph Executor[执行层]
        G --> H[TableScan]
        H --> I[Filter]
        I --> J[Result]
    end
    subgraph Storage[存储层]
        H --> K[Buffer Pool]
        K --> L[Disk Manager]
        L --> M[Disk File]
    end
```

## 3. 模块设计

### 3.1 解析层 (Parser)

- **Token**: 定义所有 SQL 关键字和符号的枚举
- **Lexer**: 将 SQL 文本转换为 Token 序列
- **Parser**: 将 Token 序列解析为 AST（抽象语法树）
- **Statement**: 支持 SELECT、INSERT、UPDATE、DELETE、CREATE TABLE

### 3.2 执行层 (Executor)

- **Executor Trait**: 定义执行器接口
- **TableScan**: 全表扫描执行器，从存储层读取数据
- **Filter**: 过滤执行器，根据条件筛选行
- **ResultSet**: 结果集封装，包含 Schema 和 Row 数据

### 3.3 存储层 (Storage)

- **StorageEngine**: 存储引擎核心，管理表的创建、读写
- **Table**: 内存中的表数据结构
- **Schema**: 表结构定义（列名、数据类型）
- **Row**: 数据行
- **Page**: 磁盘页结构（4KB）
- **BufferPool**: 缓冲区管理器（LRU 替换策略）
- **DiskManager**: 磁盘文件管理

## 4. 数据流

1. 用户输入 SQL 语句
2. Lexer 进行词法分析，生成 Token 序列
3. Parser 进行语法分析，生成 AST（Statement）
4. 根据 Statement 类型创建对应的执行器
5. 执行器调用存储引擎读取/写入数据
6. 存储引擎通过 BufferPool 管理内存中的页
7. DiskManager 负责页的磁盘读写
8. 执行器返回 ResultSet

## 5. 技术选型

- **语言**: Rust（内存安全、零成本抽象）
- **序列化**: serde + serde_json（数据持久化）
- **错误处理**: thiserror（自定义错误类型）
- **测试**: 内置测试框架 + pretty_assertions
- **CI**: GitHub Actions

## 6. 接口设计

### 6.1 解析层接口

```rust
pub struct Parser;
impl Parser {
    pub fn new(input: &str) -> Self;
    pub fn parse(&mut self) -> Result<Statement>;
}
```

### 6.2 执行层接口

```rust
pub trait Executor {
    fn execute(&mut self) -> Result<ResultSet>;
    fn schema(&self) -> &Schema;
}
```

### 6.3 存储层接口

```rust
pub struct StorageEngine;
impl StorageEngine {
    pub fn new(data_dir: &str) -> Self;
    pub fn create_table(&mut self, name: &str, schema: Schema) -> Result<()>;
    pub fn scan_table(&self, name: &str) -> Result<Vec<Row>>;
    pub fn insert_row(&mut self, table_name: &str, row: Row) -> Result<()>;
}
```
