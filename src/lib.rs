pub mod models;

use models::{Farmer};

use std::collections::HashMap;

pub struct Config{
    pub target_farmer : String,
}

impl Config{
    pub fn build(args : &[String]) -> Result<Config, & 'static str>{
        if args.len() < 2{
         return   Err("Farmers name is missing : cargo run -- [name]");
        }else{
            let target_farmer = args[1].clone();

            Ok(Config{target_farmer})
        }
    }
}

pub fn find_and_pay(target : & str, registry : & mut HashMap<u32, Farmer>) ->Result<(), String>{
    let mut found = false;

    for farmer in registry.values_mut () {
        if farmer.name.to_lowercase() == target.to_lowercase(){
            farmer.monthly_payment_processing();
             found = true;
        }
    }
    if found {
      Ok(())
    }else{
        Err(format!("Farmer {} , not found", target))
    }
}