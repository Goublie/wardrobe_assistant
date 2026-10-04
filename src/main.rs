mod closet_page;
mod edit_page;
mod garment;
mod storage;

use closet_page::init_closet;
use storage::{load_closet};
use edit_page::init_edit;
use std::path::PathBuf;
use slint::*;

slint::include_modules!();

pub const PATH : &str = "./vetements_exemple.json";

fn main() -> Result<(), slint::PlatformError>{
    //CHARGEMENT JSON
    let path = PathBuf::from(PATH);
    let clothes = load_closet(path);

    // FIN CHARGEMENT JSON
    let app = App::new()?;

    init_closet(clothes.clone(), &app);

    init_edit(clothes.clone(), &app);

    app.run()
}