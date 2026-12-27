use std::io::stdin;

pub fn text_test() {
    println!("Hello world");
    //name = input("Enter your name: ");
    //println!("Hello, {}!", name);
}

pub fn number_test() {
    println!("Enter a number: ");
    let mut input = String::new();

    stdin().read_line(&mut input).expect("Failed to read line");

    let number: i32 = match input.trim().parse() {
        Ok(num) => num,
        Err(_) => {
            println!("Please type a valid number!");
            return;
        }
    };

    //let number: i32 = input.trim().parse().expect("Please type a number!");
    println!("You entered: {}", number);
}