use std::collections::HashMap;

use qmetaobject::*;

use super::config_handler::{
    Config,
    FoodItem,
    LoggedFood,
};

const DATE_ROLE: i32 = USER_ROLE + 1;
const SUMMARY_ROLE: i32 = USER_ROLE + 2;

#[derive(Default, QObject)]
pub struct FoodHistory {
    base: qt_base_class!(trait QAbstractListModel),
    food_types: HashMap<String, FoodItem>,
    days: Vec<Vec<LoggedFood>>,

    switched_to_history: qt_signal!(),

    switch_to_history_view: qt_method!(fn(&mut self)),
}

impl FoodHistory {
    fn switch_to_history_view(&mut self) {
        let config = Config::read();
        self.food_types = config.food_types;
        let mut days = config.logged_food
            .iter()
            .fold(HashMap::<_, Vec<LoggedFood>>::new(), |mut acc, item| {
                acc.entry(item.date())
                    .or_default()
                    .push(item.clone());
                acc
            })
            .into_iter()
            .collect::<Vec<_>>();

        days.sort_by_key(|(date, _)| *date);
        days.reverse();

        let days = days.into_iter().map(|(_, v)| v).collect::<Vec<_>>();

        let end = self.days.len();

        (self as &mut dyn QAbstractListModel).begin_remove_rows(0, end as i32 - 1);
        self.days.clear();
        (self as &mut dyn QAbstractListModel).end_remove_rows();

        (self as &mut dyn QAbstractListModel).begin_insert_rows(0, days.len() as i32 - 1);
        self.days = days;
        (self as &mut dyn QAbstractListModel).end_insert_rows();

        self.switched_to_history();
    }

    fn summary_for_day(&self, day: &Vec<LoggedFood>) -> String {
        let (protein, carbs, fats) = day.iter().fold((0.0, 0.0, 0.0), |acc, logged_food| {
            if let Some(food_item) = self.food_types.get(logged_food.food()) {
                (
                    acc.0 + food_item.protein() as f64 * logged_food.amount(),
                    acc.1 + food_item.carbs() as f64 * logged_food.amount(),
                    acc.2 + food_item.fats() as f64 * logged_food.amount(),
                )
            } else {
                acc
            }
        });
        format!("{} kcal, {protein}g protein, {carbs}g carbs, {fats}g fats", protein * 4.0 + carbs * 4.0 + fats * 9.0)
    }
}

impl QAbstractListModel for FoodHistory {
    fn row_count(&self) -> i32 {
        self.days.len() as i32
    }
    fn data(&self, index: QModelIndex, role: i32) -> QVariant {
        match (self.days.get(index.row() as usize), role) {
            (Some(element), USER_ROLE) => {
                QStringList::from(element
                    .iter().map(|logged_food| format!("{} {}", logged_food.food(), logged_food.amount()))
                    .collect::<Vec<_>>()).into()
                },
            (Some(element), DATE_ROLE) => {
                if let Some(first) = element.first() {
                    QString::from(first.date_string()).into()
                } else {
                    QVariant::default()
                }
            },
            (Some(element), SUMMARY_ROLE) => QString::from(self.summary_for_day(element)).into(),
            _ => QVariant::default(),
        }
    }
    fn role_names(&self) -> HashMap<i32, QByteArray> {
        HashMap::from([
            (USER_ROLE, "description".into()),
            (DATE_ROLE, "date".into()),
            (SUMMARY_ROLE, "summary".into()),
        ])
    }
}
