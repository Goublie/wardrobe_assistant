mod vetement;
mod loader;

use loader::load_dressing;

slint::include_modules!();

use std::path::PathBuf;
use slint::*;
use slint::{ModelRc, VecModel, SharedString};
use rand::*;

/*enum Saison{
    Printemps,
    Ete,
    Automne,
    Hiver
}

enum Couleur{
    Blanc,
    Noir,
    Rouge
}
*/

fn main() -> Result<(), slint::PlatformError>{
    //CHARGEMENT JSON
    let path = PathBuf::from(r"./vetements_exemple.json");
    let vetements = load_dressing(path);

    // FIN CHARGEMENT JSON
    let app = App::new()?;

    //////////////////////
    // PAGE DE DRESSING //
    //////////////////////
    //AFFICHAGE D'UNE IMAGE
    let liste_pour_closure = vetements.clone();

    let app_weak = app.as_weak();

    app.on_change_haut(move || {
        let app_reelle = app_weak.unwrap();

        let index = random_range(0..liste_pour_closure.len());
        let chemin = liste_pour_closure[index].chemin_image.as_path();
        let img = Image::load_from_path(chemin).unwrap();

        app_reelle.set_image_haut(img);
    });

    let liste_pour_closure = vetements.clone();

    let app_weak = app.as_weak();

    app.on_change_bas(move || {
        let app_reelle = app_weak.unwrap();

        let index = random_range(0..liste_pour_closure.len());
        let chemin = liste_pour_closure[index].chemin_image.as_path();
        let img = Image::load_from_path(chemin).unwrap();

        app_reelle.set_image_bas(img);
    });

    ///////////////////////
    //   PAGE DE CARAC   //
    ///////////////////////
    let chemins_vetement : Vec<Image> = vetements.iter()
    .map(|v| Image::load_from_path(v.chemin_image.as_path()).unwrap())
    .collect();

    let model = ModelRc::new(VecModel::from(chemins_vetement));
    app.set_liste_vetements(model.into());

    app.run()
}