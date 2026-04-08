# Rust + WebAssembly Demo

使用 **wasm-pack** 将 Rust 代码编译为 WebAssembly，并在浏览器中运行的完整示例。

## 功能演示

| 函数 | 说明 |
|------|------|
| `greet(name)` | 从 Rust 返回问候字符串 |
| `fibonacci(n)` | 迭代计算斐波那契数，演示数值性能 |
| `is_palindrome(s)` | 忽略大小写的回文检测 |
| `word_count(text)` | 单词统计 |
| `calculate(a, op, b)` | 四则运算，演示 `Result` 错误处理 |

## 项目结构

```
wasm-demo/
├── Cargo.toml          # wasm-bindgen 依赖配置
├── src/
│   └── lib.rs          # Rust 源码（导出给 JS 的函数）
├── www/
│   └── index.html      # 前端页面（ES Module 加载 WASM）
└── pkg/                # wasm-pack 构建后自动生成
    ├── wasm_demo_bg.wasm
    ├── wasm_demo.js
    └── wasm_demo.d.ts
```

## 快速开始

### 1. 安装依赖

```powershell
# 安装 Rust（如未安装）
winget install Rustlang.Rustup

# 安装 wasm-pack
cargo install wasm-pack
```

### 2. 构建 WebAssembly

在 `wasm-demo/` 目录下运行：

```powershell
cd wasm-demo
wasm-pack build --target web
```

构建成功后会生成 `pkg/` 目录，包含 `.wasm` 文件和 JS 胶水代码。

### 3. 启动本地服务器

> **注意**：WASM 文件需要通过 HTTP 服务访问（不能直接打开 `file://`）

```powershell
# 方式 A：Python（通常已内置）
python -m http.server 8080 -d www

# 方式 B：Node.js
npx serve www

# 方式 C：VS Code 扩展
# 安装 "Live Server" 扩展，右键 www/index.html → "Open with Live Server"
```

### 4. 打开浏览器

访问 http://localhost:8080，即可看到交互式 Demo 页面。

## 运行测试

Rust 单元测试（在 native 环境运行，无需浏览器）：

```powershell
cargo test
```

WASM 环境测试（需要安装 Chrome/Firefox WebDriver）：

```powershell
wasm-pack test --chrome --headless
```

## 关键依赖说明

```toml
[dependencies]
wasm-bindgen = "0.2"             # Rust ↔ JS 类型桥接
console_error_panic_hook = "0.1" # 将 panic 转为 console.error
```

## 参考资料

- [wasm-bindgen 文档](https://rustwasm.github.io/wasm-bindgen/)
- [Rust and WebAssembly 官方教程](https://rustwasm.github.io/docs/book/)
- [MDN WebAssembly](https://developer.mozilla.org/zh-CN/docs/WebAssembly)
