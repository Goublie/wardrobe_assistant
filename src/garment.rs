use crate::GarmentUI;

use serde::{Serialize, Deserialize};
use std::path::PathBuf;
use slint::*;
use strum::*;

macro_rules! caracteristic_enum {
    ($enum_name:ident { $($option:ident),* }) => {
        
        #[derive(Serialize, Deserialize, Debug, Clone, Copy, strum_macros::EnumIter, strum_macros::Display, PartialEq, strum_macros::FromRepr)]
        #[serde(rename_all = "lowercase")]
        pub enum $enum_name {
            $($option),*
        }
    };
}

caracteristic_enum!(Color {Beige, Bleu, Brun, Jaune, Orange, Rose, Rouge, Vert, Violet});

caracteristic_enum!( GarmentType {Haut, Bas, Chaussures, Complet});

caracteristic_enum!( Season {Printemps, Ete, Automne, Hiver});

caracteristic_enum!( Style {Chill, Sport, Chic, Comfy});

#[derive(Deserialize, Debug, Clone, Serialize)]
pub struct Attributes{
    pub garment_type    : GarmentType,   
    pub colors          : Vec<Color>,
    pub seasons         : Vec<Season>,
    pub styles          : Vec<Style>
}


//Garment with the path of the image
#[derive(Deserialize, Debug, Clone, serde::Serialize)]
pub struct GarmentAsTxt{
    pub image_name      : String,
    
    #[serde(flatten)] //needs to be flatten for json
    pub attributes       : Attributes
}

//Struct vetement avec l'image 
#[derive(Debug, Clone)]
pub struct Garment{
    pub image       : Image,
    pub attributes   : Attributes,
}

impl From<&Garment> for GarmentUI{
    fn from(g: &Garment) -> Self {
        GarmentUI {
            image           : g.image.clone(),
            type_index      : g.attributes.garment_type as i32,
            active_colors   : { 
                let colors : Vec<bool> = Color::iter().map(|c| 
                    g.attributes.colors.contains(&c)
                ).collect();

                ModelRc::new(VecModel::from(colors))
            },
            active_seasons  : { 
                let seasons : Vec<bool> = Season::iter()
                    .map(|s| g.attributes.seasons.contains(&s))
                .collect();

                ModelRc::new(VecModel::from(seasons))
            },
            active_styles   : {
                let styles : Vec<bool> = Style::iter()
                .map(|st| g.attributes.styles.contains(&st))
                .collect();

                ModelRc::new(VecModel::from(styles))
            }
        }
    }
}

impl From<&GarmentUI> for GarmentAsTxt {
    fn from(g : &GarmentUI) -> Self {
        let image_path = g.image.path().unwrap().to_path_buf();
        let image_name: String = image_path.file_name().unwrap().to_str().unwrap().to_string();

        let mut temp_colors : Vec<Color> = vec![];

        for (index, is_attribute) in g.active_colors.iter().enumerate() {
            if is_attribute {
                let color : Color = Color::from_repr(index as usize).unwrap();

                temp_colors.push(color);
            }
        }

        let mut temp_seasons : Vec<Season> = vec![];

        for (index, is_attribute) in g.active_seasons.iter().enumerate() {
            if is_attribute {
                let season : Season = Season::from_repr(index as usize).unwrap();

                temp_seasons.push(season);
            }
        }

        let mut temp_styles : Vec<Style> = vec![];

        for (index, is_attribute) in g.active_styles.iter().enumerate() {
            if is_attribute {
                let style : Style = Style::from_repr(index as usize).unwrap();

                temp_styles.push(style);
            }
        }

        let temp_attributes = Attributes {
            garment_type    : GarmentType::from_repr(g.type_index as usize).unwrap(),
            colors          : temp_colors,
            seasons         : temp_seasons,
            styles          : temp_styles,
        };

        GarmentAsTxt {
            image_name      : image_name,
            attributes      : temp_attributes
        }
    }
}

impl Garment {
    pub fn from_txt (g: &GarmentAsTxt, image_directory: &PathBuf) -> Self {
        let image_path = image_directory.join(&g.image_name);
        Garment { 
            image       : Image::load_from_path(image_path.as_path()).unwrap(), 
            attributes   : g.attributes.clone()
        }
    }
}