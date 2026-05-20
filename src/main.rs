//! Rust 所有权（Ownership）教学示例
//! 
//! 所有权是 Rust 最核心的概念，保证内存安全无需 GC。
//! 本文件按顺序演示：移动 → 克隆 → 借用 → 可变借用 → 引用规则。

// ===== 1. 所有权基础：移动（Move） =====
fn demo_move() {
    println!("===== 1. 移动语义 =====");
    
    let s1 = String::from("你好，SVPWM");
    // s1 是字符串 "你好，SVPWM" 的所有者
    // String 的数据存在堆上，栈上只存指针/长度/容量
    
    let s2 = s1;  // 所有权从 s1 移动到 s2
    // 此时 s1 已经"失效"，不能再使用
    
    // println!("{}", s1);  // ❌ 编译错误！s1 的值已移动给 s2
    println!("s2 = {}", s2); // ✅ s2 现在是合法的所有者
    
    // 基本类型（在栈上）自动复制，不会移动
    let x: i32 = 42;
    let y = x;  // i32 实现了 Copy trait，这里是复制不是移动
    println!("x = {}, y = {} (i32 自动复制)", x, y); // ✅ 两个都能用
    
    println!("s2 即将离开作用域，String 的内存会被释放\n");
}  // s2 离开作用域 → drop(s2) → 堆内存释放

// ===== 2. 克隆（Clone）：显式深拷贝 =====
fn demo_clone() {
    println!("===== 2. 克隆（显式深拷贝） =====");
    
    let s1 = String::from("克隆我");
    let s2 = s1.clone();  // 显式深拷贝堆数据，s1 仍然有效
    
    println!("s1 = {}, s2 = {}", s1, s2); // ✅ 两个都能用
    println!("两次 drop，各自释放各自的内存\n");
}

// ===== 3. 不可变借用（&）：只读访问 =====
fn demo_immutable_borrow() {
    println!("===== 3. 不可变借用 =====");
    
    let msg = String::from("SVPWM 空间矢量调制");
    
    let len = calculate_length(&msg);  // &msg 创建引用，不转移所有权
    // msg 仍然有效！
    
    println!("\"{}\" 的长度是 {}", msg, len);
    
    // 可以同时存在多个不可变引用
    let r1 = &msg;
    let r2 = &msg;
    println!("r1 = {}, r2 = {} (多个不可变引用共存)", r1, r2);
    println!("msg 仍然可用：{}", msg);
    println!();
}

// 接收 &String（不可变引用），只读访问
fn calculate_length(s: &String) -> usize {
    s.len()  // 只能读，不能改
}

// ===== 4. 可变借用（&mut）：读写访问 =====
fn demo_mutable_borrow() {
    println!("===== 4. 可变借用 =====");
    
    let mut vec = String::from("SVPWM");
    
    append_suffix(&mut vec);  // 可变借用 → 可以修改
    
    println!("修改后：{}", vec);
    println!();
}

// 接收 &mut String（可变引用），可以修改
fn append_suffix(s: &mut String) {
    s.push_str(" 算法");  // 通过可变引用修改原值
}

// ===== 5. 引用规则（核心！） =====
fn demo_reference_rules() {
    println!("===== 5. 引用规则 =====");
    
    let mut data = String::from("数据");
    
    // 规则1：同一时刻可以有多个不可变引用
    let r1 = &data;
    let r2 = &data;
    println!("r1={}, r2={}", r1, r2);
    // 不可变引用用完后就结束了（非词法作用域生命周期 NLL）
    
    // 规则2：不可变引用结束后，才能创建可变引用
    let r3 = &mut data;
    r3.push_str("已更新");
    println!("r3={}", r3);
    // r3 在这里之后不再使用
    
    // 现在又可以创建不可变引用了
    let r4 = &data;
    println!("r4={}", r4);
    
    // 下面这些是编译错误（取消注释试试）：
    // let r1 = &data;
    // let r2 = &mut data;  // ❌ 不能同时有不可变引用和可变引用
    // println!("{}", r1);
    
    // let mut r1 = &mut data;
    // let r2 = &mut data;  // ❌ 不能同时有两个可变引用
    // println!("{}", r1);
    
    println!("引用规则总结：读-读共享，写-写互斥，读-写互斥\n");
}

// ===== 6. 所有权与函数：传入和返回 =====
fn demo_function_ownership() {
    println!("===== 6. 函数参数与返回值的所有权 =====");
    
    let s = String::from("学习所有权");
    
    // 传入函数 → 所有权转移
    let s = take_and_return(s);  // 把所有权传进去，再拿回来
    
    println!("拿回来的字符串：{}\n", s);
}

fn take_and_return(s: String) -> String {
    // s 的所有权在这里，可以随意使用
    println!("take_and_return 收到了：{}", s);
    s  // 返回 s，所有权移出给调用者
}

// ===== 主函数：按顺序演示所有概念 =====
fn main() {
    println!("╔══════════════════════════════════════╗");
    println!("║   Rust 所有权（Ownership）教学       ║");
    println!("╚══════════════════════════════════════╝\n");
    
    demo_move();
    demo_clone();
    demo_immutable_borrow();
    demo_mutable_borrow();
    demo_reference_rules();
    demo_function_ownership();
    
    println!("✅ 所有权教学完成！");
    println!("核心口诀：一值一主，离域即释；可多只读，只写唯一。");
}
