
// use log::{ trace, debug, info, warn, error };

use uuid::Uuid;

mod apps;
use apps::*;
mod machines;
use machines::*;

type AppId = Uuid;

/// sapps state
pub struct SappsState {

    /// Applications known to sapps for which the user can install and manage.
    apps: Apps,

    /// Machines known to sapps within the user's network.
    machines: Machines,

}

impl Default for SappsState {
    fn default() -> Self {

        SappsState { 
            apps: Apps::default(),
            machines: Machines::default()
        }

    }
}

impl SappsState {

    pub fn apps(&self) -> &Apps {
        &self.apps
    }

    pub fn machines(&self) -> &Machines {
        &self.machines
    }

}

pub enum Platform {
    Linux,
    Windows,
    MacOs,
    Bsd,
    Other(String),
}

impl Default for Platform {
    fn default() -> Self {
        Platform::Other("Unknown".to_string())
    }
}

pub enum Architecture {
    X86,
    X86_64,
    Arm,
    Arm64,
    Other(String),
}

impl Default for Architecture {
    fn default() -> Self {
        Architecture::Other("Unknown".to_string())
    }
}
