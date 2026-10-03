use serde_derive::Deserialize;
use std::path::PathBuf;
use slint::*;
use strum::*;

#[derive(Deserialize, Debug, Clone, Copy, EnumIter, Display, PartialEq)]
#[serde(rename_all = "lowercase")]
pub enum Couleur {Beige, Bleu, Brun, Jaune, Orange, Rose, Rouge, Vert, Violet }

#[derive(Deserialize, Debug, Clone, Copy, EnumIter, Display)]
#[serde(rename_all = "lowercase")]
pub enum ClasseVetement {Haut, Bas, Chaussures, Complet}

#[derive(Deserialize, Debug, Clone, Copy, EnumIter, Display, PartialEq)]
#[serde(rename_all = "lowercase")]
pub enum Saison {Printemps, Ete, Automne, Hiver}

#[derive(Deserialize, Debug, Clone, Copy, EnumIter, Display, PartialEq)]
#[serde(rename_all = "lowercase")]
pub enum Style {Chill, Sport, Chic, Comfy}

#[derive(Deserialize, Debug, Clone)]
pub struct Attributs{
    pub classe_vetement : ClasseVetement,   
    pub couleurs        : Vec<Couleur>,
    pub saison          : Vec<Saison>,
    pub style           : Vec<Style>
}


//Struct vetement avec le chemin de l'image
#[derive(Deserialize, Debug, Clone)]
pub struct VetementAsTxt{
    pub chemin_image    : PathBuf,
    
    #[serde(flatten)] //"applatis" la struct attributs (la déplie simplement)
    pub attributs       : Attributs
}

//Struct vetement avec l'image 
#[derive(Debug, Clone)]
pub struct Vetement{
    pub image       : Image,
    pub attributs   : Attributs,
}

impl Vetement{
    pub fn from_manifeste(v: VetementAsTxt) -> Self{
        Vetement { 
            image       : Image::load_from_path(v.chemin_image.as_path()).unwrap(), 
            attributs   : v.attributs }
    }
}