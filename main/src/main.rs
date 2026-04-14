use std::io;
use std::fs;
use std::env;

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
    let help = HelpInfo {
        description: "\nCLI Help\n".to_string(),
    };
    match choice {
        "quit" => {
            println!("Exiting...\n");
            std::process::exit(1);
        
        },
        
        "help" => {
            println!("---- {}--------", help.description);

            println!("Commands:\n\nQuit | \n\nHelp | \n\nDir  |\n");
            help.print_help();

        },

        "dir" => {
            println!("\nEnter Directory\n---------------\n");
            file_selection()?;
        }

        "clean" => {
            println!("Choose files to clean");
        }

        _ => {

            println!("Unknown Command...\n");
            println!("Commands:\n\nQuit | \n\nHelp | \n\nDir  |\n");
        }

    }
    Ok(())
}


fn main() -> io::Result<()> {
    
    println!("Welcome to my Simple File Organiser!\n");

    loop {

        if let Err(e) = main_input() {
            println!("Application Error: {}", e);
        }
        
    }

}



fn file_selection() -> io::Result<()> {
    let mut dir_input: String = String::new();
    io::stdin()
        .read_line(&mut dir_input) 
        .expect("Failed to read");
     let dir_path = dir_input.trim();
     
     let dash = "------------------";
    
     match fs::read_dir(dir_path) {
         Ok(entries) => {
             for entry in entries {
                 let entry = entry?;
                 println!("\n\nFound {:?},", entry.path());
                 println!("");

             }
         }
         Err(e) => println!("Error accessing Directory: {}", e),
     }
     env::set_current_dir(dir_path)?;

     println!("{}\nCurrent Directory: {}\n{}\n", dash, dir_path, dash);
        

     println!("Commands: Quit | Help | Dir | Clean | Auto-Sort | \n");
    
     Ok(())
}
    


struct HelpInfo {
    description: String,
}

impl HelpInfo {
    fn print_help(&self) {
        println!("\nWelcome to this page's help screen. For now, this only discusses the Dir command.\n\
             \nWith Dir, type in your desired directory. You should receive info about the contents.\
             \n\nOnce you've chosen a valid Directory, type 'Clean' to autosort to relative file type.");
    }
}
