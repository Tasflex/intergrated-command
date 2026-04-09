use intergrated_command::{Config, find_and_pay};

use intergrated_command::models::{Farmer, AccountStatus, Container, announce_item, withdraw, notify, Best, compare_bags};

use std::{env, process, error::Error, collections::HashMap};


fn main(){
let args : Vec<String> = env::args().collect();

let config = Config::build(&args).unwrap_or_else(|err|{
    eprintln!("Problem parsing arguments {} ", err);
    process::exit(1);
});

let mut factory_register : HashMap<u32, Farmer> = HashMap::new();

let mut f1 = Farmer::new(String::from("John Doe"));
f1.tea_weight = 568.90;
f1.loan_debt = 68.90;

factory_register.insert(102, f1);
factory_register.insert(103, Farmer::new(String::from("Sally Rally")));

println!("Looking for {}", config.target_farmer);

if let Err(e) = find_and_pay(&config.target_farmer, & mut factory_register){
    eprintln!("Search Error {}", e);
    process::exit(1);
}

println!("Factory Audit Complete");


let government_subsidy = 50.0;

let calculate_bonus = |weight : f64|{
    weight * 2.0 + government_subsidy
};

let bonus = calculate_bonus (100.00);



}