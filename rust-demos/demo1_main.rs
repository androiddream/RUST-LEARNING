fn main() {
    println!("=== Demo 1: 基本变量、控制流、函数 ===");

    let name = String::from("Rust 初学者");
    let v = vec![1, 2, 3];

    println!("你好，{}!", name);

    for i in &v {
        println!("元素: {} -> 2倍 = {}", i, double(*i));
    }

    let n = 7;
    match n % 2 {
        0 => println!("{} 是偶数", n),
        1 => println!("{} 是奇数", n),
        _ => unreachable!(),
    }
}

fn double(x: i32) -> i32 {
    x * 2
}
