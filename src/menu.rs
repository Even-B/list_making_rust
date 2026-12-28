/// Class used to handle the user menu of the program. 
/// Version: 0.0.1
/// Since: 0.0.2

//mod input_handling;


fn menu() {
    println!("Welcome to the program!");
    println!("Please select an option:");
    println!("To get Hello World, type 1");
    println!("To enter a number type 2");

    let mut input = String::new();

    std::io::stdin().read_line(&mut input).expect("Failed to read");

    let option_chosen: i32 = match input.trim().parse() {
        Ok(number) => number,
        Err(_) => {
            println!("Please enter a number!");
            return;
        }
    };

    let choice= match option_chosen{
        1 => "hello",
        _ => "Please input a number that matches the choices"
    };

    println!("Input was: {}", choice);

    println!("\n ended...")
}


fn loop_test(){
    let mut count: i32 = 1; 

    while count > 0{
        println!("running");
        count -= 1;
    }
}

pub fn looping_menu(){
    let mut count: i32 = 1;

    while count == 1{
        println!("Welcome to the program!\n");
        println!("Please select an option:");
        println!("--------------------------------------\n");
        println!("To get Hello World, type 1");
        println!("To enter a number type 2");

        let mut input = String::new();

        std::io::stdin().read_line(&mut input).expect("Failed to read");

        let option_chosen: i32 = match input.trim().parse() {
            Ok(number) => number,
            Err(_) => {
                println!("Please enter a number!\n");
                continue;
            }
        };

        match option_chosen{
            1 => text(),
            2 => loop_test(),
            3 => menu(),
            6 => return,
            _ => reminder_text()
        };

        println!("\n ended...");
        
        if option_chosen == 6{
            count -= 1;
        }
        
        
        
    };
}

fn text(){
    println!("testing if this does indeed work");

}

fn reminder_text(){
    println!("Please type a valid number!")
}