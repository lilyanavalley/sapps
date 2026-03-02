
use super::{ Platform, Architecture, AppId };


#[derive(Default)]
pub struct Machines {

    network: Vec<ManagedMachine>,
    pub local: ManagedMachine,

}

impl Machines {

    pub fn count_machines(&self) -> usize {
        &self.network.len() + 1 // ? Includes the local system, +1
    }

    pub fn network(&self) -> &Vec<ManagedMachine> {
        &self.network
    }

}

#[derive(Default)]
pub struct ManagedMachine {

    hostname: String,
    alias: Option<String>,

    /// Managed users on the machine to install and sync for.
    users: Vec<String>,
    description: Option<String>,

    platform: Platform,

    architecture: Architecture,

    apps_installed: Vec<AppId>,
    
}

impl ManagedMachine {

    pub fn builder(hostname: String) -> Self {
        let mut state = ManagedMachine::default();
        state.hostname = hostname;
        state
    }

    pub fn change_hostname(&mut self, new: String) {
        self.hostname = new;
    }

    pub fn hostname(&self) -> &String {
        &self.hostname
    }

    pub fn change_alias(&mut self, new: String) {
        self.alias = Some(new);
    }

    pub fn remove_alias(&mut self) {
        self.alias = None;
    }

    pub fn alias(&self) -> &Option<String> {
        &self.alias
    }

    pub fn add_user(&mut self, user: String) {
        self.users.push(user);
    }

    pub fn remove_user(&mut self, index: usize) {
        self.users.remove(index);
    }

    pub fn users(&self) -> &Vec<String> {
        &self.users
    }

    pub fn add_description(&mut self, description: String) {
        self.description = Some(description);
    }

    pub fn remove_description(&mut self) {
        self.description = None;
    }

    pub fn description(&self) -> &Option<String> {
        &self.description
    }

    pub fn platform(&self) -> &Platform {
        &self.platform
    }

    pub fn architecture(&self) -> &Architecture {
        &self.architecture
    }

    pub fn apps_installed(&self) -> &Vec<AppId> {
        &self.apps_installed
    }

}
