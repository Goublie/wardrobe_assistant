use rand::seq::index;
use serde_derive::Deserialize;
use serde_json::from_reader;

use std::fs::File;
use std::io::BufReader;
use std::path::PathBuf;

slint::include_modules!();
use slint::*;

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

#[derive(Deserialize, Debug, Clone)]
struct Vetement{
    chemin_image  : PathBuf
    //saison      : Saison,
    //couleurs    : Vec<Couleur>,
    //image       : IMG
    //type        : haut ou bas
    
}

fn load_dressing(chemin : PathBuf) -> Vec<Vetement>{
    let fichier = File::open(chemin).expect("Erreur, fichier introuvable");
    let lecteur = BufReader::new(fichier);

    let mut vetements:Vec<Vetement> = Vec::new();
    
    vetements = from_reader(lecteur).expect("Erreur de format");

    vetements
}

fn main() -> Result<(), slint::PlatformError>{
    //CHARGEMENT JSON
    let path = PathBuf::from(r"./vetements_exemple.json");
    let vetements : Vec<Vetement> = load_dressing(path);

    let a = random_range(0..vetements.len());
    let b = random_range(0..vetements.len());

    println!("{}", vetements[a].chemin_image.display());
    println!("{}", vetements[b].chemin_image.display());

    // FIN CHARGEMENT JSON
    let app = ecran::new()?;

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

    app.run()
}