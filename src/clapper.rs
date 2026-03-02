
use clap::{ Parser, Error };
use log::{ trace, debug, info, warn, error };


pub fn clapper() -> Result<Args, Error> {
    debug!("Parseing command line arguments");
    Ok(Args::parse())
}


#[derive(Parser, Debug)]
#[command(version, about, long_about = None)]
pub struct Args {

    /// REPL mode; turns off UI and prints output to terminal
    #[arg(short, long, default_value_t = false)]
    pub repl: bool,

}
