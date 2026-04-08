use std::fs::File;
use std::io::{self, Read};

fn main() {
    println!("=== Demo 3: 错误处理 ===");

    match read_file("./test.txt") {
        Ok(content) => println!("读取成功: {}", content),
        Err(e) => println!("读取文件失败: {}", e),
    }

    if let Err(e) = try_parse_int("23a") {
        println!("解析失败: {}", e);
    }
}

fn read_file(path: &str) -> Result<String, io::Error> {
    let mut file = File::open(path)?;
    let mut contents = String::new();
    file.read_to_string(&mut contents)?;
    Ok(contents)
}

fn try_parse_int(input: &str) -> Result<i32, String> {
    input
        .trim()
        .parse::<i32>()
        .map_err(|e| format!("解析 '{}' 失败: {}", input, e))
}
