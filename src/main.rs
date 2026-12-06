mod closet_page;
mod edit_page;
mod garment;
mod storage;
mod config;

use closet_page::init_closet;
use storage::{load_closet};
use edit_page::init_edit;
use slint::*;
use std::env;
use config::AppConfig;

slint::include_modules!();

fn main() -> Result<(), slint::PlatformError>{
    //RECUPERATION DES VARIABLES D'ENVIRONNEMENT
    let config = AppConfig::from_env();

    //CHARGEMENT JSON
    let clothes = load_closet(config.clone());

    // FIN CHARGEMENT JSON
    let app = App::new()?;

    init_closet(clothes.clone(), &app);

    init_edit(clothes.clone(), &app, config.database_path.clone());

    app.run()
}