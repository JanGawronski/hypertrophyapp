use std::collections::HashMap;

use qmetaobject::*;

use super::config_handler::{
    Config,
    FoodItem,
    LoggedFood,
};

#[derive(Default, QObject)]
pub struct FoodLogger {
    base: qt_base_class!(trait QAbstractListModel),
    list: Vec<FoodItem>,
    display_list: Vec<FoodItem>,
    current_index: u32,

    switched_to_select_food: qt_signal!(),
    switched_to_specify: qt_signal!(),
    switched_to_add_food: qt_signal!(),

    current_food_description: qt_property!(String; NOTIFY current_food_description_changed),
    current_food_description_changed: qt_signal!(),

    current_food_quantity: qt_property!(String; NOTIFY current_food_quantity_changed),
    current_food_quantity_changed: qt_signal!(),

    select_row: qt_method!(fn(&mut self, index: u32)),
    text_changed_handler: qt_method!(fn(&mut self, text: String)),
    search_food_input_entered_handler: qt_method!(fn(&mut self)),
    log_food: qt_method!(fn(&mut self, amount: String, date: String)),
    add_food: qt_method!(fn(&mut self, description: String, protein: String, carbs: String, fats: String, quantity: String)),
    switch_to_select_food_view: qt_method!(fn(&mut self)),
    switch_to_add_food_view: qt_method!(fn(&mut self)),
}

impl FoodLogger {
    fn select_row(&mut self, index: u32) {
        if let Some(food) = self.display_list.get(index as usize) {
            self.current_index = index;

            self.current_food_description = food.to_string();
            self.current_food_description_changed();

            self.current_food_quantity = food.quantity().to_string();
            self.current_food_quantity_changed();

            self.switched_to_specify();
        }
    }

    fn text_changed_handler(&mut self, text: String) {
        let end = self.display_list.len();
        (self as &mut dyn QAbstractListModel).begin_remove_rows(0, end as i32 - 1);
        self.display_list.clear();
        (self as &mut dyn QAbstractListModel).end_remove_rows();

        let filtered_items = if text.trim() != "" {
            self.list.iter()
                .filter(|item| item.description().to_lowercase().contains(&text.to_lowercase()))
                .cloned()
                .collect()
        } else {
            self.list.clone()
        };

        (self as &mut dyn QAbstractListModel).begin_insert_rows(0, filtered_items.len() as i32 - 1);
        self.display_list = filtered_items;
        (self as &mut dyn QAbstractListModel).end_insert_rows();
    }

    fn search_food_input_entered_handler(&mut self) {
        if self.display_list.len() > 0 {
            self.select_row(0);
        }
    }

    fn log_food(&mut self, amount: String, date: String) {
        if let Some(food) = self.display_list.get(self.current_index as usize) {
            if let Some(logged_food) =  LoggedFood::from_string(food.description().into(), date, amount) {
                let mut config = Config::read();
                config.logged_food.push(logged_food);
                config.write();
            }
        }

        self.switch_to_select_food_view();
    }

    fn switch_to_select_food_view(&mut self) {
        self.list = Config::read().food_types_list();
        self.text_changed_handler("".into());
        self.switched_to_select_food();
    }

    fn switch_to_add_food_view(&mut self) {
        self.switched_to_add_food();
    }

    fn add_food(&mut self, description: String, protein: String, carbs: String, fats: String, quantity: String) {
        if let Some(food) = FoodItem::from_string(description, protein, carbs, fats, quantity) {
            let mut config = Config::read();
            config.food_types.insert(food.description().into(), food);
            config.write();
            self.list = config.food_types_list();
            self.switch_to_select_food_view();
        }
    }

}

impl QAbstractListModel for FoodLogger {
    fn row_count(&self) -> i32 {
        self.display_list.len() as i32
    }
    fn data(&self, index: QModelIndex, role: i32) -> QVariant {
        match (self.display_list.get(index.row() as usize), role) {
            (Some(element), USER_ROLE) => QString::from(element.description()).into(),
            _ => QVariant::default(),
        }
    }
    fn role_names(&self) -> HashMap<i32, QByteArray> {
        HashMap::from([(USER_ROLE, "description".into())])
    }
}
