# 用户故事

## US-001: 执行 SELECT 查询

**作为** 用户
**我想要** 执行 SELECT 查询语句
**以便于** 从数据库中检索数据

**验收标准：**
- 支持基本的 SELECT 语句（SELECT * FROM table）
- 支持 WHERE 条件过滤
- 支持 ORDER BY 排序
- 支持 LIMIT 限制返回行数
- 返回结果以表格形式展示

## US-002: 执行 INSERT 操作

**作为** 用户
**我想要** 执行 INSERT 语句
**以便于** 向数据库中插入新数据

**验收标准：**
- 支持 INSERT INTO table (col1, col2) VALUES (val1, val2)
- 支持插入多条记录
- 数据类型自动转换和校验
- 插入后数据可立即查询

## US-003: 执行 UPDATE 操作

**作为** 用户
**我想要** 执行 UPDATE 语句
**以便于** 修改数据库中的现有数据

**验收标准：**
- 支持 UPDATE table SET col = val WHERE condition
- 支持 WHERE 条件过滤
- 返回更新的行数
- 未匹配条件时返回 0 行

## US-004: 执行 DELETE 操作

**作为** 用户
**我想要** 执行 DELETE 语句
**以便于** 删除数据库中的数据

**验收标准：**
- 支持 DELETE FROM table WHERE condition
- 支持 WHERE 条件过滤
- 返回删除的行数
- 删除操作不可逆（需确认）

## US-005: 创建数据表

**作为** 用户
**我想要** 执行 CREATE TABLE 语句
**以便于** 定义数据库表结构

**验收标准：**
- 支持 CREATE TABLE table (col1 INT, col2 TEXT)
- 支持 INTEGER、FLOAT、TEXT、BOOLEAN 类型
- 表名不能重复
- 创建后表可立即使用

## US-006: 查看表列表

**作为** 用户
**我想要** 查看所有数据表
**以便于** 了解数据库结构

**验收标准：**
- 提供命令列出所有表名
- 显示表的基本信息
