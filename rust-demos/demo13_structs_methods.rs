// ====================================================
// Demo 13: 结构体（Struct）与方法（Methods）
// ====================================================
// Rust 使用 struct 定义自定义数据类型，通过 impl 块为其添加方法。
// 这是 Rust 面向对象编程风格的核心（Rust 没有类，但有结构体+方法）。
//
// 涵盖内容：
//   - 普通结构体、元组结构体、单元结构体
//   - impl 块：关联函数（构造器）和方法
//   - 方法接收器：&self / &mut self / self
//   - 结构体更新语法
//   - #[derive] 自动实现常用 trait
//   - Display：自定义打印格式
//
// 编译运行：
//   rustc demo13_structs_methods.rs -o demo13_structs_methods
//   ./demo13_structs_methods
// ====================================================

use std::fmt;

fn main() {
    println!("=== Demo 13: 结构体与方法 ===\n");

    demo_struct_basics();
    demo_methods();
    demo_tuple_structs();
    demo_builder_pattern();
    demo_display_debug();
}

// ============================================================
// 1. 结构体基础
// ============================================================

// 普通结构体：命名字段
// #[derive(Debug)] 自动生成调试打印格式，方便 {:?} 输出
#[derive(Debug, Clone)]
struct Point {
    x: f64,
    y: f64,
}

// 结构体可以有多个impl块（Rust 允许分散定义）
impl Point {
    // ── 关联函数（Associated Function）──
    // 第一个参数不是 self，通过 Point:: 调用，类似其他语言的"静态方法"。
    // 习惯上用 new() 作为构造器名称。
    fn new(x: f64, y: f64) -> Self {
        Self { x, y } // 字段名和变量名相同时可以简写
    }

    // 原点
    fn origin() -> Self {
        Self { x: 0.0, y: 0.0 }
    }

    // ── 方法（Method）——&self 不可变借用 ──
    // &self 是 self: &Self 的语法糖，表示不可变借用，不消耗所有权。
    fn distance_from_origin(&self) -> f64 {
        (self.x * self.x + self.y * self.y).sqrt()
    }

    fn distance_to(&self, other: &Point) -> f64 {
        let dx = self.x - other.x;
        let dy = self.y - other.y;
        (dx * dx + dy * dy).sqrt()
    }

    // ── 方法——&mut self 可变借用 ──
    // 调用者的变量需要声明为 mut。
    fn translate(&mut self, dx: f64, dy: f64) {
        self.x += dx;
        self.y += dy;
    }

    // ── 方法──self 转移所有权 ──
    // 调用后原变量失效，适合"消耗自身并返回新值"的场景。
    fn reflect_x(self) -> Self {
        Self { x: -self.x, ..self } // 结构体更新语法：其余字段保持不变
    }
}

impl fmt::Display for Point {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "({:.2}, {:.2})", self.x, self.y)
    }
}

fn demo_struct_basics() {
    println!("--- 1. 结构体基础 ---");

    let origin = Point::origin();
    let p1 = Point::new(3.0, 4.0);
    let p2 = Point::new(6.0, 8.0);

    println!("  原点：{}", origin);
    println!("  p1：{}，到原点距离：{:.2}", p1, p1.distance_from_origin());
    println!("  p2：{}，到原点距离：{:.2}", p2, p2.distance_from_origin());
    println!("  p1 到 p2 的距离：{:.2}", p1.distance_to(&p2));

    // 可变方法
    let mut p3 = Point::new(1.0, 1.0);
    println!("  平移前：{}", p3);
    p3.translate(2.0, -1.0);
    println!("  平移后：{}", p3);

    // 结构体更新语法：基于已有结构体创建新的
    let p4 = Point { x: 10.0, ..p3 }; // 只改 x，y 从 p3 取
    println!("  更新语法创建 p4：{}", p4);

    // reflect_x 消耗 p4
    let p5 = p4.reflect_x();
    println!("  p4.reflect_x() = {}", p5);

    println!();
}

// ============================================================
// 2. 更完整的结构体示例：矩形
// ============================================================

#[derive(Debug, Clone)]
struct Rectangle {
    width: f64,
    height: f64,
}

impl Rectangle {
    fn new(width: f64, height: f64) -> Self {
        assert!(width > 0.0 && height > 0.0, "宽高必须为正数");
        Self { width, height }
    }

    fn square(side: f64) -> Self {
        Self::new(side, side) // 关联函数可以调用其他关联函数
    }

    fn area(&self) -> f64 {
        self.width * self.height
    }

    fn perimeter(&self) -> f64 {
        2.0 * (self.width + self.height)
    }

    // 判断 self 是否能容纳 other（可以旋转）
    fn can_hold(&self, other: &Rectangle) -> bool {
        (self.width > other.width && self.height > other.height)
            || (self.width > other.height && self.height > other.width)
    }

    // 缩放：返回新矩形（不修改自身）
    fn scale(&self, factor: f64) -> Self {
        Self {
            width:  self.width  * factor,
            height: self.height * factor,
        }
    }

    // 方法链（Fluent API）：&mut self 返回 &mut Self
    fn set_width(&mut self, w: f64) -> &mut Self {
        self.width = w;
        self
    }
    fn set_height(&mut self, h: f64) -> &mut Self {
        self.height = h;
        self
    }
}

impl fmt::Display for Rectangle {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "Rectangle({}x{})", self.width, self.height)
    }
}

fn demo_methods() {
    println!("--- 2. Rectangle 结构体方法 ---");

    let rect1 = Rectangle::new(10.0, 5.0);
    let rect2 = Rectangle::new(3.0, 2.0);
    let sq    = Rectangle::square(4.0);

    println!("  rect1：{}，面积：{}，周长：{}", rect1, rect1.area(), rect1.perimeter());
    println!("  sq：{:?}（Debug 格式）", sq); // :? 用 Debug，: 用 Display
    println!("  rect1 能容纳 rect2：{}", rect1.can_hold(&rect2));
    println!("  rect2 能容纳 rect1：{}", rect2.can_hold(&rect1));

    let rect3 = rect1.scale(1.5);
    println!("  rect1 缩放 1.5 倍：{}", rect3);

    // 方法链（需要 mut）
    let mut rect4 = Rectangle::new(1.0, 1.0);
    rect4.set_width(8.0).set_height(6.0);
    println!("  方法链修改后：{}", rect4);

    println!();
}

// ============================================================
// 3. 元组结构体（Tuple Struct）
// ============================================================
// 字段没有名字，通过 .0 .1 访问，常用于类型别名场景。

#[derive(Debug, Clone, Copy, PartialEq)]
struct Color(u8, u8, u8); // RGB

#[derive(Debug, Clone, Copy)]
struct Meters(f64);

#[derive(Debug, Clone, Copy)]
struct Kilograms(f64);

#[allow(dead_code)]
impl Color {
    fn red()   -> Self { Color(255, 0, 0) }
    fn green() -> Self { Color(0, 255, 0) }
    fn blue()  -> Self { Color(0, 0, 255) }
    fn white() -> Self { Color(255, 255, 255) }

    fn to_hex(&self) -> String {
        format!("#{:02X}{:02X}{:02X}", self.0, self.1, self.2)
    }

    // 混合两种颜色（取平均值）
    fn mix(&self, other: &Color) -> Color {
        Color(
            ((self.0 as u16 + other.0 as u16) / 2) as u8,
            ((self.1 as u16 + other.1 as u16) / 2) as u8,
            ((self.2 as u16 + other.2 as u16) / 2) as u8,
        )
    }
}

impl fmt::Display for Color {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "RGB({}, {}, {})", self.0, self.1, self.2)
    }
}

fn demo_tuple_structs() {
    println!("--- 3. 元组结构体 ---");

    let red   = Color::red();
    let blue  = Color::blue();
    let mixed = red.mix(&blue);
    let white = Color::white();

    println!("  红色：{} → Hex: {}", red,   red.to_hex());
    println!("  蓝色：{} → Hex: {}", blue,  blue.to_hex());
    println!("  混合：{} → Hex: {}", mixed, mixed.to_hex());
    println!("  白色：{} → Hex: {}", white, white.to_hex());

    // 元组结构体区分类型（即使底层都是 f64）
    let distance = Meters(100.0);
    let weight   = Kilograms(75.0);
    println!("  距离：{:.1} 米，体重：{:.1} 千克", distance.0, weight.0);
    // let wrong: Meters = weight; // ❌ 类型不同，编译报错，防止混用

    println!();
}

// ============================================================
// 4. Builder 模式：用链式方法构建复杂结构体
// ============================================================

#[derive(Debug)]
#[allow(dead_code)]
struct Config {
    host:       String,
    port:       u16,
    max_conn:   u32,
    timeout_ms: u64,
    verbose:    bool,
}

// Builder 结构体持有所有可选字段
struct ConfigBuilder {
    host:       String,
    port:       u16,
    max_conn:   u32,
    timeout_ms: u64,
    verbose:    bool,
}

impl ConfigBuilder {
    fn new() -> Self {
        // 填写默认值
        Self {
            host:       "127.0.0.1".to_string(),
            port:       8080,
            max_conn:   100,
            timeout_ms: 5000,
            verbose:    false,
        }
    }

    // 每个 setter 消耗 self 并返回 Self，实现链式调用
    fn host(mut self, host: &str) -> Self {
        self.host = host.to_string();
        self
    }
    fn port(mut self, port: u16) -> Self {
        self.port = port;
        self
    }
    fn max_conn(mut self, n: u32) -> Self {
        self.max_conn = n;
        self
    }
    fn timeout_ms(mut self, ms: u64) -> Self {
        self.timeout_ms = ms;
        self
    }
    fn verbose(mut self) -> Self {
        self.verbose = true;
        self
    }

    // 最终构建，消耗 Builder
    fn build(self) -> Config {
        Config {
            host:       self.host,
            port:       self.port,
            max_conn:   self.max_conn,
            timeout_ms: self.timeout_ms,
            verbose:    self.verbose,
        }
    }
}

fn demo_builder_pattern() {
    println!("--- 4. Builder 模式 ---");

    // 使用默认配置
    let default_config = ConfigBuilder::new().build();
    println!("  默认配置：{:#?}", default_config);

    // 自定义配置（链式调用，可读性好）
    let custom_config = ConfigBuilder::new()
        .host("0.0.0.0")
        .port(3000)
        .max_conn(500)
        .timeout_ms(10_000)
        .verbose()
        .build();
    println!("  自定义配置：{:#?}", custom_config);

    println!();
}

// ============================================================
// 5. Display 与 Debug trait
// ============================================================

// 单元结构体（Unit-like Struct）：无字段，常用于 marker 或 trait 实现
struct Celsius(f64);
struct Fahrenheit(f64);

impl Celsius {
    fn to_fahrenheit(&self) -> Fahrenheit {
        Fahrenheit(self.0 * 9.0 / 5.0 + 32.0)
    }
}

impl fmt::Display for Celsius {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{:.1}°C", self.0)
    }
}
impl fmt::Display for Fahrenheit {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{:.1}°F", self.0)
    }
}

fn demo_display_debug() {
    println!("--- 5. 自定义 Display 格式 ---");

    let temps = [Celsius(0.0), Celsius(100.0), Celsius(-40.0), Celsius(37.0)];
    for t in &temps {
        println!("  {} = {}", t, t.to_fahrenheit());
    }

    // #[derive(Debug)] 自动生成的调试格式与手写 Display 的区别
    let rect = Rectangle::new(5.0, 3.0);
    println!("\n  Display：{}", rect);   // 我们手写的格式
    println!("  Debug：{:?}", rect);    // derive 自动生成
    println!("  Pretty Debug：\n{:#?}", rect); // 带缩进的 Debug
}
