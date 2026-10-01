mod vetement;
mod loader;

use strum::*;
use vetement::*;
use loader::load_dressing;

slint::include_modules!();

impl From<&Vetement> for VetementUI{
    fn from(v: &Vetement) -> Self {
        VetementUI {
            image           : v.image.clone(),
            classe_vetement_indice : v.attributs.classe_vetement as i32,
            couleur_indices : { 
                let coul : Vec<i32> = v.attributs.couleurs.iter()
                    .map(|c| *c as i32)
                    .collect();

                ModelRc::new(VecModel::from(coul))
            },
            saison_indices          : { 
                let sai : Vec<i32> = v.attributs.saison.iter()
                    .map(|s| *s as i32)
                .collect();

                ModelRc::new(VecModel::from(sai))
            },
            style_indices           :  {
                let sty : Vec<i32> = v.attributs.style.iter()
                .map(|st| *st as i32)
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

    let liste_couleurs : Vec<SharedString> = Couleur::iter().map(|c| c.to_string().into()).collect();
    let liste_saisons : Vec<SharedString> = Saison::iter().map(|c| c.to_string().into()).collect();
    let liste_styles : Vec<SharedString> = Style::iter().map(|c| c.to_string().into()).collect();
    let liste_classes : Vec<SharedString> = ClasseVetement::iter().map(|c| c.to_string().into()).collect();

    let options_couleurs : Vec<option> = liste_couleurs.iter()
        .map(|c| option{
            valeur : c.clone(),
            etat : false,
            }
        ).collect();

    app.global::<Donnees>().set_Couleurs(ModelRc::new(VecModel::from(options_couleurs)));
    //app.global::<Donnees>().set_Saisons(ModelRc::new(VecModel::from(liste_saisons)));
    //app.global::<Donnees>().set_Styles(ModelRc::new(VecModel::from(liste_styles)));
    //app.global::<Donnees>().set_ClasseVetement(ModelRc::new(VecModel::from(liste_classes)));

    app.run()
}