use crate::garment::Garment;
use crate::App;

use slint::ComponentHandle;
use rand::*;

pub fn init_closet(clothes: Vec<Garment>, app: &App){
    //Displaying an image

    let list_for_closure = clothes.clone();
    
    let app_weak = app.as_weak();

    app.on_change_top(move || {
        let real_app = app_weak.unwrap();
        
        let index = random_range(0..list_for_closure.len());
        let image = list_for_closure[index].image.clone();
    
        real_app.set_top_image(image);
    });
    
    let list_for_closure = clothes.clone();

    let app_weak = app.as_weak();

    app.on_change_bottom(move || {
        let real_app = app_weak.unwrap();
    
        let index = random_range(0..list_for_closure.len());
        let image= list_for_closure[index].image.clone();
    
        real_app.set_bottom_image(image);
    });

    let list_for_closure = clothes.clone();

    let app_weak = app.as_weak();

    app.on_change_middle(move || {
        let real_app = app_weak.unwrap();
    
        let index = random_range(0..list_for_closure.len());
        let image= list_for_closure[index].image.clone();
    
        real_app.set_middle_image(image);
    });

}