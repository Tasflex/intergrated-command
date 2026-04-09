
#[derive(Debug)]
pub enum AccountStatus{
    Active,
    Frozen(String),
    Closed,
}

pub struct Container<T>{
   pub label : String,
   pub  content : T,
}

pub struct Farmer {
  pub  name : String,
  pub  balance : f64,
  pub  tea_weight : f64,
  pub loan_debt : f64,
  pub   fertilizer_debt : f64,
  pub status : Option<AccountStatus>
}

// * Trait Bounds
pub trait Summary{
    fn summarize(&self) ->String{
        String::from("General Factory Asset")
    }
}

// * References With Lifetimes
pub struct Best<'a>{
   pub name : String,
   pub brand : & 'a str,
}




impl Farmer{
    pub fn new(name : String) -> Self{
        Self{
            name,
            balance : 0.0,
            tea_weight : 0.0,
            fertilizer_debt : 0.0,
            loan_debt : 0.0,
            status : Some(AccountStatus::Active)
        }
    }

    // * Monthly Payment Processing.

    pub  fn monthly_payment_processing(& mut self){

       if let Some(AccountStatus::Active) = self.status{
        let gross_payments = self.tea_weight * 30.00;
        let total_deductions = self.loan_debt + self.fertilizer_debt;
        let net_pay = gross_payments - total_deductions;

        self.balance += net_pay;

        println!("--Processing payments : {}--", self.name);
        println!("Total deductions : {} (Loan Debt: {}, Fertilizer Debt : {})", total_deductions, self.loan_debt, self.fertilizer_debt);
        println!("Net Pay : {}", net_pay);

        // * Reset Monthly Stats.
        self.loan_debt = 0.0;
        self.fertilizer_debt = 0.0;
        self.tea_weight = 0.0;
    }else{
        println!("{} Account missing", self.name)
    }
}       
}

 pub fn withdraw(amount: f64, balance: f64) ->Result<f64, String>{
    if amount > balance{
        Err(String::from("Cannot withdraw, Insufficient funds"))
    }else{
        Ok(balance - amount)
    }
 }

impl<T> Container<T>{
  pub fn read_label(&self){
    println!("The container has {}", self.label);
  }
}

impl Container<f64>{
    pub fn double_content(& mut self){
        self.content *= 2.00;
        println!("The container's content was doubled to {}", self.content);
    }
}


pub fn announce_item<T : std::fmt::Display>(item : T){
    println!("We have an announcement {}", item)
}

impl Summary for Farmer{
    fn summarize(&self) ->String{
        format!("The farmer{} has balance {}", self.name, self.balance)
    }
}

impl<T> Summary for Container<T>{
    fn summarize(&self) -> String{
        format!("The container  : {}", self.label)
    }
}


pub fn notify<T : Summary>(item : &T){
     println!("General log, {}", item.summarize())
}

// * Lifetime References.
impl<'a> Best<'a>{
    pub fn bag_info(&self){
        println!("The name of the bag is {}", self.name)
    }
}

pub fn compare_bags<'a>(brand1: & 'a str, brand2: & 'a str) -> & 'a str{
    if brand1.len() > brand2.len() {brand1} else {brand2}
}