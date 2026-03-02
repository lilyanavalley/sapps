
use log::{ trace, debug, info, warn, error };


mod clapper;
mod state;
mod placeholders;
mod tui;


fn main() -> Result<(), Box<dyn std::error::Error>> {
    
    pretty_env_logger::init_timed();
    trace!("Logging initalized.");

    // * Read and parse command line arguments
    let clap = clapper::clapper()?;

    // * Initialize terminal UI
    tui::tui();
    
    debug!("❎ terminate");
    Ok(())

}

