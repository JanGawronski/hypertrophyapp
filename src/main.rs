mod qobjects;

use qmetaobject::prelude::*;

qrc!(my_resource,
    "todos/qml" {
        "main.qml",
    },
);

fn main() {
    my_resource();
    qml_register_type::<qobjects::FoodLogger>(c"RustCode", 1, 0, c"FoodLogger");
    qml_register_type::<qobjects::FoodHistory>(c"RustCode", 1, 0, c"FoodHistory");
    let mut engine = QmlEngine::new();
    engine.load_file("qrc:/todos/qml/main.qml".into());
    engine.exec();
}
