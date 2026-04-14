use std::io;
use std::fs;
use std::env;
use std::path::PathBuf;





//Main Input for Menu Choices

fn main_input() -> io::Result<()> {

        let mut input: String = String::new();
   
        io::stdin()
            .read_line(&mut input)
            .expect("Failed to read line");
    
        let input:String = input.to_lowercase(); 
    

        menu_choice(input.trim())?;
        Ok(())
}

//End




    
//Menu Choice selection and Fn I/O

fn menu_choice(choice: &str) -> io::Result<()> {
    let help = HelpInfo {
        description: "\nCLI Help\n".to_string(),
    };
    let commands = PrintCommands::new();

    match choice {
        "1" => {

            println!("Exiting...\n");
            std::process::exit(1);
        
        },
        
        "2" => {

            println!("---- {}--------", help.description);
            println!("{}", commands.main_commands);

            
            help.print_help();

        },

        "3" => {

            println!("\nEnter Directory\n---------------\n");
            
            dir_selection()?;

        }

        "4" => {

            println!("Choose files to clean");
            println!("{}", commands.main_commands);

        }

        _ => {

            println!("Unknown Command...\n");
            println!("{}", commands.main_commands);
        }

    }
    
    Ok(())

}

//End





//MAIN

fn main() -> io::Result<()> {
    
    println!("Welcome to my Simple File Organiser!\n");
    let commands = PrintCommands::new();
    println!("{}", commands.main_commands);
    
    loop {

        if let Err(e) = main_input() {
            println!("Application Error: {}", e);
        }
        
    }

}

//MAIN





//Receiving Input from Menu Selection. 
//Passing into Directory Fn

fn dir_selection() -> io::Result<()> {
    let mut dir_input: String = String::new();
    
    io::stdin()
        .read_line(&mut dir_input) 
        .expect("Failed to read");
     
    let dir_path = dir_input.trim();
    let commands = PrintCommands::new();
         
//Paragarph Fill//
     
     let dash = "------------------";
     
//Paragraph Fill//
     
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
     
     println!("{}", commands.dir_commands);
     println!("{}\nCurrent Directory: {}\n{}\n", dash, dir_path, dash);

        

    
     Ok(())

}
    
//Help Menu Information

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

//End





//List of Commands

struct PrintCommands {
    main_commands: String,
    dir_commands: String,
}

impl PrintCommands { 
    fn new() -> Self {
        Self {
            main_commands: String::from("Commands: Quit [1] | Help [2] | Dir [3] |\n"),
            dir_commands: String::from("Commands: Quit [1] | Help [2] | Dir [3] | Clean [4] | Auto-Sort [5] |  Show [6]|\n"),
        }
    }
}

//End
