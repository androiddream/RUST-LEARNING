// ====================================================
// Demo 12: 闭包（Closures）与函数式编程
// ====================================================
// 闭包是可以"捕获"外部环境变量的匿名函数。
// Rust 的闭包是零成本抽象：编译器会内联优化，无运行时开销。
//
// 三种闭包 trait（决定如何捕获环境）：
//   Fn      —— 不可变借用捕获（最常用）
//   FnMut   —— 可变借用捕获
//   FnOnce  —— 转移所有权捕获（只能调用一次）
//
// 编译运行：
//   rustc demo12_closures.rs -o demo12_closures
//   ./demo12_closures
// ====================================================

fn main() {
    println!("=== Demo 12: 闭包与函数式编程 ===\n");

    demo_basic_closures();
    demo_closure_captures();
    demo_iterator_methods();
    demo_higher_order_functions();
    demo_move_closures();
}

// ── 1. 闭包基础语法 ───────────────────────────────────────
fn demo_basic_closures() {
    println!("--- 1. 闭包基础语法 ---");

    // 普通函数
    fn add_one_fn(x: i32) -> i32 { x + 1 }

    // 等价的闭包（|参数| 表达式）
    let add_one = |x: i32| x + 1;      // 单行，省略花括号
    let square  = |x: i32| { x * x };  // 多行，需要花括号

    println!("  add_one(5)  = {}", add_one(5));
    println!("  add_one_fn(5) = {}", add_one_fn(5));
    println!("  square(7)   = {}", square(7));

    // 闭包可以推断类型，不必写类型注解
    let multiply = |x, y| x * y; // 编译器根据第一次调用推断类型
    println!("  multiply(3, 4) = {}", multiply(3, 4));

    // 无参数闭包
    let greet = || println!("  你好，Rust！");
    greet();

    println!();
}

// ── 2. 闭包捕获外部变量 ──────────────────────────────────
fn demo_closure_captures() {
    println!("--- 2. 闭包捕获外部变量 ---");

    // Fn：不可变借用
    let threshold = 10;
    let is_big = |x: i32| x > threshold; // 借用 threshold
    println!("  15 > {} : {}", threshold, is_big(15));
    println!("  5  > {} : {}", threshold, is_big(5));
    // threshold 此后仍可使用

    // FnMut：可变借用（闭包本身需要 mut）
    let mut count = 0;
    let mut increment = || {
        count += 1; // 可变借用 count
        count
    };
    println!("  调用1次后 count = {}", increment());
    println!("  调用2次后 count = {}", increment());
    println!("  调用3次后 count = {}", increment());
    // increment 结束使用后，count 可以再次被访问
    drop(increment); // 显式释放可变借用
    println!("  最终 count = {}", count);

    println!();
}

// ── 3. 迭代器方法（Iterator adapters） ───────────────────
// 迭代器是懒执行的（lazy），只有在消费时才真正计算。
fn demo_iterator_methods() {
    println!("--- 3. 迭代器 + 闭包组合 ---");

    let numbers = vec![1, 2, 3, 4, 5, 6, 7, 8, 9, 10];

    // map：转换每个元素，返回新迭代器
    let doubled: Vec<i32> = numbers.iter()
        .map(|&x| x * 2)
        .collect();
    println!("  map 翻倍：{:?}", doubled);

    // filter：筛选满足条件的元素
    let evens: Vec<&i32> = numbers.iter()
        .filter(|&&x| x % 2 == 0)
        .collect();
    println!("  filter 偶数：{:?}", evens);

    // filter + map（链式）：先筛选再变换
    let result: Vec<i32> = numbers.iter()
        .filter(|&&x| x % 2 != 0) // 保留奇数
        .map(|&x| x * x)           // 求平方
        .collect();
    println!("  奇数的平方：{:?}", result);

    // fold（相当于 reduce）：将所有元素累积成一个值
    let sum = numbers.iter().fold(0, |acc, &x| acc + x);
    println!("  fold 求和：{}", sum);

    // sum / product：常用聚合
    let total: i32 = numbers.iter().sum();
    let product: i32 = vec![1, 2, 3, 4, 5].iter().product();
    println!("  sum = {}，product(1..5) = {}", total, product);

    // any / all：短路求值
    let has_even = numbers.iter().any(|&x| x % 2 == 0);
    let all_pos  = numbers.iter().all(|&x| x > 0);
    println!("  any 偶数：{}，all 正数：{}", has_even, all_pos);

    // find：找到第一个满足条件的元素
    let first_gt5 = numbers.iter().find(|&&x| x > 5);
    println!("  第一个 >5 的元素：{:?}", first_gt5);

    // position：找到第一个满足条件的索引
    let pos = numbers.iter().position(|&x| x == 7);
    println!("  7 的索引：{:?}", pos);

    // enumerate：遍历时同时获取索引
    print!("  enumerate：");
    for (i, val) in numbers.iter().enumerate().take(4) {
        print!("[{}]={} ", i, val);
    }
    println!();

    // zip：将两个迭代器逐一配对
    let names = vec!["Alice", "Bob", "Carol"];
    let ages  = vec![25, 30, 28];
    let paired: Vec<(&&str, &i32)> = names.iter().zip(ages.iter()).collect();
    println!("  zip 配对：{:?}", paired);

    // flat_map：先 map 后 flatten
    let words = vec!["hello world", "rust is cool"];
    let single_words: Vec<&str> = words.iter()
        .flat_map(|s| s.split_whitespace())
        .collect();
    println!("  flat_map 拆词：{:?}", single_words);

    // take / skip：前N个 / 跳过前N个
    let first3: Vec<&i32> = numbers.iter().take(3).collect();
    let skip5: Vec<&i32>  = numbers.iter().skip(5).collect();
    println!("  take(3)：{:?}", first3);
    println!("  skip(5)：{:?}", skip5);

    println!();
}

// ── 4. 高阶函数（接受或返回闭包的函数） ──────────────────
fn demo_higher_order_functions() {
    println!("--- 4. 高阶函数 ---");

    // 接受闭包作为参数（参数类型为 Fn trait）
    let nums = vec![1, 2, 3, 4, 5];
    println!("  apply_to_each(x*3)：{:?}", apply_to_each(&nums, |x| x * 3));
    println!("  apply_to_each(x+10)：{:?}", apply_to_each(&nums, |x| x + 10));

    // 返回闭包的函数（需要 Box<dyn Fn>）
    let add5  = make_adder(5);
    let add10 = make_adder(10);
    println!("  make_adder(5)(3)  = {}", add5(3));
    println!("  make_adder(10)(3) = {}", add10(3));

    // 将函数指针当作闭包传递
    let doubled: Vec<i32> = nums.iter().map(|&x| double(x)).collect();
    println!("  用函数指针 double：{:?}", doubled);
    // 也可以直接写函数名（函数强制转换为 fn 指针）
    let tripled: Vec<i32> = nums.iter().copied().map(triple).collect();
    println!("  用函数名 triple：{:?}", tripled);

    println!();
}

// 接受切片和闭包，对每个元素应用闭包，返回新 Vec
fn apply_to_each(list: &[i32], f: impl Fn(i32) -> i32) -> Vec<i32> {
    list.iter().map(|&x| f(x)).collect()
}

// 返回一个加法闭包（用 Box<dyn Fn> 装箱，因为大小不固定）
fn make_adder(n: i32) -> Box<dyn Fn(i32) -> i32> {
    Box::new(move |x| x + n) // move 让闭包获得 n 的所有权
}

fn double(x: i32) -> i32 { x * 2 }
fn triple(x: i32) -> i32 { x * 3 }

// ── 5. move 闭包：转移所有权 ─────────────────────────────
// 当闭包需要比外部变量活得更久时（如传给线程），用 move。
fn demo_move_closures() {
    println!("--- 5. move 闭包 ---");

    let data = vec![1, 2, 3];
    // move 让闭包获取 data 的所有权，而非借用
    let printer = move || {
        println!("  闭包拥有的数据：{:?}", data);
    };
    // println!("{:?}", data); // ❌ data 已被 move 进闭包
    printer(); // 可以多次调用（Fn trait）
    printer();

    // 实际场景：配合 std::thread::spawn 使用
    // std::thread::spawn(move || { /* 使用 data */ });
    println!("  （move 闭包常用于跨线程传递数据）");
    println!();
}
