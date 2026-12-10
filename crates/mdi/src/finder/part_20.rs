// This file was generated. DO NOT EDIT.
use crate::{Icon, icons};

#[cfg(feature = "pyo3")]
use pyo3::exceptions::PyDeprecationWarning;

#[cfg(feature = "pyo3")]
use pyo3::prelude::*;

pub(super) fn find_part_20(#[cfg(feature = "pyo3")] py: Python, slug: &str) -> Option<Icon> {
    match slug {
        "receipt-text-minus" => Some(icons::RECEIPT_TEXT_MINUS),
        "alphabet-cyrillic" => Some(icons::ALPHABET_CYRILLIC),
        "basket-fill" => Some(icons::BASKET_FILL),
        "heart-half-full" => Some(icons::HEART_HALF_FULL),
        "chart-bar-stacked" => Some(icons::CHART_BAR_STACKED),
        #[allow(deprecated)]
        "nintendo-switch" => {
            #[cfg(feature = "pyo3")]
            {
                PyDeprecationWarning::new_err("The icon 'nintendo-switch' is deprecated.")
                    .print(py);
            }
            Some(icons::NINTENDO_SWITCH)
        }
        "bank-check" => Some(icons::BANK_CHECK),
        "gesture-two-double-tap" => Some(icons::GESTURE_TWO_DOUBLE_TAP),
        "numeric-6-box" => Some(icons::NUMERIC_6_BOX),
        "square-outline" => Some(icons::SQUARE_OUTLINE),
        "mosque-outline" => Some(icons::MOSQUE_OUTLINE),
        "numeric-2-box" => Some(icons::NUMERIC_2_BOX),
        "bell-off-outline" => Some(icons::BELL_OFF_OUTLINE),
        "food-fork-drink" => Some(icons::FOOD_FORK_DRINK),
        "mixed-reality" => Some(icons::MIXED_REALITY),
        "account-multiple-remove" => Some(icons::ACCOUNT_MULTIPLE_REMOVE),
        "hospital-building" => Some(icons::HOSPITAL_BUILDING),
        "paragliding" => Some(icons::PARAGLIDING),
        "high-definition" => Some(icons::HIGH_DEFINITION),
        "slash-forward-box" => Some(icons::SLASH_FORWARD_BOX),
        "ray-start-vertex-end" => Some(icons::RAY_START_VERTEX_END),
        "tablet-cellphone" => Some(icons::TABLET_CELLPHONE),
        "format-line-style" => Some(icons::FORMAT_LINE_STYLE),
        "table-row" => Some(icons::TABLE_ROW),
        "coffee-to-go-outline" => Some(icons::COFFEE_TO_GO_OUTLINE),
        "draw-pen" => Some(icons::DRAW_PEN),
        "brightness-auto" => Some(icons::BRIGHTNESS_AUTO),
        "pause-octagon-outline" => Some(icons::PAUSE_OCTAGON_OUTLINE),
        "coat-rack" => Some(icons::COAT_RACK),
        "file-document-plus-outline" => Some(icons::FILE_DOCUMENT_PLUS_OUTLINE),
        "details" => Some(icons::DETAILS),
        "video-off" => Some(icons::VIDEO_OFF),
        "human-baby-changing-table" => Some(icons::HUMAN_BABY_CHANGING_TABLE),
        "gamepad-outline" => Some(icons::GAMEPAD_OUTLINE),
        "webcam-off" => Some(icons::WEBCAM_OFF),
        "note-edit" => Some(icons::NOTE_EDIT),
        "projector-screen-off" => Some(icons::PROJECTOR_SCREEN_OFF),
        "arrow-right-bottom" => Some(icons::ARROW_RIGHT_BOTTOM),
        "golf" => Some(icons::GOLF),
        "creation-outline" => Some(icons::CREATION_OUTLINE),
        "lectern" => Some(icons::LECTERN),
        "seed-outline" => Some(icons::SEED_OUTLINE),
        "upload-outline" => Some(icons::UPLOAD_OUTLINE),
        "minidisc" => Some(icons::MINIDISC),
        "flask-minus" => Some(icons::FLASK_MINUS),
        "shape-square-rounded-plus" => Some(icons::SHAPE_SQUARE_ROUNDED_PLUS),
        "home-battery" => Some(icons::HOME_BATTERY),
        "phone-missed-outline" => Some(icons::PHONE_MISSED_OUTLINE),
        "incognito-circle-off" => Some(icons::INCOGNITO_CIRCLE_OFF),
        "human-male-girl" => Some(icons::HUMAN_MALE_GIRL),
        "vector-difference" => Some(icons::VECTOR_DIFFERENCE),
        "robot-vacuum" => Some(icons::ROBOT_VACUUM),
        "access-point-minus" => Some(icons::ACCESS_POINT_MINUS),
        "pail-minus-outline" => Some(icons::PAIL_MINUS_OUTLINE),
        "solar-panel-large" => Some(icons::SOLAR_PANEL_LARGE),
        "motion-sensor-off" => Some(icons::MOTION_SENSOR_OFF),
        "web-remove" => Some(icons::WEB_REMOVE),
        "filter-variant" => Some(icons::FILTER_VARIANT),
        #[allow(deprecated)]
        "umbraco" => {
            #[cfg(feature = "pyo3")]
            {
                PyDeprecationWarning::new_err("The icon 'umbraco' is deprecated.").print(py);
            }
            Some(icons::UMBRACO)
        }
        "human-male-board-poll" => Some(icons::HUMAN_MALE_BOARD_POLL),
        #[allow(deprecated)]
        "ubisoft" => {
            #[cfg(feature = "pyo3")]
            {
                PyDeprecationWarning::new_err("The icon 'ubisoft' is deprecated.").print(py);
            }
            Some(icons::UBISOFT)
        }
        "wrench" => Some(icons::WRENCH),
        "thermometer-water" => Some(icons::THERMOMETER_WATER),
        "snowflake-thermometer" => Some(icons::SNOWFLAKE_THERMOMETER),
        "scent" => Some(icons::SCENT),
        "polaroid" => Some(icons::POLAROID),
        "numeric-5-box-outline" => Some(icons::NUMERIC_5_BOX_OUTLINE),
        "bell-circle" => Some(icons::BELL_CIRCLE),
        "phone-check-outline" => Some(icons::PHONE_CHECK_OUTLINE),
        "roman-numeral-5" => Some(icons::ROMAN_NUMERAL_5),
        "alpha-b-box" => Some(icons::ALPHA_B_BOX),
        "cog-outline" => Some(icons::COG_OUTLINE),
        "package-variant-plus" => Some(icons::PACKAGE_VARIANT_PLUS),
        "mouse-scroll-wheel" => Some(icons::MOUSE_SCROLL_WHEEL),
        "charity" => Some(icons::CHARITY),
        "printer-pos-sync" => Some(icons::PRINTER_POS_SYNC),
        "map-marker-question" => Some(icons::MAP_MARKER_QUESTION),
        "text-account" => Some(icons::TEXT_ACCOUNT),
        "toggle-switch" => Some(icons::TOGGLE_SWITCH),
        "label-variant-outline" => Some(icons::LABEL_VARIANT_OUTLINE),
        "numeric-8" => Some(icons::NUMERIC_8),
        "video-4k-box" => Some(icons::VIDEO_4K_BOX),
        "battery-20" => Some(icons::BATTERY_20),
        "delete-sweep-outline" => Some(icons::DELETE_SWEEP_OUTLINE),
        "music-off" => Some(icons::MUSIC_OFF),
        "snowboard" => Some(icons::SNOWBOARD),
        "storefront-remove-outline" => Some(icons::STOREFRONT_REMOVE_OUTLINE),
        "calendar-lock-open" => Some(icons::CALENDAR_LOCK_OPEN),
        "ip-outline" => Some(icons::IP_OUTLINE),
        "widgets" => Some(icons::WIDGETS),
        "code-greater-than-or-equal" => Some(icons::CODE_GREATER_THAN_OR_EQUAL),
        "image-filter-drama-outline" => Some(icons::IMAGE_FILTER_DRAMA_OUTLINE),
        "emoticon-cry" => Some(icons::EMOTICON_CRY),
        "chair-rolling" => Some(icons::CHAIR_ROLLING),
        "air-purifier-off" => Some(icons::AIR_PURIFIER_OFF),
        "flask-plus-outline" => Some(icons::FLASK_PLUS_OUTLINE),
        "shield-sword" => Some(icons::SHIELD_SWORD),
        "power-plug" => Some(icons::POWER_PLUG),
        "image-filter-center-focus-strong" => Some(icons::IMAGE_FILTER_CENTER_FOCUS_STRONG),
        "fan-minus" => Some(icons::FAN_MINUS),
        "database-alert" => Some(icons::DATABASE_ALERT),
        "engine-off" => Some(icons::ENGINE_OFF),
        "car-seat-heater" => Some(icons::CAR_SEAT_HEATER),
        "elevator-passenger" => Some(icons::ELEVATOR_PASSENGER),
        "desk-lamp-off" => Some(icons::DESK_LAMP_OFF),
        "keyboard-f3" => Some(icons::KEYBOARD_F3),
        "biathlon" => Some(icons::BIATHLON),
        "chart-ppf" => Some(icons::CHART_PPF),
        "train-car-gondola" => Some(icons::TRAIN_CAR_GONDOLA),
        "tie" => Some(icons::TIE),
        "format-line-weight" => Some(icons::FORMAT_LINE_WEIGHT),
        "plus-box-multiple" => Some(icons::PLUS_BOX_MULTIPLE),
        "chart-areaspline" => Some(icons::CHART_AREASPLINE),
        "credit-card-check-outline" => Some(icons::CREDIT_CARD_CHECK_OUTLINE),
        "shield-cross" => Some(icons::SHIELD_CROSS),
        "human-male-height" => Some(icons::HUMAN_MALE_HEIGHT),
        "content-duplicate" => Some(icons::CONTENT_DUPLICATE),
        "briefcase-edit" => Some(icons::BRIEFCASE_EDIT),
        "book-lock-open-outline" => Some(icons::BOOK_LOCK_OPEN_OUTLINE),
        "satellite" => Some(icons::SATELLITE),
        "cart-off" => Some(icons::CART_OFF),
        "alpha-a-box" => Some(icons::ALPHA_A_BOX),
        "record-circle-outline" => Some(icons::RECORD_CIRCLE_OUTLINE),
        "star-settings-outline" => Some(icons::STAR_SETTINGS_OUTLINE),
        "calendar-today" => Some(icons::CALENDAR_TODAY),
        "numeric-10" => Some(icons::NUMERIC_10),
        "star-half" => Some(icons::STAR_HALF),
        "locker" => Some(icons::LOCKER),
        "hexagon-slice-4" => Some(icons::HEXAGON_SLICE_4),
        "cube-unfolded" => Some(icons::CUBE_UNFOLDED),
        "cursor-default-gesture" => Some(icons::CURSOR_DEFAULT_GESTURE),
        "clock-outline" => Some(icons::CLOCK_OUTLINE),
        "paper-cut-vertical" => Some(icons::PAPER_CUT_VERTICAL),
        "fast-forward-5" => Some(icons::FAST_FORWARD_5),
        "signal-cellular-3" => Some(icons::SIGNAL_CELLULAR_3),
        "eraser-variant" => Some(icons::ERASER_VARIANT),
        "table-network" => Some(icons::TABLE_NETWORK),
        "bird" => Some(icons::BIRD),
        "playlist-play" => Some(icons::PLAYLIST_PLAY),
        #[allow(deprecated)]
        "google-circles-extended" => {
            #[cfg(feature = "pyo3")]
            {
                PyDeprecationWarning::new_err("The icon 'google-circles-extended' is deprecated.")
                    .print(py);
            }
            Some(icons::GOOGLE_CIRCLES_EXTENDED)
        }
        "credit-card-minus" => Some(icons::CREDIT_CARD_MINUS),
        "credit-card-clock-outline" => Some(icons::CREDIT_CARD_CLOCK_OUTLINE),
        "sofa-single" => Some(icons::SOFA_SINGLE),
        "toy-brick-search" => Some(icons::TOY_BRICK_SEARCH),
        "arrow-right-bold-box" => Some(icons::ARROW_RIGHT_BOLD_BOX),
        "pine-tree-variant-outline" => Some(icons::PINE_TREE_VARIANT_OUTLINE),
        "file-image-remove-outline" => Some(icons::FILE_IMAGE_REMOVE_OUTLINE),
        "arrow-up-right-bold" => Some(icons::ARROW_UP_RIGHT_BOLD),
        "view-grid-outline" => Some(icons::VIEW_GRID_OUTLINE),
        "license" => Some(icons::LICENSE),
        "download-multiple-outline" => Some(icons::DOWNLOAD_MULTIPLE_OUTLINE),
        "alpha-g-circle" => Some(icons::ALPHA_G_CIRCLE),
        "credit-card-edit" => Some(icons::CREDIT_CARD_EDIT),
        "share-variant" => Some(icons::SHARE_VARIANT),
        "book-minus" => Some(icons::BOOK_MINUS),
        "slot-machine" => Some(icons::SLOT_MACHINE),
        "shield-home" => Some(icons::SHIELD_HOME),
        "head-heart" => Some(icons::HEAD_HEART),
        "phone-incoming-outgoing-outline" => Some(icons::PHONE_INCOMING_OUTGOING_OUTLINE),
        "diamond-stone" => Some(icons::DIAMOND_STONE),
        "content-save-cog-outline" => Some(icons::CONTENT_SAVE_COG_OUTLINE),
        #[allow(deprecated)]
        "google-earth" => {
            #[cfg(feature = "pyo3")]
            {
                PyDeprecationWarning::new_err("The icon 'google-earth' is deprecated.").print(py);
            }
            Some(icons::GOOGLE_EARTH)
        }
        #[allow(deprecated)]
        "bootstrap" => {
            #[cfg(feature = "pyo3")]
            {
                PyDeprecationWarning::new_err("The icon 'bootstrap' is deprecated.").print(py);
            }
            Some(icons::BOOTSTRAP)
        }
        "cart-variant" => Some(icons::CART_VARIANT),
        #[allow(deprecated)]
        "language-csharp" => {
            #[cfg(feature = "pyo3")]
            {
                PyDeprecationWarning::new_err("The icon 'language-csharp' is deprecated.")
                    .print(py);
            }
            Some(icons::LANGUAGE_CSHARP)
        }
        "cookie-remove" => Some(icons::COOKIE_REMOVE),
        "gas-station-outline" => Some(icons::GAS_STATION_OUTLINE),
        "battery-remove" => Some(icons::BATTERY_REMOVE),
        "signal-4g" => Some(icons::SIGNAL_4G),
        "human-handsdown" => Some(icons::HUMAN_HANDSDOWN),
        "table-arrow-right" => Some(icons::TABLE_ARROW_RIGHT),
        "medal" => Some(icons::MEDAL),
        "comment-account" => Some(icons::COMMENT_ACCOUNT),
        "angle-acute" => Some(icons::ANGLE_ACUTE),
        "plus-circle-multiple-outline" => Some(icons::PLUS_CIRCLE_MULTIPLE_OUTLINE),
        "nutrition" => Some(icons::NUTRITION),
        "contrast-box" => Some(icons::CONTRAST_BOX),
        "triangle-small-up" => Some(icons::TRIANGLE_SMALL_UP),
        "blender-outline" => Some(icons::BLENDER_OUTLINE),
        "video-vintage" => Some(icons::VIDEO_VINTAGE),
        "reorder-horizontal" => Some(icons::REORDER_HORIZONTAL),
        "robot-mower-outline" => Some(icons::ROBOT_MOWER_OUTLINE),
        "tag-heart" => Some(icons::TAG_HEART),
        "eye-circle-outline" => Some(icons::EYE_CIRCLE_OUTLINE),
        "fridge-top" => Some(icons::FRIDGE_TOP),
        "dishwasher-alert" => Some(icons::DISHWASHER_ALERT),
        "image-off-outline" => Some(icons::IMAGE_OFF_OUTLINE),
        "card-account-details-star-outline" => Some(icons::CARD_ACCOUNT_DETAILS_STAR_OUTLINE),
        "account-group-outline" => Some(icons::ACCOUNT_GROUP_OUTLINE),
        "format-font-size-increase" => Some(icons::FORMAT_FONT_SIZE_INCREASE),
        "relation-many-to-one" => Some(icons::RELATION_MANY_TO_ONE),
        "alpha-o" => Some(icons::ALPHA_O),
        "web-sync" => Some(icons::WEB_SYNC),
        "alarm-light-off-outline" => Some(icons::ALARM_LIGHT_OFF_OUTLINE),
        "arrow-right-drop-circle-outline" => Some(icons::ARROW_RIGHT_DROP_CIRCLE_OUTLINE),
        "file-document-outline" => Some(icons::FILE_DOCUMENT_OUTLINE),
        "table-row-plus-before" => Some(icons::TABLE_ROW_PLUS_BEFORE),
        "store-outline" => Some(icons::STORE_OUTLINE),
        "store-alert" => Some(icons::STORE_ALERT),
        "server-remove" => Some(icons::SERVER_REMOVE),
        _ => None,
    }
}
