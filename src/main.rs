use std::io;

fn main() {
    //测试作用域和 drop 行为
    scope_drop_demo();
    println!();

    let mut s: String = String::from("hello");
    s.push_str(", world.");
    println!("{}", s);

    s = ring_input();

    if s == "/exit" {
        println!("Exit down");
    }else if s == "/quit" {
        println!("Quit down");
    }
}

/// 一个演示 Drop 行为的结构体，内部包裹一个 String。
/// 离开作用域时会打印释放信息。
struct TrackedString {
    inner: String,
}

impl TrackedString {
    fn new(value: &str) -> TrackedString {
        println!("    🔨 TrackedString 创建: \"{}\"", value);
        TrackedString {
            inner: String::from(value),
        }
    }
}

/// 为 TrackedString 实现 Drop trait，让 Rust 在离开作用域时自动调用 drop。
impl Drop for TrackedString {
    fn drop(&mut self) {
        println!("    💣 TrackedString 释放: \"{}\"", self.inner);
    }
}

/// 演示作用域与自动释放
fn scope_drop_demo() {
    println!("=== 作用域与 drop 演示 ===");

    // 外层作用域
    let outer = TrackedString::new("外层");

    {
        // 内层作用域：inner 在此诞生
        println!("  → 进入内层作用域");
        let _inner = TrackedString::new("内层");
        println!("  → 内层作用域结束，inner 即将被 drop");
    } // ← inner 在此自动调用 drop，堆内存回收

    println!("  ← 已回到外层作用域，inner 已不存在");
    println!("  outer 仍然有效: \"{}\"", outer.inner);

} // ← outer 在此自动调用 drop

/// 循环读取用户输入，直到输入 `/exit` 或 `/quit` 时退出。
///
/// 每次输入会回显给用户，然后清空 input 以便下一次读取。
/// 退出时打印 "Exiting..."，并返回用户输入的去空白字符串。
fn ring_input() -> String {

    let mut loop_count: u32 = 0;

    let mut input: String = String::new();
    'long_loop: loop {
        loop_count += 1;
        println!("Loop count: {}", loop_count);

        println!("Enter everything:");
        io::stdin().read_line(&mut input).expect("Failed to read line");
        if input.trim() == "/exit" || input.trim() == "/quit" || loop_count >= 10 {
            break 'long_loop ({
                println!("Exiting...");
                input.trim().to_string()
            });
        }
        println!("You entered: {}", input);
        input.clear();
    }
}
