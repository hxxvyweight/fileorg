use std::io;
use std::fs;

fn main_input() -> io::Result<()> {
    let mut input: String = String::new();
   
    io::stdin()
        .read_line(&mut input)
        .expect("Failed to read line");
    
    let input:String = input.to_lowercase(); 
    

    dir_choice(input.trim())?; 
    
    Ok(())
}

fn dir_choice(choice: &str) -> io::Result<()> {
    println!("Received choice: {}\n\n", choice);
    let help = HelpInfo {
        description: "CLI Help".to_string(),
    };
    match choice {
        "quit" => {
            println!("Exiting...");
            std::process::exit(0);
        },
        "help" => {
            println!("Commands:\nQuit | \nHelp | \nDir  |");
            help.print_help();
        },
        "dir" => {
            file_selection()?;
        }
        _ => {
            println!("Unknown Command...");
            println!("Commands:\nQuit | \nHelp | \nDir  |");
        }
    }
    Ok(())
}


fn main() -> io::Result<()> {
    
    println!("Welcome to my Simple File Organiser!");

    loop {

        main_input()?;
        
    }

}



fn file_selection() -> io::Result<()> {
    let mut dir_input: String = String::new();
    io::stdin()
        .read_line(&mut dir_input) 
        .expect("Failed to read");
    let dir_input = dir_input.trim();

    let entries = fs::read_dir(dir_input)?;
    
    for entry in entries {
        let entry = entry?;
        println!("Found: {:?}", entry.path());
    }
    match entry {
        _ => {
            println!("Not a valid Directory!")?;
        }
        " " => {
            println!("Commands:\nQuit | \nHelp | \nDir  |");
        }
    Ok(())


}

struct HelpInfo {
    description: String,
}

impl HelpInfo {
    fn print_help(&self) {
        println!("Welcome to this page's help screen. For now, this only discusses the Dir command.\n\
             With Dir, type in your desired directory. You should receive info about the contents.");
    }
}
