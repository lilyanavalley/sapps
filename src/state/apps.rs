
use std::{collections::{ BTreeMap, btree_map::Keys }, ops::Index};
use super::{Platform, Architecture, AppId};


type Url = String;

#[derive(Default)]
pub struct Apps {
    
    pub store: Store,

}

impl Apps {

    pub fn count_apps(&self) -> usize {
        self.store.collection.len()
    }

}

/// All apps for which a user stores within their sapps network. This includes apps for all kinds of platforms and 
/// architectures, whether they are installed or not.
#[derive(Default)]
pub struct Store {
    collection: BTreeMap<AppId, AppDomain>,
}

impl Store {

    pub fn ids(&self) -> Vec<AppId> {
        self.collection.keys().copied().collect()
    }

    pub fn domain_by_id(&self, id: AppId) -> Option<&AppDomain> {
        self.collection.get(&id)
    }

    pub fn mut_domain_by_id(&mut self, id: AppId) -> Option<&mut AppDomain> {
        self.collection.get_mut(&id)
    }

    pub fn app_names(&self) -> Vec<(AppId, String)> {
        let mut name_collection: Vec<(AppId, String)> = Vec::new();
        for (each_id, each_domain) in &self.collection {
            name_collection.push((each_id.clone(), each_domain.name.clone()));
        }
        name_collection
    }

    pub fn app_descriptions(&self) -> Vec<(AppId, Option<String>)> {
        let mut description_collection: Vec<(AppId, Option<String>)> = Vec::new();
        for (each_id, each_domain) in &self.collection {
            description_collection.push((each_id.clone(), each_domain.description.clone()));
        }
        description_collection
    }

}

#[derive(Default)]
pub struct AppDomain {
    name: String,
    description: Option<String>,
    installers: Vec<AppInstallerType>,
    homepage: Option<Url>,
    repository: Option<Url>,
    license: Option<String>,
    supported_platforms: Vec<Platform>,
    supported_architectures: Vec<Architecture>,
}

impl AppDomain {

    pub fn builder(name: String) -> Self {
        let mut app = AppDomain::default();
        app.name = name;
        app
    }

    pub fn name(&self) -> &String {
        &self.name
    }

    pub fn description(&self) -> &Option<String> {
        &self.description
    }

    pub fn add_description(mut self, description: String) -> Self {
        self.description = Some(description);
        self
    }

    pub fn installers(&self) -> &Vec<AppInstallerType> {
        &self.installers
    }

    pub fn add_installer(mut self, installer: AppInstallerType) -> Self {
        self.installers.push(installer);
        self
    }

    pub fn homepage(&self) -> &Option<Url> {
        &self.homepage
    }

    pub fn add_homepage(mut self, homepage: Url) -> Self {
        self.homepage = Some(homepage);
        self
    }

    pub fn repository(&self) -> &Option<Url> {
        &self.repository
    }

    pub fn add_repository(mut self, repository: Url) -> Self {
        self.repository = Some(repository);
        self
    }

    pub fn license(&self) -> &Option<String> {
        &self.license
    }

    pub fn add_license(mut self, license: String) -> Self {
        self.license = Some(license);
        self
    }

    pub fn platforms(&self) -> &Vec<Platform> {
        &self.supported_platforms
    }

    pub fn add_platform(mut self, platform: Platform) -> Self {
        self.supported_platforms.push(platform);
        self
    }

    pub fn architectures(&self) -> &Vec<Architecture> {
        &self.supported_architectures
    }

    pub fn add_architecture(mut self, architecture: Architecture) -> Self {
        // TODO: Deduplicate arch
        self.supported_architectures.push(architecture);
        self
    }

}

pub enum AppInstallerType {
    PackageManager(Packaged),
    AutoDownload(AutoDownloadable),
    Script(Scripted),
    Manual(Url)
}

pub struct Packaged {
    
    /// Name of the package manager, as it would be invoked on the command line.
    /// eg. "apt", "dnf", "brew", "choco", "winget"
    manager: String,

    /// Name of the package within the package manager's repository.
    package_name: String,

    /// Optional desired version to install. If None, the latest available version will be installed.
    desired_version: Option<String>,

    executable: AppExecution,

}

pub struct AutoDownloadable {

    /// URL to download the application from.
    url: Url, // TODO: Consider making this a template string, using something like handlebars to complete version/arch

    /// Optional SHA256 checksum of the file to verify integrity after download.
    checksum: Option<String>,

    /// Optional desired version to install. If None, the latest available version will be installed.
    desired_version: Option<String>,

    executable: AppExecution,

}

pub struct Scripted {

    /// Optional inline script source to run for installation.
    script_source: Option<String>,

    /// Optional path to a local script file to run for installation.
    script_path: Option<String>,

    executable: AppExecution,

}

pub struct AppExecution {
    
    /// Command that runs the application.
    command: String,

    /// Arguments to pass to the command when running the application.
    args: Vec<String>,

    /// Optional command to run after installation to finalize setup.
    command_after_install: Option<String>,

    /// Optional command to run before installation to prepare the system.
    command_before_install: Option<String>,

    /// Expect this exit code from the command to consider if it runs successfully. Default is 0.
    expect_code_exit: usize,

}
