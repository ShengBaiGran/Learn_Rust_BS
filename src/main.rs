use std::io;

fn main() {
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

/// 循环读取用户输入，直到输入 `/exit` 或 `/quit` 时退出。
///
/// 每次输入会回显给用户，然后清空 input 以便下一次读取。
/// 退出时打印 "Exiting..."，并返回用户输入的去空白字符串。
fn ring_input() -> String {

    let mut input: String = String::new();
    'long_loop: loop {
        
        println!("Enter everything:");
        io::stdin().read_line(&mut input).expect("Failed to read line");
        if input.trim() == "/exit" || input.trim() == "/quit" {
            break 'long_loop ({
                println!("Exiting...");
                input.trim().to_string()
            });
        }
        println!("You entered: {}", input);
        input.clear();
    }
}

