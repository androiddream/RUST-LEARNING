// ====================================================
// Demo 9: 所有权（Ownership）与借用（Borrowing）
// ====================================================
// Rust 的核心特性之一：内存安全通过所有权系统保证，
// 不需要垃圾回收器（GC），也不需要手动 free。
//
// 编译运行：
//   rustc demo9_ownership.rs -o demo9_ownership
//   ./demo9_ownership
// ====================================================

fn main() {
    println!("=== Demo 9: 所有权与借用 ===\n");

    // ── 1. 所有权基础 ──────────────────────────────────
    // 每个值都有一个"所有者"（owner），同一时刻只能有一个所有者。
    // 当所有者离开作用域，该值会被自动释放（drop）。
    println!("--- 1. 所有权转移（Move）---");
    {
        let s1 = String::from("hello"); // s1 是 "hello" 的所有者
        let s2 = s1;                    // 所有权从 s1 转移（move）到 s2
        // println!("{}", s1);          // ❌ 编译错误！s1 已失效，不能再用
        println!("s2 = {}", s2);        // ✅ 只有 s2 有效
    } // s2 在此处超出作用域，内存自动释放

    // ── 2. 克隆（Clone） ────────────────────────────────
    // 如果想让两个变量都拥有数据，需要显式克隆（深拷贝）。
    println!("\n--- 2. 克隆（Clone）---");
    let s1 = String::from("world");
    let s2 = s1.clone(); // 深拷贝整个字符串数据
    println!("s1 = {}，s2 = {}（两者独立）", s1, s2);

    // ── 3. Copy 类型 ────────────────────────────────────
    // 基本类型（整数、浮点、bool、char）存储在栈上，赋值时自动复制。
    println!("\n--- 3. Copy 类型（栈上数据自动复制）---");
    let x = 5;
    let y = x; // i32 实现了 Copy，x 仍然有效
    println!("x = {}，y = {}（都有效）", x, y);

    // ── 4. 不可变引用（Shared Reference &T） ────────────
    // 引用允许使用值但不获取所有权，"借用"而非"拿走"。
    // 同一时刻可以有多个不可变引用（只读共享）。
    println!("\n--- 4. 不可变引用（&T）---");
    let s = String::from("Rust 语言");
    let len = calculate_length(&s); // 传递引用，s 的所有权不转移
    println!("\"{}\" 的长度是 {} 字节", s, len); // s 仍然有效

    // ── 5. 可变引用（Mutable Reference &mut T） ─────────
    // 可变引用允许修改借用的值。
    // 限制：同一作用域内，同一数据只能有 **一个** 可变引用（防止数据竞争）。
    println!("\n--- 5. 可变引用（&mut T）---");
    let mut s = String::from("hello");
    append_world(&mut s);
    println!("追加后：{}", s);

    // ── 6. 借用规则总结 ─────────────────────────────────
    println!("\n--- 6. 借用规则演示 ---");
    let mut data = String::from("数据");

    let r1 = &data;        // ✅ 不可变引用 #1
    let r2 = &data;        // ✅ 不可变引用 #2（可以同时有多个）
    println!("r1={}, r2={}", r1, r2);
    // r1、r2 在上一行之后不再使用，编译器判定其生命周期结束

    let r3 = &mut data;    // ✅ 现在可以创建可变引用（前面的 r1/r2 已不活跃）
    r3.push_str("，已修改");
    println!("r3={}", r3);

    // ── 7. 切片（Slice） ─────────────────────────────────
    // 切片是对某段连续数据的引用，不持有所有权。
    println!("\n--- 7. 字符串切片（&str）---");
    let sentence = String::from("hello world");
    let word = first_word(&sentence);
    println!("第一个单词：{}", word);
    // sentence 仍然有效，word 只是对其中一段的引用
}

// 接受字符串的不可变引用，返回长度（字节数）
fn calculate_length(s: &String) -> usize {
    s.len() // 函数结束后，引用失效，但原始数据 s 不会被释放
}

// 接受字符串的可变引用，向其追加内容
fn append_world(s: &mut String) {
    s.push_str(", world");
}

// 返回字符串切片（&str），指向第一个空格前的部分
fn first_word(s: &str) -> &str {
    let bytes = s.as_bytes();
    for (i, &byte) in bytes.iter().enumerate() {
        if byte == b' ' {
            return &s[..i]; // 返回从开头到空格的切片
        }
    }
    &s[..] // 没有空格则返回整串
}
