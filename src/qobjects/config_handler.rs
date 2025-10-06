use core::panic;
use std::{
    collections::HashMap, fmt::{
        Display,
        Formatter,
        Result,
    }, fs::{
        read_to_string,
        write,
    }, io::ErrorKind
};

use chrono::{
    NaiveDate,
    Local,

};
use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize, Clone)]
pub enum FoodQuantity {
    Number(u16),
    Grams(u16),
}

impl FoodQuantity {
    fn from_string(quantity: String) -> Option<Self> {
        match quantity.trim().to_lowercase().as_str() {
            q if q.ends_with("g") => {
                let num_part = q.trim_end_matches("g").trim();
                let grams = num_part.parse().ok()?;
                Some(FoodQuantity::Grams(grams))
            },
            q => {
                let number = q.parse().ok()?;
                Some(FoodQuantity::Number(number))
            }
        }
    }
}

impl Display for FoodQuantity {
    fn fmt(&self, f: &mut Formatter<'_>) -> Result {
        match self {
            FoodQuantity::Number(n) => write!(f, "x {n}"),
            FoodQuantity::Grams(g) => write!(f, "x {g} grams"),
        }
    }
    
}

#[derive(Serialize, Deserialize, Clone)]
pub struct FoodItem {
    description: String,
    calories: u16,
    protein: u16,
    carbs: u16,
    fats: u16,
    quantity: FoodQuantity,
}

impl FoodItem {
    pub fn description(&self) -> &str {
        &self.description
    }

    pub fn quantity(&self) -> &FoodQuantity {
        &self.quantity
    }

    pub fn calories(&self) -> u16 {
        self.calories
    }

    pub fn protein(&self) -> u16 {
        self.protein
    }

    pub fn carbs(&self) -> u16 {
        self.carbs
    }

    pub fn fats(&self) -> u16 {
        self.fats
    }

    pub fn from_string(description: String, protein: String, carbs: String, fats: String, quantity: String) -> Option<Self> {
        let protein = protein.parse().ok()?;
        let carbs = carbs.parse().ok()?;
        let fats = fats.parse().ok()?;
        let calories = (protein * 4) + (carbs * 4) + (fats * 9);
        let quantity = FoodQuantity::from_string(quantity)?;
        Some(FoodItem { description, calories, protein, carbs, fats, quantity })
    }

    pub fn to_string_with_amount(&self, amount: f64) -> String {
        let amount_string = match self.quantity {
            FoodQuantity::Number(n) => format!("{}", (100.0 * amount * n as f64).round() / 100.0),
            FoodQuantity::Grams(g) => format!("{} g", (amount * g as f64).round()),
        };

        format!("{}\n{} kcal, {}g protein, {}g carbs, {}g fats in {}", 
            self.description, 
            (self.calories as f64 * amount * 100.0).round() / 100.0, 
            (self.protein as f64 * amount * 100.0).round() / 100.0, 
            (self.carbs as f64 * amount * 100.0).round() / 100.0, 
            (self.fats as f64 * amount * 100.0).round() / 100.0,
            amount_string,
        )
    }

}

impl Display for FoodItem {
    fn fmt(&self, f: &mut Formatter<'_>) -> Result {
        write!(f, "{}\n{} kcal, {}g protein, {}g carbs, {}g fats",  
            self.description, 
            self.calories, 
            self.protein, 
            self.carbs, 
            self.fats,
        )
    }
}

#[derive(Serialize, Deserialize, Clone)]
pub struct LoggedFood {
    food: String,
    date: NaiveDate,
    amount: f64,
}

impl LoggedFood {
    pub fn from_string(food: String, date: String, amount: String) -> Option<Self> {
        let amount: f64 = amount.parse().ok()?;
        let date = NaiveDate::parse_from_str(&date, "%d.%m.%Y").unwrap_or( Local::now().date_naive());
        Some(LoggedFood { food, date, amount })
    }

    pub fn food(&self) -> &str {
        &self.food
    }

    pub fn date(&self) -> NaiveDate {
        self.date
    }

    pub fn date_string(&self) -> String {
        self.date.format("%d.%m.%Y").to_string()
    }

    pub fn amount(&self) -> f64 {
        self.amount
    }
}

#[derive(Serialize, Deserialize, Default)]
pub struct Config {
    pub food_types: HashMap<String, FoodItem>,
    pub logged_food: Vec<LoggedFood>,
}

impl Config {
    pub fn read() -> Self {
        match read_to_string("config.json") {
            Ok(data) => match serde_json::from_str(&data) {
                Ok(config) => config,
                Err(why) => panic!("Failed to parse config file: {why:?}"),
            },
            Err(why) => match why.kind() {
                ErrorKind::NotFound => {
                    Config::default().write();
                    Config::default()
                },
                _ => panic!("Failed to read config file: {why:?}"),
            },
        }
    }

    pub fn write(&self) {
        if let Ok(config_data) = serde_json::to_string_pretty(self) {
            let _ = write("config.json", config_data);
        }
    }

    pub fn food_types_list(&self) -> Vec<FoodItem> {
        self.food_types.values().cloned().collect()
    }
}