use crate::vetement::{Vetement, Couleur, Saison, Style, ClasseVetement, VetementAsTxt};
use crate::{App, VetementUI, option, Possibilites};
use crate::storage::write_dressing;
use crate::CHEMIN;

use slint::{ModelRc, VecModel, SharedString, Model, ComponentHandle};
use std::path::PathBuf;
use strum::*;


pub fn init_edit(vetements: Vec<Vetement> ,app: &App){
    
    let vetements_ui : Vec<VetementUI> = vetements.iter()
    .map(|v| v.into())
    .collect();

    app.set_liste_vetements(ModelRc::new(VecModel::from(vetements_ui)));

    let options_couleurs : Vec<option> = Couleur::iter().map(|c| option{
            valeur : c.to_string().into(),
            etat : false,}).collect();
    let options_saisons : Vec<option> = Saison::iter().map(|s| option{
            valeur : s.to_string().into(),
            etat : false,}).collect();
    let options_styles : Vec<option> = Style::iter().map(|s| option{
            valeur : s.to_string().into(),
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

        write_dressing(chemin,vetement);
    });
}

