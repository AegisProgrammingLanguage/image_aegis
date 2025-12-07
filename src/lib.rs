use aegis_core::{Value, NativeFn};
use std::collections::HashMap;
use std::rc::Rc;
use std::cell::RefCell;

#[unsafe(no_mangle)]
pub extern "C" fn _aegis_register(map: &mut HashMap<String, NativeFn>) {
    map.insert("image_load".to_string(), image_load);
}

fn image_load(args: Vec<Value>) -> Result<Value, String> {
    if args.len() != 1 { 
        return Err("image_load attend 1 argument (chemin)".into()); 
    }

    let path = args[0].as_str()?;

    // 1. Charger l'image avec la crate 'image'
    // open() détecte automatiquement le format (png, jpg...)
    let img = image::open(&path).map_err(|e| format!("Impossible d'ouvrir l'image : {}", e))?;

    // 2. On convertit tout en RGBA8 (standard pour OpenGL)
    // Cela garantit qu'on a 4 octets par pixel (R, G, B, A)
    let rgba_img = img.to_rgba8();
    let (width, height) = rgba_img.dimensions();
    let raw_pixels = rgba_img.into_raw(); // Vec<u8>

    // 3. Conversion vers Aegis (Vec<u8> -> Value::List<Value::Integer>)
    // C'est l'étape coûteuse, mais nécessaire sans type Buffer natif
    let aegis_pixels: Vec<Value> = raw_pixels.iter()
        .map(|&byte| Value::Integer(byte as i64))
        .collect();

    // 4. Création de l'objet résultat (Dictionnaire)
    let mut data_map = HashMap::new();
    data_map.insert("width".to_string(), Value::Integer(width as i64));
    data_map.insert("height".to_string(), Value::Integer(height as i64));
    data_map.insert("channels".to_string(), Value::Integer(4)); // Toujours 4 car on a converti en RGBA
    data_map.insert("data".to_string(), Value::List(Rc::new(RefCell::new(aegis_pixels))));

    println!("[Rust-Image] Chargée : {} ({}x{})", path, width, height);
    
    Ok(Value::Dict(Rc::new(RefCell::new(data_map))))
}
