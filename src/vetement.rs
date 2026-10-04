use serde::Serialize;
use serde_derive::Deserialize;
use std::path::PathBuf;
use slint::*;
use strum::*;

use crate::VetementUI;

#[derive(Deserialize, Debug, Clone, Copy, EnumIter, Display, PartialEq, FromRepr, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Couleur {Beige, Bleu, Brun, Jaune, Orange, Rose, Rouge, Vert, Violet }

#[derive(Deserialize, Debug, Clone, Copy, EnumIter, Display, FromRepr, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum ClasseVetement {Haut, Bas, Chaussures, Complet}

#[derive(Deserialize, Debug, Clone, Copy, EnumIter, Display, PartialEq, FromRepr, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Saison {Printemps, Ete, Automne, Hiver}

#[derive(Deserialize, Debug, Clone, Copy, EnumIter, Display, PartialEq, FromRepr, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Style {Chill, Sport, Chic, Comfy}

#[derive(Deserialize, Debug, Clone, Serialize)]
pub struct Attributs{
    pub classe_vetement : ClasseVetement,   
    pub couleurs        : Vec<Couleur>,
    pub saisons         : Vec<Saison>,
    pub styles          : Vec<Style>
}


//Struct vetement avec le chemin de l'image
#[derive(Deserialize, Debug, Clone, serde::Serialize)]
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

impl From<&VetementUI> for VetementAsTxt {
    fn from(v : &VetementUI) -> Self {
        let chemin = v.image.path().unwrap().to_path_buf();

        let mut couleurs_temp : Vec<Couleur> = vec![];

        for (index, est_attribut) in v.couleur_indices.iter().enumerate() {
            if est_attribut {
                let couleur_recup : Couleur = Couleur::from_repr(index as usize).unwrap();

                couleurs_temp.push(couleur_recup);
            }
        }

        let mut saisons_temp : Vec<Saison> = vec![];

        for (index, est_attribut) in v.saison_indices.iter().enumerate() {
            if est_attribut {
                let saison_recup : Saison = Saison::from_repr(index as usize).unwrap();

                saisons_temp.push(saison_recup);
            }
        }

        let mut styles_temp : Vec<Style> = vec![];

        for (index, est_attribut) in v.style_indices.iter().enumerate() {
            if est_attribut {
                let style_recup : Style = Style::from_repr(index as usize).unwrap();

                styles_temp.push(style_recup);
            }
        }

        let attributs_temp = Attributs {
            classe_vetement : ClasseVetement::from_repr(v.classe_vetement_indice as usize).unwrap(),
            couleurs        : couleurs_temp,
            saisons         : saisons_temp,
            styles          : styles_temp,
        };

        VetementAsTxt {
            chemin_image    : chemin,
            attributs       : attributs_temp
        }
    }
}

impl Vetement{
    pub fn from_manifeste(v: VetementAsTxt) -> Self{
        Vetement { 
            image       : Image::load_from_path(v.chemin_image.as_path()).unwrap(), 
            attributs   : v.attributs }
    }

    pub fn to_manifeste(self) -> VetementAsTxt{
        VetementAsTxt { chemin_image: self.image.path().unwrap().to_path_buf(), 
            attributs: self.attributs }
    }
}