mod vetement;
mod loader;
mod writer;

use strum::*;
use vetement::*;
use loader::load_dressing;
use writer::write;

slint::include_modules!();

impl From<&Vetement> for VetementUI{
    fn from(v: &Vetement) -> Self {
        VetementUI {
            image           : v.image.clone(),
            classe_vetement_indice : v.attributs.classe_vetement as i32,
            couleur_indices : { 
                let coul : Vec<bool> = Couleur::iter().map(|c| 
                    v.attributs.couleurs.contains(&c)
                ).collect();

                ModelRc::new(VecModel::from(coul))
            },
            saison_indices          : { 
                let sai : Vec<bool> = Saison::iter()
                    .map(|s| v.attributs.saisons.contains(&s))
                .collect();

                ModelRc::new(VecModel::from(sai))
            },
            style_indices           :  {
                let sty : Vec<bool> = Style::iter()
                .map(|st| v.attributs.styles.contains(&st))
                .collect();

                ModelRc::new(VecModel::from(sty))
            }
        }
    }
}

use std::path::PathBuf;
use slint::*;
use slint::{ModelRc, VecModel};
use rand::*;

const CHEMIN : &str = "./vetements_exemple.json";

fn main() -> Result<(), slint::PlatformError>{
    //CHARGEMENT JSON
    let path = PathBuf::from(CHEMIN);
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
        let image = liste_pour_closure[index].image.clone();

        app_reelle.set_image_haut(image);
    });

    let liste_pour_closure = vetements.clone();

    let app_weak = app.as_weak();

    app.on_change_bas(move || {
        let app_reelle = app_weak.unwrap();

        let index = random_range(0..liste_pour_closure.len());
        let image= liste_pour_closure[index].image.clone();

        app_reelle.set_image_bas(image);
    });

    ///////////////////////
    //   PAGE DE CARAC   //
    ///////////////////////
    let vetements_ui : Vec<VetementUI> = vetements.iter()
    .map(|v| v.into())
    .collect();

    app.set_liste_vetements(ModelRc::new(VecModel::from(vetements_ui)));

    let options_couleurs : Vec<option> = Couleur::iter().map(|e| option{
            valeur : e.to_string().into(),
            etat : false,}).collect();
    let options_saisons : Vec<option> = Saison::iter().map(|e| option{
            valeur : e.to_string().into(),
            etat : false,}).collect();
    let options_styles : Vec<option> = Style::iter().map(|e| option{
            valeur : e.to_string().into(),
            etat : false,}).collect();
    let liste_classes : Vec<SharedString> = ClasseVetement::iter().map(|c| c.to_string().into()).collect();

    app.global::<Possibilites>().set_Couleurs(ModelRc::new(VecModel::from(options_couleurs)));
    app.global::<Possibilites>().set_Saisons(ModelRc::new(VecModel::from(options_saisons)));
    app.global::<Possibilites>().set_Styles(ModelRc::new(VecModel::from(options_styles)));
    app.global::<Possibilites>().set_ClasseVetement(ModelRc::new(VecModel::from(liste_classes)));

    let app_weak = app.as_weak();

    app.on_clic_valider(move|index, vetement_modifie| {
        let app_reelle = app_weak.unwrap();

        app_reelle.get_liste_vetements().set_row_data(index as usize, vetement_modifie);

        let chemin = PathBuf::from(CHEMIN);
        let vetement : Vec<VetementAsTxt> = app_reelle.get_liste_vetements().iter().map(|m| VetementAsTxt::from(&m)).collect();

        write(chemin,vetement);
    });

    app.run()
}