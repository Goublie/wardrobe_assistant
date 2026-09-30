mod vetement;
mod loader;

use vetement::*;
use loader::load_dressing;

slint::include_modules!();

impl From<&Vetement> for VetementUI{
    fn from(v: &Vetement) -> Self {
        VetementUI {
            image           : v.image.clone(),
            classe_vetement : match v.attributs.classe_vetement {
                ClasseVetement::Bas => ClasseVetementUI::Bas,
                ClasseVetement::Chaussures=>ClasseVetementUI::Chaussures,
                ClasseVetement::Complet=>ClasseVetementUI::Complet,
                ClasseVetement::Haut=>ClasseVetementUI::Haut,
            },
            couleurs : { 
                let coul : Vec<CouleurUI> = v.attributs.couleurs.iter()
                    .map(|c| 
                        match c {
                            Couleur::Beige  => CouleurUI::Beige,
                            Couleur::Bleu   => CouleurUI::Bleu,
                            Couleur::Brun   => CouleurUI::Brun,
                            Couleur::Jaune  => CouleurUI::Jaune,
                            Couleur::Orange => CouleurUI::Orange,
                            Couleur::Rose   => CouleurUI::Rose,
                            Couleur::Rouge  => CouleurUI::Rouge,
                            Couleur::Vert   => CouleurUI::Vert,
                            Couleur::Violet => CouleurUI::Violet,                        
                        }
                    )
                .collect();

                ModelRc::new(VecModel::from(coul))
            },
            saison          : { 
                let sai : Vec<SaisonUI> = v.attributs.saison.iter()
                    .map(|s|
                        match s {
                            Saison::Automne     => SaisonUI::Automne,
                            Saison::Ete         => SaisonUI::Ete,
                            Saison::Hiver       => SaisonUI::Hiver,
                            Saison::Printemps   => SaisonUI::Printemps,
                        }
                    )
                .collect();

                ModelRc::new(VecModel::from(sai))
            },
            style           :  {
                let sty : Vec<StyleUI> = v.attributs.style.iter()
                .map(|st|
                    match st {
                        Style::Chic     => StyleUI::Chic,
                        Style::Chill    => StyleUI::Chill,
                        Style::Comfy    => StyleUI::Comfy,
                        Style::Sport    => StyleUI::Sport,
                    }
                )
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

    app.run()
}