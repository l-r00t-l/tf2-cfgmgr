use core::{discover_cfgs, init, switch, data_types::{CfgMap, Settings}};
use clap::{Parser, Subcommand};
use std::io::{self, Write};

pub fn get_inputln(prompt: &str) -> String {
    let prompt_str = prompt.to_string();
    get_input((prompt_str + "\n").as_str())
}

pub fn get_input(prompt: &str) -> String {
    print!("{}", prompt);
    io::stdout().flush().unwrap();
    let mut input = String::new();
    match io::stdin().read_line(&mut input) {
        Ok(_goes_into_input_above) => {},
        Err(_no_updates_is_fine) => {},
    }
    input.trim().to_string()
}

#[derive(Parser, Debug)]
#[command(version, about, long_about = None)]
struct Cli {
    // config_id: Option<String>,
    //
    // #[arg(short, long)]
    // list: bool,
    #[clap(subcommand)]
    command: Commands
}

#[derive(Subcommand, Debug)]
enum Commands {
    /// interactivly initalize data.json in the specified directory
    #[command(alias = "i")]
    Init { path: Option<String>},
    /// list all tracked cfgs
    #[command(aliases = ["l", "ls"])]
    List {},
    /// switch current cfg to specified cfg
    #[command(aliases = ["s", ""])]
    Switch { config: String },
}

pub fn run(cfgs: CfgMap, settings: Settings) {
    let cli = Cli::parse();
    match cli.command {
        Commands::Init { path } => {
            let author = get_input("Enter config author: ");
            let description = get_inputln("Enter config description: ");
            let alias = get_input("Enter config alias: ");
            init(path, author, description, alias).expect("Failed to initialize data file.")
        }
        Commands::List {} => {
            for (k, _) in cfgs {
                println!("- {}", k);
            }
        }
        Commands::Switch { config } => {
            switch(config, &cfgs, &settings)
        }
    }
}



fn main() {
    let settings = Settings::default();
    match discover_cfgs(&settings) {
        Ok(cfgs) => {
            run(cfgs, settings);
        },
        Err(e) => {
            eprintln!("Failed to discover cfgs: {}", e);
        }
    }
}