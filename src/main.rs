mod page_dressing;
mod page_edit;
mod vetement;
mod storage;

use page_dressing::init_dressing;
use storage::{load_dressing};
use page_edit::init_edit;
use std::path::PathBuf;
use slint::*;

slint::include_modules!();

pub const CHEMIN : &str = "./vetements_exemple.json";

fn main() -> Result<(), slint::PlatformError>{
    //CHARGEMENT JSON
    let path = PathBuf::from(CHEMIN);
    let vetements = load_dressing(path);

    // FIN CHARGEMENT JSON
    let app = App::new()?;

    init_dressing(vetements.clone(), &app);

    init_edit(vetements.clone(), &app);

    app.run()
}