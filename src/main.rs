use std::env;
use std::fs;
use std::process;
use std::error::Error;
use minigrep::{search,search_case_insensitive};

fn main() {
    let args: Vec<String> = env::args().collect();

    let config = Config::build(&args).unwrap_or_else(|err| {
        eprintln!("Problem parsing arguments: {}", err);
        process::exit(1);
    });

    if let Err(e) = run(config) {
        eprintln!("Application error: {}", e);
        process::exit(1);
    }
}

fn run(config: Config) -> Result<(), Box<dyn Error>> {
    let contents = fs::read_to_string(config.file_path)?;

    let results = if config.ignore_case {
        search_case_insensitive(&config.query, &contents)
    } else {
        search(&config.query, &contents)
    };

    for line in results {
        println!("{}", line);
    }

    Ok(())
}

struct Config {
    query: String,
    file_path: String,
    ignore_case: bool,
}

impl Config {
    fn build(args: &[String]) -> Result<Config, &'static str> {
        if args.len() < 3 {
            return Err("Not enough arguments");
        }

        let query = args[1].clone();
        let file_path = args[2].clone();

        // Book of rust implementation of environment variable
        // let ignore_case = env::var("IGNORE_CASE").is_ok();
    
        // My implementation where environment variable can be set to 0 for false
        // and ignore_case can be passed as argument as well
        let ignore_case = if args.len() > 3 {
                match args[3].as_str() {
                    "0" => false,
                    _ => true,
                }
            } else {
                match env::var("IGNORE_CASE").as_deref() {
                Ok("0") => false,
                Ok(_) => true,
                Err(_) => false,
                }
            };

        return Ok(Config {query, file_path, ignore_case})
    }
}
