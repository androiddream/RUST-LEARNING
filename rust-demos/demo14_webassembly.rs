// Demo 14：Rust + WebAssembly（概念与代码解析）
//
// 本文件是教学用途的概念演示，不能直接 rustc 编译。
// 完整可运行项目位于 wasm-demo/ 目录。
//
// ━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━
// 什么是 WebAssembly (WASM)？
// ━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━
//
// WebAssembly 是一种在浏览器（及 Node.js、Deno、边缘运行时）中
// 运行二进制指令集的标准。主要特点：
//
//   • 接近原生性能（比 JS 快 10–100x，用于计算密集型任务）
//   • 安全沙箱执行，内存隔离
//   • 可由 Rust、C/C++、AssemblyScript 等语言编译生成
//   • 与 JavaScript 无缝互操作
//
// ━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━
// 关键工具链
// ━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━
//
// 1. wasm-pack  -- 一键将 Rust crate 编译为 WASM + 生成 JS 胶水代码
//                  https://rustwasm.github.io/wasm-pack/
//
// 2. wasm-bindgen -- Rust 宏/属性，自动生成 Rust ↔ JS 类型桥接
//                    支持传递：数字、布尔、字符串、Result、JsValue 等
//
// 3. web-sys / js-sys -- 在 Rust 中调用 Web API（DOM、fetch、WebGL 等）
//
// ━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━
// wasm-bindgen 核心用法
// ━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━

use wasm_bindgen::prelude::*;

// #[wasm_bindgen] 将这个函数导出给 JavaScript 调用
// JavaScript 侧：import { greet } from './pkg/wasm_demo.js';
//               console.log(greet("Rust"));
#[wasm_bindgen]
pub fn greet(name: &str) -> String {
    format!("Hello, {}! 来自 Rust/WASM 🦀", name)
}

// 数字类型直接映射：u32/i32/f64 ↔ JS number
#[wasm_bindgen]
pub fn add(a: f64, b: f64) -> f64 {
    a + b
}

// Result<T, JsValue> 映射为 JS 的 Promise rejection 或 throw
#[wasm_bindgen]
pub fn safe_divide(a: f64, b: f64) -> Result<f64, JsValue> {
    if b == 0.0 {
        // JsValue::from_str 创建一个 JS 字符串错误
        Err(JsValue::from_str("除数不能为零"))
    } else {
        Ok(a / b)
    }
}

// ━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━
// 在 Rust 中调用 JavaScript（反向绑定）
// ━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━

// 声明外部 JS 函数（类似 C FFI extern）
#[wasm_bindgen]
extern "C" {
    // 绑定 window.alert
    fn alert(s: &str);

    // 绑定 console.log（通过 #[wasm_bindgen(js_namespace)] 指定命名空间）
    #[wasm_bindgen(js_namespace = console)]
    fn log(s: &str);
}

#[wasm_bindgen]
pub fn show_alert(msg: &str) {
    alert(msg); // 调用浏览器 alert()
}

#[wasm_bindgen]
pub fn console_log(msg: &str) {
    log(msg); // 调用 console.log()
}

// ━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━
// 导出结构体（JS 可构造、调用方法）
// ━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━

#[wasm_bindgen]
pub struct Counter {
    value: i32,
}

#[wasm_bindgen]
impl Counter {
    // constructor 让 JS 可以 new Counter(0)
    #[wasm_bindgen(constructor)]
    pub fn new(start: i32) -> Counter {
        Counter { value: start }
    }

    pub fn increment(&mut self) {
        self.value += 1;
    }

    pub fn decrement(&mut self) {
        self.value -= 1;
    }

    // getter 属性：JS 中可以直接读 counter.value
    #[wasm_bindgen(getter)]
    pub fn value(&self) -> i32 {
        self.value
    }
}

// JavaScript 用法示例：
// import init, { Counter } from './pkg/wasm_demo.js';
// await init();
// const counter = new Counter(0);
// counter.increment();
// counter.increment();
// console.log(counter.value); // 2

// ━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━
// 操作 DOM（使用 web-sys crate）
// ━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━

// Cargo.toml 需要添加：
// [dependencies]
// web-sys = { version = "0.3", features = ["Window", "Document", "Element"] }

// 示例（不可直接编译，仅供参考）：
//
// use web_sys::window;
//
// #[wasm_bindgen]
// pub fn set_title(title: &str) {
//     let window = window().unwrap();
//     let document = window.document().unwrap();
//     document.set_title(title);
// }

// ━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━
// 构建流程
// ━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━
//
// 1. 安装 wasm-pack
//    cargo install wasm-pack
//
// 2. 构建（在 wasm-demo/ 目录下）
//    wasm-pack build --target web
//    生成目录: pkg/
//      ├── wasm_demo_bg.wasm   ← 二进制 WASM 文件
//      ├── wasm_demo.js        ← JS 胶水代码（ES Module）
//      ├── wasm_demo.d.ts      ← TypeScript 类型声明
//      └── package.json
//
// 3. 启动本地静态服务器（必须用 HTTP，不能用 file://）
//    Python:  python -m http.server 8080 -d www/
//    Node.js: npx serve www/
//    网页:    http://localhost:8080
//
// ━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━
// WASM 使用场景
// ━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━
//
// ✅ 适合 WASM 的场景：
//   • 图像/视频处理（像素操作）
//   • 密码学运算（哈希、加密）
//   • 数据压缩/解压
//   • 科学计算、模拟
//   • 游戏引擎（Bevy 支持 WASM）
//   • 代码编辑器（VS Code 的扩展宿主）
//
// ❌ 不适合 WASM 的场景：
//   • 简单 UI 逻辑（直接用 JS 更快）
//   • 大量 DOM 操作（WASM ↔ DOM 的 FFI 开销反而更慢）
//   • 需要频繁与 JS 互传大型对象

fn main() {
    // 这个 main() 仅供概念说明
    // 实际 WASM lib crate 使用 lib.rs 而非 main.rs
    println!("本文件为教学示例，实际项目请查看 wasm-demo/ 目录。");
}
