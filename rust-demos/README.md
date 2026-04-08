# Rust 学习 Demo

此目录包含适合 Rust 初学者的示例代码，涵盖从基础语法到常用特性。
使用 Rust 工具链编译，如未安装请先访问 https://rustup.rs 安装。

---

## 基础篇（推荐学习顺序）

| 文件 | 主题 | 关键概念 |
|------|------|----------|
| demo1_main.rs | 变量、控制流、函数 | let、for、match、fn |
| demo2_modules.rs | 模块与结构体 | mod、pub、struct、impl |
| demo9_ownership.rs | **所有权与借用** ⭐ | move、&T、&mut T、slice |
| demo10_enums.rs | 枚举与模式匹配 | enum、match、Option、if let |
| demo11_collections.rs | 常用集合 | Vec、HashMap、HashSet、String |
| demo12_closures.rs | 闭包与函数式编程 | \|x\| x+1、map/filter/fold、Fn/FnMut/FnOnce |
| demo13_structs_methods.rs | 结构体与方法 | struct、impl、Display、Builder 模式 |

## 进阶篇

| 文件 | 主题 | 关键概念 |
|------|------|----------|
| demo3_error_handling.rs | 错误处理 | Result、?、自定义错误类型 |
| demo4_iterators.rs | 迭代器深入 | Iterator trait、自定义迭代器 |
| demo5_traits_and_generics.rs | Trait 与泛型 | trait、泛型约束、多态 |
| demo6_lifetimes.rs | 生命周期 | 'a、借用规则 |
| demo7_async_executor.rs | 异步编程 | async/await、Future、Waker |
| demo8_macros.rs | 宏与元编程 | macro_rules!、过程宏 |
| demo14_webassembly.rs | **WebAssembly** ⭐ | wasm-bindgen、JS 互操作、构建流程 |

## 实战项目

| 目录 | 描述 |
|------|------|
| [../wasm-demo/](../wasm-demo/) | Rust + WebAssembly Web 应用（含前端页面） |

---

## 编译与运行

单文件编译（无 cargo）：
```bash
rustc demo9_ownership.rs -o demo9_ownership
./demo9_ownership
```

Windows PowerShell：
```powershell
rustc demo9_ownership.rs -o demo9_ownership.exe
./demo9_ownership.exe
```

批量编译并运行所有 demo（bash）：
```bash
for f in demo*.rs; do
    name="${f%.rs}"
    rustc "$f" -o "$name" && echo "=== $name ===" && ./"$name"
done
```

---

## 学习建议

1. **先看 demo9_ownership.rs** —— 所有权是 Rust 最核心的概念，理解它是学好 Rust 的关键。
2. 每个文件都有详细的中文注释，建议边读注释边运行查看输出。
3. 尝试修改代码，故意触发编译错误，观察编译器给出的提示信息。
4. Rust 编译器的报错信息非常友好，遇到错误不要慌，仔细阅读提示。