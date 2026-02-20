use compiler::{Config, MySysY};
use std::{env, error::Error, fs};
use std::process;
fn main() -> Result<(), Box<dyn Error>> {

    let args: Vec<String> = env::args().collect();
    let config = Config::new(&args);

    let src = fs::read_to_string(&config.input_path)?;
    let mut my_sysy = MySysY::new(src);
    match my_sysy.run(config) {
        Ok(()) => Ok(()),
        Err(_) => {
            process::exit(-1);
        },
    }
}
