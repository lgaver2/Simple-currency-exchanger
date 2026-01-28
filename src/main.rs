use std::{collections::HashMap, error, io};
use reqwest::{self};
use serde::{Serialize, Deserialize};

#[derive(Serialize, Deserialize, Debug)]
struct ApiResponce {
    amount: f32,
    base: String,
    date: String,
    rates: HashMap<String, f32>,
}

fn show_currencies(rates: &HashMap<String, f32>) {
    println!("available currencies");
    for (currency, _) in rates.iter() {
        print!("{currency} ");
    }
    println!();
    println!("choose your currency to compare with euro");
}
#[tokio::main]
async fn main() -> Result<(), Box<dyn error::Error>>{
    let url = "https://api.frankfurter.app/latest";
    let body = reqwest::get(url)
        .await?
        .json::<ApiResponce>()
        .await?;

    println!("EUR vs USD {}", body.rates.get("USD").expect("a float value"));

    
    show_currencies(&body.rates);
    let mut user_choice = String::new();
    io::stdin()
        .read_line(&mut user_choice)
        .expect("failed to readline");
    let user_choice = user_choice.trim();

    println!("input your amount in euro");
    let mut user_amount = String::new();
    io::stdin()
        .read_line(&mut user_amount)
        .expect("failed to read line");
    let value = user_amount.trim().parse::<f32>().expect("not an float");

    println!("{} euro is equal to {}{}", value, value * body.rates.get(user_choice).unwrap(), user_choice);

    
    Ok(())
}
