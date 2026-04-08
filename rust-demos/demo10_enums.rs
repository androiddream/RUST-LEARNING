// ====================================================
// Demo 10: 枚举（Enum）与模式匹配（Pattern Matching）
// ====================================================
// Rust 的枚举比其他语言更强大：每个变体可以携带不同类型的数据。
// 配合 match 做穷举模式匹配，编译器会强制你处理所有情况。
//
// 编译运行：
//   rustc demo10_enums.rs -o demo10_enums
//   ./demo10_enums
// ====================================================

// ── 自定义枚举：硬币 ────────────────────────────────────
#[derive(Debug)]
enum Coin {
    Penny,          // 1 分，无附加数据
    Nickel,         // 5 分
    Dime,           // 10 分
    Quarter(State), // 25 分，携带一个 State 枚举值（枚举嵌套枚举）
}

#[derive(Debug)]
#[allow(dead_code)]
enum State {
    Alaska,
    Arizona,
    California,
}

// ── Option<T>：用枚举代替空指针 ─────────────────────────
// Rust 没有 null，用标准库的 Option<T> 表示"可能有值，可能没有"。
// Option<T> 定义如下（已内置，无需 use）：
//   enum Option<T> {
//       Some(T),   // 有值
//       None,      // 没有值
//   }

// ── Result<T, E>：用枚举表示成功或失败 ──────────────────
// Result<T, E> 是 Rust 错误处理的核心枚举（已内置）：
//   enum Result<T, E> {
//       Ok(T),    // 成功，携带返回值
//       Err(E),   // 失败，携带错误信息
//   }

// ── 自定义枚举：消息类型（每个变体数据结构不同） ───────────
#[derive(Debug)]
enum Message {
    Quit,                        // 无数据
    Move { x: i32, y: i32 },    // 匿名结构体
    Write(String),               // 单个 String
    ChangeColor(u8, u8, u8),     // 三元组 (R, G, B)
}

impl Message {
    // 枚举也可以定义方法
    fn describe(&self) {
        match self {
            Message::Quit => println!("  退出程序"),
            Message::Move { x, y } => println!("  移动到 ({}, {})", x, y),
            Message::Write(text) => println!("  写入文本：{}", text),
            Message::ChangeColor(r, g, b) => println!("  修改颜色为 RGB({},{},{})", r, g, b),
        }
    }
}

fn main() {
    println!("=== Demo 10: 枚举与模式匹配 ===\n");

    // ── 1. match 基础用法 ────────────────────────────────
    println!("--- 1. match 匹配枚举 ---");
    let coins = vec![
        Coin::Penny,
        Coin::Nickel,
        Coin::Dime,
        Coin::Quarter(State::Alaska),
        Coin::Quarter(State::California),
    ];
    for coin in &coins {
        let value = coin_value(coin);
        println!("  {:?} = {} 分", coin, value);
    }

    // ── 2. Option<T> 的使用 ──────────────────────────────
    println!("\n--- 2. Option<T> 处理可能为空的值 ---");
    let numbers = vec![10, 20, 30];

    // vec.get() 返回 Option<&T>，不会越界崩溃
    match numbers.get(1) {
        Some(val) => println!("  索引 1 的值：{}", val),
        None => println!("  索引越界，没有值"),
    }
    match numbers.get(99) {
        Some(val) => println!("  索引 99 的值：{}", val),
        None => println!("  索引 99 越界，安全返回 None"),
    }

    // if let：只关心一种情况时，比 match 更简洁
    if let Some(v) = numbers.get(2) {
        println!("  用 if let：索引 2 = {}", v);
    }

    // ── 3. Option 方法：unwrap_or / map ──────────────────
    println!("\n--- 3. Option 常用方法 ---");
    let maybe: Option<i32> = Some(42);
    let none: Option<i32> = None;

    println!("  maybe.unwrap_or(0) = {}", maybe.unwrap_or(0)); // 42
    println!("  none.unwrap_or(0)  = {}", none.unwrap_or(0));  // 0（默认值）

    // map：对 Some 里的值做变换，None 则直接传递
    let doubled = maybe.map(|v| v * 2);
    println!("  maybe.map(|v| v*2) = {:?}", doubled); // Some(84)

    // ── 4. 携带数据的枚举 & 多种变体 ─────────────────────
    println!("\n--- 4. 携带不同数据的枚举变体 ---");
    let messages = vec![
        Message::Quit,
        Message::Move { x: 10, y: 20 },
        Message::Write(String::from("你好，Rust！")),
        Message::ChangeColor(255, 128, 0),
    ];
    for msg in &messages {
        msg.describe();
    }

    // ── 5. match 的守卫（guard）和绑定 ───────────────────
    println!("\n--- 5. match 守卫条件 ---");
    let num = 7;
    let desc = match num {
        n if n < 0 => "负数",
        0 => "零",
        1..=9 => "个位数",  // 范围匹配
        _ => "更大的数",
    };
    println!("  {} 是：{}", num, desc);

    // ── 6. 解构元组与结构体 ──────────────────────────────
    println!("\n--- 6. 解构（Destructuring）---");
    let point = (3, -5);
    let (px, py) = point; // 解构元组
    println!("  点坐标：x={}, y={}", px, py);

    // 解构枚举内嵌结构体
    let msg = Message::Move { x: 100, y: 200 };
    if let Message::Move { x, y } = msg {
        println!("  解构 Move：x={}, y={}", x, y);
    }
}

// 根据硬币类型返回分值
fn coin_value(coin: &Coin) -> u32 {
    match coin {
        Coin::Penny => 1,
        Coin::Nickel => 5,
        Coin::Dime => 10,
        Coin::Quarter(state) => {
            // 变体携带的数据也可以在 match 中解构绑定
            println!("    （这是来自 {:?} 的特别版 Quarter）", state);
            25
        }
    }
}
