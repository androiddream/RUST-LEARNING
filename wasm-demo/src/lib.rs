// wasm-demo/src/lib.rs
// Rust + WebAssembly 示例库
// 使用 wasm-bindgen 将 Rust 函数暴露给 JavaScript

use wasm_bindgen::prelude::*;

// ─────────────────────────────────────────────
// 初始化：设置 panic hook，让错误信息显示在浏览器控制台
// ─────────────────────────────────────────────
#[wasm_bindgen(start)]
pub fn init() {
    // 仅在开启 console_error_panic_hook feature 时生效
    #[cfg(feature = "console_error_panic_hook")]
    console_error_panic_hook::set_once();
}

// ─────────────────────────────────────────────
// 1. 问候函数：演示字符串传递（Rust → JS）
// ─────────────────────────────────────────────
#[wasm_bindgen]
pub fn greet(name: &str) -> String {
    format!("🦀 你好，{}！这条消息来自 Rust/WebAssembly！", name)
}

// ─────────────────────────────────────────────
// 2. 斐波那契数列：演示数值计算
// ─────────────────────────────────────────────
#[wasm_bindgen]
pub fn fibonacci(n: u32) -> u32 {
    // 迭代版本，避免递归调用栈过深
    if n == 0 {
        return 0;
    }
    let (mut a, mut b) = (0u32, 1u32);
    for _ in 1..n {
        let next = a.saturating_add(b); // saturating_add 防止溢出
        a = b;
        b = next;
    }
    b
}

// ─────────────────────────────────────────────
// 3. 回文检测：演示字符串处理与布尔返回
// ─────────────────────────────────────────────
#[wasm_bindgen]
pub fn is_palindrome(s: &str) -> bool {
    // 忽略大小写和非字母数字字符
    let cleaned: Vec<char> = s
        .chars()
        .filter(|c| c.is_alphanumeric())
        .map(|c| c.to_ascii_lowercase())
        .collect();

    let len = cleaned.len();
    if len == 0 {
        return true;
    }
    cleaned[..len / 2]
        .iter()
        .zip(cleaned[len - len / 2..].iter().rev())
        .all(|(a, b)| a == b)
}

// ─────────────────────────────────────────────
// 4. 单词统计：演示迭代器与集合操作
// ─────────────────────────────────────────────
#[wasm_bindgen]
pub fn word_count(text: &str) -> u32 {
    text.split_whitespace().count() as u32
}

// ─────────────────────────────────────────────
// 5. 简单计算器：演示错误处理与 Result → JS
// ─────────────────────────────────────────────
#[wasm_bindgen]
pub fn calculate(a: f64, op: &str, b: f64) -> Result<f64, JsValue> {
    match op {
        "+" => Ok(a + b),
        "-" => Ok(a - b),
        "*" => Ok(a * b),
        "/" => {
            if b == 0.0 {
                Err(JsValue::from_str("错误：除数不能为零"))
            } else {
                Ok(a / b)
            }
        }
        _ => Err(JsValue::from_str(&format!("错误：不支持的运算符 '{}'", op))),
    }
}

// ─────────────────────────────────────────────
// 单元测试（cargo test 运行）
// ─────────────────────────────────────────────
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_greet() {
        assert!(greet("World").contains("World"));
    }

    #[test]
    fn test_fibonacci() {
        assert_eq!(fibonacci(0), 0);
        assert_eq!(fibonacci(1), 1);
        assert_eq!(fibonacci(10), 55);
        assert_eq!(fibonacci(20), 6765);
    }

    #[test]
    fn test_palindrome() {
        assert!(is_palindrome("racecar"));
        assert!(is_palindrome("A man a plan a canal Panama"));
        assert!(!is_palindrome("hello"));
        assert!(is_palindrome(""));
    }

    #[test]
    fn test_word_count() {
        assert_eq!(word_count("hello world"), 2);
        assert_eq!(word_count("  spaces  everywhere  "), 2);
        assert_eq!(word_count(""), 0);
    }

    #[test]
    fn test_calculate_ok() {
        // Ok 路径不涉及 JsValue，可在 native 下运行
        assert_eq!(calculate(3.0, "+", 4.0).unwrap(), 7.0);
        assert_eq!(calculate(10.0, "-", 3.0).unwrap(), 7.0);
        assert_eq!(calculate(3.0, "*", 4.0).unwrap(), 12.0);
        assert_eq!(calculate(10.0, "/", 2.0).unwrap(), 5.0);
    }

    // Err 路径（JsValue）只在实际 WASM 环境测试
    #[cfg(target_arch = "wasm32")]
    #[wasm_bindgen_test::wasm_bindgen_test]
    fn test_calculate_err() {
        assert!(calculate(1.0, "/", 0.0).is_err());
        assert!(calculate(1.0, "^", 2.0).is_err());
    }
}
