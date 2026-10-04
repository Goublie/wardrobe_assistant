use crate::vetement::Vetement;
use crate::App;
use slint::ComponentHandle;
use rand::*;

pub fn init_dressing(vetements: Vec<Vetement>, app: &App){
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
}