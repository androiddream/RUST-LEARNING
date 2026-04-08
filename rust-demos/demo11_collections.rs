// ====================================================
// Demo 11: 常用集合（Collections）
// ====================================================
// Rust 标准库提供三种最常用的集合类型：
//   - Vec<T>       动态数组（有序，可重复）
//   - HashMap<K,V> 哈希映射（键值对，无序）
//   - HashSet<T>   哈希集合（无序，唯一）
//
// 编译运行：
//   rustc demo11_collections.rs -o demo11_collections
//   ./demo11_collections
// ====================================================

use std::collections::{HashMap, HashSet};

fn main() {
    println!("=== Demo 11: 常用集合 ===\n");

    demo_vec();
    demo_hashmap();
    demo_hashset();
    demo_string_ops();
}

// ── Vec<T>：动态数组 ──────────────────────────────────────
// 元素类型相同，存储在堆上，长度可动态增减。
fn demo_vec() {
    println!("--- 1. Vec<T> 动态数组 ---");

    // 创建空 Vec，push 添加元素
    let mut scores: Vec<i32> = Vec::new();
    scores.push(85);
    scores.push(92);
    scores.push(78);
    scores.push(96);
    scores.push(70);
    println!("  成绩列表：{:?}", scores);

    // vec! 宏快速创建
    let primes = vec![2, 3, 5, 7, 11, 13];
    println!("  前6个质数：{:?}", primes);

    // 索引访问 vs get()（推荐后者，更安全）
    println!("  第一个成绩：{}", scores[0]);           // 越界会 panic
    println!("  第三个成绩：{:?}", scores.get(2));     // 返回 Option，安全

    // 遍历并修改
    let mut nums = vec![1, 2, 3, 4, 5];
    for n in &mut nums {
        *n *= 2; // *n 解引用后修改
    }
    println!("  每项乘以2：{:?}", nums);

    // 常用方法
    println!("  长度：{}，总和：{}", scores.len(), scores.iter().sum::<i32>());
    scores.sort();
    println!("  排序后：{:?}", scores);
    scores.dedup(); // 去除连续重复（排序后才有效）

    // retain：保留满足条件的元素
    let mut evens = vec![1, 2, 3, 4, 5, 6];
    evens.retain(|&x| x % 2 == 0);
    println!("  只保留偶数：{:?}", evens);

    // 切片操作
    let v = vec![10, 20, 30, 40, 50];
    let slice = &v[1..4]; // 借用 v[1], v[2], v[3]
    println!("  切片 [1..4]：{:?}", slice);

    println!();
}

// ── HashMap<K, V>：哈希映射 ───────────────────────────────
// 通过 key 快速查找 value，平均 O(1) 时间复杂度。
fn demo_hashmap() {
    println!("--- 2. HashMap<K, V> 哈希映射 ---");

    let mut scores: HashMap<String, u32> = HashMap::new();

    // 插入键值对
    scores.insert("Alice".to_string(), 95);
    scores.insert("Bob".to_string(), 82);
    scores.insert("Carol".to_string(), 88);
    println!("  初始分数表：{:?}", scores);

    // 查询
    if let Some(score) = scores.get("Alice") {
        println!("  Alice 的分数：{}", score);
    }

    // entry API：只在键不存在时插入（常用！）
    scores.entry("Dave".to_string()).or_insert(75);
    scores.entry("Alice".to_string()).or_insert(0); // Alice 已存在，不会覆盖
    println!("  entry 后：Dave={:?}, Alice={:?}", scores.get("Dave"), scores.get("Alice"));

    // 基于旧值更新（统计词频的经典写法）
    let text = "hello world hello rust world hello";
    let mut word_count: HashMap<&str, u32> = HashMap::new();
    for word in text.split_whitespace() {
        let count = word_count.entry(word).or_insert(0);
        *count += 1; // 解引用可变引用后累加
    }
    println!("  词频统计：{:?}", word_count);

    // 遍历（HashMap 无序，每次顺序可能不同）
    println!("  所有学生成绩：");
    // 按 key 排序后遍历，结果稳定
    let mut sorted_keys: Vec<&String> = scores.keys().collect();
    sorted_keys.sort();
    for key in sorted_keys {
        println!("    {} → {}", key, scores[key]);
    }

    // 删除
    scores.remove("Bob");
    println!("  删除 Bob 后，contains Bob: {}", scores.contains_key("Bob"));

    println!();
}

// ── HashSet<T>：哈希集合 ──────────────────────────────────
// 集合中每个元素都是唯一的，常用于去重和集合运算。
fn demo_hashset() {
    println!("--- 3. HashSet<T> 哈希集合 ---");

    let mut fruits: HashSet<&str> = HashSet::new();
    fruits.insert("苹果");
    fruits.insert("香蕉");
    fruits.insert("橙子");
    fruits.insert("苹果"); // 重复，会被忽略
    println!("  水果集合（自动去重）：{:?}", fruits);
    println!("  集合大小：{}", fruits.len());

    // 成员检测 O(1)
    println!("  包含香蕉：{}", fruits.contains("香蕉"));
    println!("  包含葡萄：{}", fruits.contains("葡萄"));

    // 集合运算
    let set_a: HashSet<i32> = [1, 2, 3, 4, 5].iter().cloned().collect();
    let set_b: HashSet<i32> = [3, 4, 5, 6, 7].iter().cloned().collect();

    // 交集
    let intersection: HashSet<&i32> = set_a.intersection(&set_b).collect();
    println!("  A∩B 交集：{:?}", intersection);

    // 并集
    let union: HashSet<&i32> = set_a.union(&set_b).collect();
    println!("  A∪B 并集：{:?}", union);

    // 差集（A 中有但 B 中没有）
    let diff: HashSet<&i32> = set_a.difference(&set_b).collect();
    println!("  A-B 差集：{:?}", diff);

    // 子集判断
    let small: HashSet<i32> = [3, 4].iter().cloned().collect();
    println!("  {{3,4}} 是 A 的子集：{}", small.is_subset(&set_a));

    println!();
}

// ── String 操作补充 ────────────────────────────────────────
// String 本质上是 Vec<u8>（堆上的 UTF-8 字节序列）
fn demo_string_ops() {
    println!("--- 4. String 常用操作 ---");

    let mut s = String::from("Hello");
    s.push(' ');            // 追加字符
    s.push_str("Rust!");    // 追加字符串切片
    println!("  追加后：{}", s);

    // 格式化拼接（不消耗所有权，推荐）
    let s1 = String::from("foo");
    let s2 = String::from("bar");
    let s3 = format!("{}-{}", s1, s2); // s1, s2 仍有效
    println!("  format! 拼接：{}", s3);

    // 字符串切片与长度
    let hello = "你好，世界"; // &str，UTF-8 编码
    println!("  字节长度：{}，字符数：{}", hello.len(), hello.chars().count());

    // 按字符遍历（不要按字节索引，中文是多字节的）
    print!("  逐字符输出：");
    for c in hello.chars() {
        print!("[{}]", c);
    }
    println!();

    // contains / starts_with / ends_with / find
    let sentence = "Rust is safe and fast";
    println!("  包含 'safe'：{}", sentence.contains("safe"));
    println!("  以 'Rust' 开头：{}", sentence.starts_with("Rust"));
    println!("  以 'fast' 结尾：{}", sentence.ends_with("fast"));

    // split 与 collect
    let words: Vec<&str> = sentence.split_whitespace().collect();
    println!("  单词列表：{:?}", words);
    println!("  单词数量：{}", words.len());

    // trim / to_uppercase / replace
    let messy = "  hello world  ";
    println!("  trim 后：\"{}\"", messy.trim());
    println!("  大写：{}", sentence.to_uppercase());
    println!("  替换：{}", sentence.replace("safe", "memory-safe"));
}
