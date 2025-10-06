import QtQuick 2.9
import QtQuick.Controls 2.2
import QtQuick.Layouts 1.3
import RustCode 1.0

ApplicationWindow {
    visible: true
    width: 450
    height: 580

    Component.onCompleted: {
        search_food_input.forceActiveFocus()
    }

    FoodLogger {
        id: food_logger_model

        Component.onCompleted: {
            food_logger_model.switch_to_select_food_view()
        }
    }

    FoodHistory {
        id: food_history_model
    }

    Connections {
        target: food_logger_model
        
        function onSwitched_to_select_food() {
            search_food_input.text = ""
            search_food_input.forceActiveFocus()
            stack.currentIndex = 0
        }

        function onSwitched_to_specify() {
            amount_input.text = ""
            date_input.text = ""
            amount_input.forceActiveFocus()
            stack.currentIndex = 1
        }

        function onSwitched_to_add_food() {
            description_input.text = ""
            protein_input.text = ""
            carbs_input.text = ""
            fats_input.text = ""
            default_amount_input.text = ""
            description_input.forceActiveFocus()
            stack.currentIndex = 2
        }
    }

    Connections {
        target: food_history_model
        function onSwitched_to_history() {
            stack.currentIndex = 3
        }
    }

    function handle_keys(event) {
        if (event.modifiers & Qt.ControlModifier) {
            switch (event.key) {
                case Qt.Key_1:
                    food_logger_model.switch_to_select_food_view()
                    break;
                case Qt.Key_2:
                    food_logger_model.switch_to_add_food_view()
                    break;
                case Qt.Key_3:
                    food_history_model.switch_to_history_view()
                    break;
            }
        }
    }

    Component {
        id: todoDelegate
        RowLayout {
            width: (parent != null) ? parent.width : 450
            height: 30
            Item {
                Layout.fillWidth: true
                Layout.fillHeight: true
                Label {
                    id: label
                    text: description
                    anchors.fill: parent
                    verticalAlignment: Text.AlignVCenter
                    font.pixelSize: 20
                }
                MouseArea {
                    id: mouse
                    anchors.fill: parent
                    hoverEnabled: true
                    onClicked: food_logger_model.select_row(index)
                }
            }
        }
    }

    StackLayout {
        id: stack
        anchors.fill: parent
        currentIndex: 0

        Pane {
            Layout.fillWidth: true
            Layout.fillHeight: true
            leftPadding: 0
            Keys.onPressed: (event) => handle_keys(event)

            Page {
                anchors.fill: parent
                header: RowLayout {
                    TextField {
                        id: search_food_input
                        Layout.fillWidth: true
                        placeholderText: "Search food..."
                        onTextChanged: food_logger_model.text_changed_handler(text)
                        onAccepted: food_logger_model.search_food_input_entered_handler()
                    }
                }
                Flickable {
                    anchors.fill: parent
                    ListView {
                        anchors.fill: parent
                        model: food_logger_model
                        delegate: todoDelegate
                    }
                }
            }
        }

        Pane {
            Keys.onPressed: (event) => {
                if (event.key === Qt.Key_Escape) {
                    food_logger_model.switch_to_select_food_view()
                }
            }

            ColumnLayout {
                anchors.centerIn: parent
                spacing: 20

                Text {
                    text: food_logger_model.current_food_description
                    font.pixelSize: 18
                    color: "white"
                }

                RowLayout {
                    spacing: 10
                    
                    TextField {
                        id: amount_input
                        placeholderText: "Enter amount..."
                        onAccepted: food_logger_model.log_food(amount_input.text, date_input.text)
                    }
                
                    Text {
                        text: food_logger_model.current_food_quantity
                        font.pixelSize: 18
                        color: "white"
                    }
                }

                TextField {
                    id: date_input
                    placeholderText: Qt.formatDateTime(new Date(), "dd.MM.yyyy")
                    onAccepted: food_logger_model.log_food(amount_input.text, date_input.text)
                }
                
            }
        }

        Pane {
            Keys.onPressed: (event) => handle_keys(event)

            ColumnLayout {
                anchors.centerIn: parent
                spacing: 20

                Text {
                    text: "Add food:"
                    font.pixelSize: 20
                    color: "white"
                }

                Text {
                    text: "Enter description:"
                    font.pixelSize: 18
                    color: "white"
                }

                TextField {
                    id: description_input
                    placeholderText: "Enter description..."
                    onAccepted: {
                        description_input.text = ""
                    }
                }

                Text {
                    text: "Enter protein [g]:"
                    font.pixelSize: 18
                    color: "white"
                }

                TextField {
                    id: protein_input
                    placeholderText: "Enter protein..."
                    onAccepted: {
                        protein_input.text = ""
                    }
                }

                Text {
                    text: "Enter carbs [g]:"
                    font.pixelSize: 18
                    color: "white"
                }

                TextField {
                    id: carbs_input
                    placeholderText: "Enter carbs..."
                    onAccepted: {
                        carbs_input.text = ""
                    }
                }

                Text {
                    text: "Enter fats [g]:"
                    font.pixelSize: 18
                    color: "white"
                }

                TextField {
                    id: fats_input
                    placeholderText: "Enter fats..."
                    onAccepted: {
                        fats_input.text = ""
                    }
                }
                
                Text {
                    text: "Enter default amount:"
                    font.pixelSize: 18
                    color: "white"
                }

                TextField {
                    id: default_amount_input
                    placeholderText: "Enter amount..."
                    onAccepted: {
                        food_logger_model.add_food(
                            description_input.text,
                            protein_input.text,
                            carbs_input.text,
                            fats_input.text,
                            default_amount_input.text
                        )
                    }
                }
            }
        }

        Pane {
            Layout.fillWidth: true
            Layout.fillHeight: true
            leftPadding: 0

            Keys.onPressed: handle_keys(event)

            Page {
                anchors.fill: parent
                Flickable {
                    anchors.fill: parent
                    ListView {
                        anchors.fill: parent
                        model: food_history_model
                        delegate: Column {
                            Text {
                                text: date
                                font.pixelSize: 25
                                color: "white"
                            }
                            Text {
                                text: summary
                                font.pixelSize: 18
                                color: "lightgray"
                            }
                            Repeater {
                                model: description
                                Text {
                                    text: modelData
                                    font.pixelSize: 20
                                    color: "gray"
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}
