// This file was generated. DO NOT EDIT.
use crate::{Icon, icons};

#[cfg(feature = "pyo3")]
use pyo3::exceptions::PyDeprecationWarning;

#[cfg(feature = "pyo3")]
use pyo3::prelude::*;

pub(super) fn find_part_25(#[cfg(feature = "pyo3")] py: Python, slug: &str) -> Option<Icon> {
    match slug {
        "home-remove-outline" => Some(icons::HOME_REMOVE_OUTLINE),
        "arrow-up-circle" => Some(icons::ARROW_UP_CIRCLE),
        "flask-empty-outline" => Some(icons::FLASK_EMPTY_OUTLINE),
        "shield-moon" => Some(icons::SHIELD_MOON),
        "card-bulleted-off-outline" => Some(icons::CARD_BULLETED_OFF_OUTLINE),
        "klingon" => Some(icons::KLINGON),
        "phone-incoming-outgoing" => Some(icons::PHONE_INCOMING_OUTGOING),
        "square-circle-outline" => Some(icons::SQUARE_CIRCLE_OUTLINE),
        "bacteria" => Some(icons::BACTERIA),
        "tab-remove" => Some(icons::TAB_REMOVE),
        "map-marker-distance" => Some(icons::MAP_MARKER_DISTANCE),
        "boom-gate-alert-outline" => Some(icons::BOOM_GATE_ALERT_OUTLINE),
        "format-text-rotation-none" => Some(icons::FORMAT_TEXT_ROTATION_NONE),
        "alpha-b-box-outline" => Some(icons::ALPHA_B_BOX_OUTLINE),
        "file-minus-outline" => Some(icons::FILE_MINUS_OUTLINE),
        "folder-question-outline" => Some(icons::FOLDER_QUESTION_OUTLINE),
        "head-alert-outline" => Some(icons::HEAD_ALERT_OUTLINE),
        "cog-stop-outline" => Some(icons::COG_STOP_OUTLINE),
        "emoticon-minus" => Some(icons::EMOTICON_MINUS),
        #[allow(deprecated)]
        "jquery" => {
            #[cfg(feature = "pyo3")]
            {
                PyDeprecationWarning::new_err("The icon 'jquery' is deprecated.").print(py);
            }
            Some(icons::JQUERY)
        }
        "smoking-pipe" => Some(icons::SMOKING_PIPE),
        "video" => Some(icons::VIDEO),
        "archive-arrow-up-outline" => Some(icons::ARCHIVE_ARROW_UP_OUTLINE),
        "gradient-vertical" => Some(icons::GRADIENT_VERTICAL),
        "car-defrost-front" => Some(icons::CAR_DEFROST_FRONT),
        "beaker-plus" => Some(icons::BEAKER_PLUS),
        "weather-sunny-alert" => Some(icons::WEATHER_SUNNY_ALERT),
        "trophy-outline" => Some(icons::TROPHY_OUTLINE),
        "clock-minus-outline" => Some(icons::CLOCK_MINUS_OUTLINE),
        "chat-minus" => Some(icons::CHAT_MINUS),
        "clock-time-six-outline" => Some(icons::CLOCK_TIME_SIX_OUTLINE),
        "numeric-6-circle-outline" => Some(icons::NUMERIC_6_CIRCLE_OUTLINE),
        "application-cog" => Some(icons::APPLICATION_COG),
        "clock-remove-outline" => Some(icons::CLOCK_REMOVE_OUTLINE),
        "invoice-text" => Some(icons::INVOICE_TEXT),
        "math-integral-box" => Some(icons::MATH_INTEGRAL_BOX),
        "help-circle" => Some(icons::HELP_CIRCLE),
        "signature-freehand" => Some(icons::SIGNATURE_FREEHAND),
        "currency-jpy" => Some(icons::CURRENCY_JPY),
        "cellphone-key" => Some(icons::CELLPHONE_KEY),
        "trumpet" => Some(icons::TRUMPET),
        "numeric-2-box-outline" => Some(icons::NUMERIC_2_BOX_OUTLINE),
        "tally-mark-5" => Some(icons::TALLY_MARK_5),
        "alpha-c-circle-outline" => Some(icons::ALPHA_C_CIRCLE_OUTLINE),
        "math-norm" => Some(icons::MATH_NORM),
        "arrow-bottom-left-bold-box" => Some(icons::ARROW_BOTTOM_LEFT_BOLD_BOX),
        "alpha-d-circle-outline" => Some(icons::ALPHA_D_CIRCLE_OUTLINE),
        "rocket" => Some(icons::ROCKET),
        "radioactive" => Some(icons::RADIOACTIVE),
        "file-word-box" => Some(icons::FILE_WORD_BOX),
        "printer-pos-outline" => Some(icons::PRINTER_POS_OUTLINE),
        "wrench-clock" => Some(icons::WRENCH_CLOCK),
        "cloud-minus" => Some(icons::CLOUD_MINUS),
        "eye-arrow-left-outline" => Some(icons::EYE_ARROW_LEFT_OUTLINE),
        "arrow-expand" => Some(icons::ARROW_EXPAND),
        "format-align-justify" => Some(icons::FORMAT_ALIGN_JUSTIFY),
        "home-floor-2" => Some(icons::HOME_FLOOR_2),
        "chevron-triple-left" => Some(icons::CHEVRON_TRIPLE_LEFT),
        "table-large" => Some(icons::TABLE_LARGE),
        "calendar-blank-outline" => Some(icons::CALENDAR_BLANK_OUTLINE),
        "battery-charging-100" => Some(icons::BATTERY_CHARGING_100),
        "table-picnic" => Some(icons::TABLE_PICNIC),
        "printer-pos-minus" => Some(icons::PRINTER_POS_MINUS),
        "function" => Some(icons::FUNCTION),
        "tag-arrow-left" => Some(icons::TAG_ARROW_LEFT),
        "wall-sconce-round-outline" => Some(icons::WALL_SCONCE_ROUND_OUTLINE),
        "numeric-4-box-multiple" => Some(icons::NUMERIC_4_BOX_MULTIPLE),
        "map" => Some(icons::MAP),
        "reply-all" => Some(icons::REPLY_ALL),
        "silo-outline" => Some(icons::SILO_OUTLINE),
        "file-document-alert-outline" => Some(icons::FILE_DOCUMENT_ALERT_OUTLINE),
        "video-plus" => Some(icons::VIDEO_PLUS),
        "decimal-decrease" => Some(icons::DECIMAL_DECREASE),
        "medical-bag" => Some(icons::MEDICAL_BAG),
        "chevron-up-circle" => Some(icons::CHEVRON_UP_CIRCLE),
        "account-lock-open" => Some(icons::ACCOUNT_LOCK_OPEN),
        "format-strikethrough-variant" => Some(icons::FORMAT_STRIKETHROUGH_VARIANT),
        "presentation-play" => Some(icons::PRESENTATION_PLAY),
        "picture-in-picture-top-right" => Some(icons::PICTURE_IN_PICTURE_TOP_RIGHT),
        "notebook-minus" => Some(icons::NOTEBOOK_MINUS),
        "book-search" => Some(icons::BOOK_SEARCH),
        "folder-wrench-outline" => Some(icons::FOLDER_WRENCH_OUTLINE),
        "wall-fire" => Some(icons::WALL_FIRE),
        "symbol" => Some(icons::SYMBOL),
        "check-underline-circle-outline" => Some(icons::CHECK_UNDERLINE_CIRCLE_OUTLINE),
        "console-network-outline" => Some(icons::CONSOLE_NETWORK_OUTLINE),
        "blinds-horizontal-closed" => Some(icons::BLINDS_HORIZONTAL_CLOSED),
        "faucet" => Some(icons::FAUCET),
        "eject-outline" => Some(icons::EJECT_OUTLINE),
        "comment-outline" => Some(icons::COMMENT_OUTLINE),
        "calendar-month-outline" => Some(icons::CALENDAR_MONTH_OUTLINE),
        "road" => Some(icons::ROAD),
        "vector-difference-ba" => Some(icons::VECTOR_DIFFERENCE_BA),
        "currency-twd" => Some(icons::CURRENCY_TWD),
        "select-arrow-down" => Some(icons::SELECT_ARROW_DOWN),
        "spider-web" => Some(icons::SPIDER_WEB),
        "mouse-off" => Some(icons::MOUSE_OFF),
        "application-brackets-outline" => Some(icons::APPLICATION_BRACKETS_OUTLINE),
        "battery-alert-bluetooth" => Some(icons::BATTERY_ALERT_BLUETOOTH),
        "cog-clockwise" => Some(icons::COG_CLOCKWISE),
        "smoking-pipe-off" => Some(icons::SMOKING_PIPE_OFF),
        "store-24-hour" => Some(icons::STORE_24_HOUR),
        "remote-tv" => Some(icons::REMOTE_TV),
        "car-convertible" => Some(icons::CAR_CONVERTIBLE),
        "window-shutter-alert" => Some(icons::WINDOW_SHUTTER_ALERT),
        "cookie-cog-outline" => Some(icons::COOKIE_COG_OUTLINE),
        "plus-network" => Some(icons::PLUS_NETWORK),
        "subdirectory-arrow-left" => Some(icons::SUBDIRECTORY_ARROW_LEFT),
        "augmented-reality" => Some(icons::AUGMENTED_REALITY),
        "image-check-outline" => Some(icons::IMAGE_CHECK_OUTLINE),
        "emoticon-devil" => Some(icons::EMOTICON_DEVIL),
        "arrow-up-thin" => Some(icons::ARROW_UP_THIN),
        "phone-forward-outline" => Some(icons::PHONE_FORWARD_OUTLINE),
        "campfire" => Some(icons::CAMPFIRE),
        "layers-minus" => Some(icons::LAYERS_MINUS),
        "ticket-percent-outline" => Some(icons::TICKET_PERCENT_OUTLINE),
        "numeric-4-circle" => Some(icons::NUMERIC_4_CIRCLE),
        "pliers" => Some(icons::PLIERS),
        "exclamation-thick" => Some(icons::EXCLAMATION_THICK),
        "publish" => Some(icons::PUBLISH),
        "flag" => Some(icons::FLAG),
        "weather-moonset" => Some(icons::WEATHER_MOONSET),
        "power-plug-off-outline" => Some(icons::POWER_PLUG_OFF_OUTLINE),
        "pine-tree-variant" => Some(icons::PINE_TREE_VARIANT),
        "crop-square" => Some(icons::CROP_SQUARE),
        "account-cancel-outline" => Some(icons::ACCOUNT_CANCEL_OUTLINE),
        "cube-send" => Some(icons::CUBE_SEND),
        "lamps-outline" => Some(icons::LAMPS_OUTLINE),
        "gate-arrow-left" => Some(icons::GATE_ARROW_LEFT),
        "code-array" => Some(icons::CODE_ARRAY),
        #[allow(deprecated)]
        "microsoft-access" => {
            #[cfg(feature = "pyo3")]
            {
                PyDeprecationWarning::new_err("The icon 'microsoft-access' is deprecated.")
                    .print(py);
            }
            Some(icons::MICROSOFT_ACCESS)
        }
        "translate" => Some(icons::TRANSLATE),
        "shape-oval-plus" => Some(icons::SHAPE_OVAL_PLUS),
        "zip-box" => Some(icons::ZIP_BOX),
        "router-wireless-off" => Some(icons::ROUTER_WIRELESS_OFF),
        "checkbox-multiple-blank" => Some(icons::CHECKBOX_MULTIPLE_BLANK),
        "key-chain" => Some(icons::KEY_CHAIN),
        "ice-cream-off" => Some(icons::ICE_CREAM_OFF),
        "thermometer-minus" => Some(icons::THERMOMETER_MINUS),
        "shield-home-outline" => Some(icons::SHIELD_HOME_OUTLINE),
        "fire-extinguisher" => Some(icons::FIRE_EXTINGUISHER),
        "lamps" => Some(icons::LAMPS),
        "vector-intersection" => Some(icons::VECTOR_INTERSECTION),
        "book-check-outline" => Some(icons::BOOK_CHECK_OUTLINE),
        "tally-mark-2" => Some(icons::TALLY_MARK_2),
        "delete-off-outline" => Some(icons::DELETE_OFF_OUTLINE),
        "gamepad-circle-up" => Some(icons::GAMEPAD_CIRCLE_UP),
        "atm" => Some(icons::ATM),
        "lock-open-minus" => Some(icons::LOCK_OPEN_MINUS),
        #[allow(deprecated)]
        "microsoft-xbox-controller-battery-medium" => {
            #[cfg(feature = "pyo3")]
            {
                PyDeprecationWarning::new_err(
                    "The icon 'microsoft-xbox-controller-battery-medium' is deprecated.",
                )
                .print(py);
            }
            Some(icons::MICROSOFT_XBOX_CONTROLLER_BATTERY_MEDIUM)
        }
        "rhombus-outline" => Some(icons::RHOMBUS_OUTLINE),
        #[allow(deprecated)]
        "bulma" => {
            #[cfg(feature = "pyo3")]
            {
                PyDeprecationWarning::new_err("The icon 'bulma' is deprecated.").print(py);
            }
            Some(icons::BULMA)
        }
        "email-alert" => Some(icons::EMAIL_ALERT),
        "bell-plus-outline" => Some(icons::BELL_PLUS_OUTLINE),
        "infinity" => Some(icons::INFINITY),
        "human-non-binary" => Some(icons::HUMAN_NON_BINARY),
        "forum-plus-outline" => Some(icons::FORUM_PLUS_OUTLINE),
        "propane-tank" => Some(icons::PROPANE_TANK),
        "weather-cloudy-arrow-right" => Some(icons::WEATHER_CLOUDY_ARROW_RIGHT),
        "notebook-remove-outline" => Some(icons::NOTEBOOK_REMOVE_OUTLINE),
        "upload" => Some(icons::UPLOAD),
        "numeric-1-circle-outline" => Some(icons::NUMERIC_1_CIRCLE_OUTLINE),
        "moon-waxing-crescent" => Some(icons::MOON_WAXING_CRESCENT),
        "audio-input-rca" => Some(icons::AUDIO_INPUT_RCA),
        "gamepad-round" => Some(icons::GAMEPAD_ROUND),
        "handcuffs" => Some(icons::HANDCUFFS),
        "camera-retake" => Some(icons::CAMERA_RETAKE),
        "power-socket-de" => Some(icons::POWER_SOCKET_DE),
        "archive-marker-outline" => Some(icons::ARCHIVE_MARKER_OUTLINE),
        "vector-ellipse" => Some(icons::VECTOR_ELLIPSE),
        "arrow-left-drop-circle-outline" => Some(icons::ARROW_LEFT_DROP_CIRCLE_OUTLINE),
        "food-outline" => Some(icons::FOOD_OUTLINE),
        "reply-all-outline" => Some(icons::REPLY_ALL_OUTLINE),
        "account-child" => Some(icons::ACCOUNT_CHILD),
        "lightbulb-cfl-spiral" => Some(icons::LIGHTBULB_CFL_SPIRAL),
        "spider-outline" => Some(icons::SPIDER_OUTLINE),
        "unicorn" => Some(icons::UNICORN),
        "file-import" => Some(icons::FILE_IMPORT),
        "fuse-off" => Some(icons::FUSE_OFF),
        "toy-brick-remove-outline" => Some(icons::TOY_BRICK_REMOVE_OUTLINE),
        "cart-arrow-down" => Some(icons::CART_ARROW_DOWN),
        "numeric-2-box-multiple-outline" => Some(icons::NUMERIC_2_BOX_MULTIPLE_OUTLINE),
        "transmission-tower-import" => Some(icons::TRANSMISSION_TOWER_IMPORT),
        #[allow(deprecated)]
        "font-awesome" => {
            #[cfg(feature = "pyo3")]
            {
                PyDeprecationWarning::new_err("The icon 'font-awesome' is deprecated.").print(py);
            }
            Some(icons::FONT_AWESOME)
        }
        "invoice-send-outline" => Some(icons::INVOICE_SEND_OUTLINE),
        "sticker-alert" => Some(icons::STICKER_ALERT),
        "truck-off-road-off" => Some(icons::TRUCK_OFF_ROAD_OFF),
        "printer-pos-edit-outline" => Some(icons::PRINTER_POS_EDIT_OUTLINE),
        "palm-tree" => Some(icons::PALM_TREE),
        "clipboard-text-play" => Some(icons::CLIPBOARD_TEXT_PLAY),
        "priority-low" => Some(icons::PRIORITY_LOW),
        "transfer-right" => Some(icons::TRANSFER_RIGHT),
        "weight" => Some(icons::WEIGHT),
        "printer-pos-stop-outline" => Some(icons::PRINTER_POS_STOP_OUTLINE),
        "newspaper-minus" => Some(icons::NEWSPAPER_MINUS),
        "abugida-thai" => Some(icons::ABUGIDA_THAI),
        "regex" => Some(icons::REGEX),
        "bike-pedal-mountain" => Some(icons::BIKE_PEDAL_MOUNTAIN),
        "source-branch" => Some(icons::SOURCE_BRANCH),
        "send-variant-outline" => Some(icons::SEND_VARIANT_OUTLINE),
        _ => None,
    }
}
