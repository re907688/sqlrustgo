use sqlrustgo::Result;

fn main() -> Result<()> {
    println!("SQLRustGo - 简化 SQL 数据库引擎 v1.0.0");
    println!("============================================");
    println!("支持的 SQL 语句: SELECT, INSERT, UPDATE, DELETE");
    println!("输入 SQL 语句执行，或输入 'quit' 退出");
    println!();
    Ok(())
}
