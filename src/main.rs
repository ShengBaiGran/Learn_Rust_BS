use std::io;

fn main(){
    let mut input: String = String::new();
    'long_loop: loop {
        
        println!("Enter everything:");
        io::stdin().read_line(&mut input).expect("Failed to read line");
        if input.trim() == "/exit" || input.trim() == "/quit" {
            break 'long_loop;
        }
        println!("You entered: {}", input);
        input.clear();
    }
}