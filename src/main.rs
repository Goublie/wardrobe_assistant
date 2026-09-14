use serde_derive::Deserialize;
use serde_json::*;
use std::fs::File;
use std::io::BufReader;
use std::path::PathBuf;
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

#[derive(Deserialize, Debug)]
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

fn main() {
    let path = PathBuf::from(r"./vetements.json");
    let vetements : Vec<Vetement> = load_dressing(path);

    let a = random_range(0..vetements.len());
    let b = random_range(0..vetements.len());

    println!("{}", vetements[a].chemin_image.display());
    println!("{}", vetements[b].chemin_image.display());
}