// This file was generated. DO NOT EDIT.
use crate::{Icon, icons};

#[cfg(feature = "pyo3")]
use pyo3::exceptions::PyDeprecationWarning;

#[cfg(feature = "pyo3")]
use pyo3::prelude::*;

pub(super) fn find_part_14(#[cfg(feature = "pyo3")] py: Python, slug: &str) -> Option<Icon> {
    match slug {
        "alpha-o-circle-outline" => Some(icons::ALPHA_O_CIRCLE_OUTLINE),
        "cookie-clock-outline" => Some(icons::COOKIE_CLOCK_OUTLINE),
        #[allow(deprecated)]
        "laravel" => {
            #[cfg(feature = "pyo3")]
            {
                PyDeprecationWarning::new_err("The icon 'laravel' is deprecated.").print(py);
            }
            Some(icons::LARAVEL)
        }
        "subway" => Some(icons::SUBWAY),
        "gauge-empty" => Some(icons::GAUGE_EMPTY),
        "cosine-wave" => Some(icons::COSINE_WAVE),
        "chat-sleep" => Some(icons::CHAT_SLEEP),
        "cards-playing-spade-multiple-outline" => Some(icons::CARDS_PLAYING_SPADE_MULTIPLE_OUTLINE),
        "signature-text" => Some(icons::SIGNATURE_TEXT),
        "charity-search" => Some(icons::CHARITY_SEARCH),
        "view-parallel" => Some(icons::VIEW_PARALLEL),
        "pail-plus-outline" => Some(icons::PAIL_PLUS_OUTLINE),
        "printer-pos-cog-outline" => Some(icons::PRINTER_POS_COG_OUTLINE),
        "passport-minus" => Some(icons::PASSPORT_MINUS),
        "boom-gate-up" => Some(icons::BOOM_GATE_UP),
        "fruit-pineapple" => Some(icons::FRUIT_PINEAPPLE),
        "bell" => Some(icons::BELL),
        "printer-pos-alert" => Some(icons::PRINTER_POS_ALERT),
        #[allow(deprecated)]
        "language-r" => {
            #[cfg(feature = "pyo3")]
            {
                PyDeprecationWarning::new_err("The icon 'language-r' is deprecated.").print(py);
            }
            Some(icons::LANGUAGE_R)
        }
        "book-off" => Some(icons::BOOK_OFF),
        "file-multiple" => Some(icons::FILE_MULTIPLE),
        "file-phone" => Some(icons::FILE_PHONE),
        "store-plus-outline" => Some(icons::STORE_PLUS_OUTLINE),
        "tooltip-plus" => Some(icons::TOOLTIP_PLUS),
        "car" => Some(icons::CAR),
        #[allow(deprecated)]
        "vuetify" => {
            #[cfg(feature = "pyo3")]
            {
                PyDeprecationWarning::new_err("The icon 'vuetify' is deprecated.").print(py);
            }
            Some(icons::VUETIFY)
        }
        #[allow(deprecated)]
        "gentoo" => {
            #[cfg(feature = "pyo3")]
            {
                PyDeprecationWarning::new_err("The icon 'gentoo' is deprecated.").print(py);
            }
            Some(icons::GENTOO)
        }
        "credit-card-plus" => Some(icons::CREDIT_CARD_PLUS),
        "calendar-minus-outline" => Some(icons::CALENDAR_MINUS_OUTLINE),
        "midi-port" => Some(icons::MIDI_PORT),
        "hazard-lights" => Some(icons::HAZARD_LIGHTS),
        "credit-card-marker" => Some(icons::CREDIT_CARD_MARKER),
        "bug-pause-outline" => Some(icons::BUG_PAUSE_OUTLINE),
        "account-switch" => Some(icons::ACCOUNT_SWITCH),
        "file-swap-outline" => Some(icons::FILE_SWAP_OUTLINE),
        "pencil-minus-outline" => Some(icons::PENCIL_MINUS_OUTLINE),
        #[allow(deprecated)]
        "microsoft-windows" => {
            #[cfg(feature = "pyo3")]
            {
                PyDeprecationWarning::new_err("The icon 'microsoft-windows' is deprecated.")
                    .print(py);
            }
            Some(icons::MICROSOFT_WINDOWS)
        }
        "mouse-outline" => Some(icons::MOUSE_OUTLINE),
        "vector-point-select" => Some(icons::VECTOR_POINT_SELECT),
        "tangram" => Some(icons::TANGRAM),
        "alarm-note" => Some(icons::ALARM_NOTE),
        "folder-upload-outline" => Some(icons::FOLDER_UPLOAD_OUTLINE),
        "table-minus" => Some(icons::TABLE_MINUS),
        "head-sync" => Some(icons::HEAD_SYNC),
        "check-network" => Some(icons::CHECK_NETWORK),
        "selection-remove" => Some(icons::SELECTION_REMOVE),
        "view-agenda-outline" => Some(icons::VIEW_AGENDA_OUTLINE),
        "database-lock" => Some(icons::DATABASE_LOCK),
        "minus-thick" => Some(icons::MINUS_THICK),
        "checkbox-multiple-blank-circle-outline" => {
            Some(icons::CHECKBOX_MULTIPLE_BLANK_CIRCLE_OUTLINE)
        }
        "pyramid-off" => Some(icons::PYRAMID_OFF),
        "printer-pos-play" => Some(icons::PRINTER_POS_PLAY),
        "battery-arrow-up-outline" => Some(icons::BATTERY_ARROW_UP_OUTLINE),
        "truck-remove" => Some(icons::TRUCK_REMOVE),
        "space-invaders" => Some(icons::SPACE_INVADERS),
        "more" => Some(icons::MORE),
        #[allow(deprecated)]
        "microsoft-xbox-controller-battery-charging" => {
            #[cfg(feature = "pyo3")]
            {
                PyDeprecationWarning::new_err(
                    "The icon 'microsoft-xbox-controller-battery-charging' is deprecated.",
                )
                .print(py);
            }
            Some(icons::MICROSOFT_XBOX_CONTROLLER_BATTERY_CHARGING)
        }
        "clipboard-remove-outline" => Some(icons::CLIPBOARD_REMOVE_OUTLINE),
        "piano-off" => Some(icons::PIANO_OFF),
        "menu-close" => Some(icons::MENU_CLOSE),
        "credit-card-settings-outline" => Some(icons::CREDIT_CARD_SETTINGS_OUTLINE),
        "network-strength-off" => Some(icons::NETWORK_STRENGTH_OFF),
        #[allow(deprecated)]
        "jsfiddle" => {
            #[cfg(feature = "pyo3")]
            {
                PyDeprecationWarning::new_err("The icon 'jsfiddle' is deprecated.").print(py);
            }
            Some(icons::JSFIDDLE)
        }
        "block-helper" => Some(icons::BLOCK_HELPER),
        "arrow-top-left-thick" => Some(icons::ARROW_TOP_LEFT_THICK),
        "timer-refresh" => Some(icons::TIMER_REFRESH),
        "cloud-check-variant-outline" => Some(icons::CLOUD_CHECK_VARIANT_OUTLINE),
        "gate-nor" => Some(icons::GATE_NOR),
        "moped-electric-outline" => Some(icons::MOPED_ELECTRIC_OUTLINE),
        "human-female-boy" => Some(icons::HUMAN_FEMALE_BOY),
        "wifi-strength-4-lock" => Some(icons::WIFI_STRENGTH_4_LOCK),
        "account-box-outline" => Some(icons::ACCOUNT_BOX_OUTLINE),
        "arrow-up-box" => Some(icons::ARROW_UP_BOX),
        "tram" => Some(icons::TRAM),
        "cellphone-link-off" => Some(icons::CELLPHONE_LINK_OFF),
        "pentagram" => Some(icons::PENTAGRAM),
        "bank-transfer-out" => Some(icons::BANK_TRANSFER_OUT),
        "sort-bool-ascending-variant" => Some(icons::SORT_BOOL_ASCENDING_VARIANT),
        "beaker-alert" => Some(icons::BEAKER_ALERT),
        "shopping-outline" => Some(icons::SHOPPING_OUTLINE),
        "clipboard-multiple-outline" => Some(icons::CLIPBOARD_MULTIPLE_OUTLINE),
        "format-page-break" => Some(icons::FORMAT_PAGE_BREAK),
        "earth-arrow-left" => Some(icons::EARTH_ARROW_LEFT),
        "robot-confused" => Some(icons::ROBOT_CONFUSED),
        "clipboard-list" => Some(icons::CLIPBOARD_LIST),
        "microphone-question" => Some(icons::MICROPHONE_QUESTION),
        "content-save-alert-outline" => Some(icons::CONTENT_SAVE_ALERT_OUTLINE),
        "pen-minus" => Some(icons::PEN_MINUS),
        "filter-variant-minus" => Some(icons::FILTER_VARIANT_MINUS),
        "axis-y-rotate-counterclockwise" => Some(icons::AXIS_Y_ROTATE_COUNTERCLOCKWISE),
        "string-lights" => Some(icons::STRING_LIGHTS),
        "bag-suitcase-off" => Some(icons::BAG_SUITCASE_OFF),
        "laser-pointer" => Some(icons::LASER_POINTER),
        "crop-rotate" => Some(icons::CROP_ROTATE),
        "cogs" => Some(icons::COGS),
        "light-recessed" => Some(icons::LIGHT_RECESSED),
        "liquor" => Some(icons::LIQUOR),
        "loupe" => Some(icons::LOUPE),
        "calendar-multiselect-outline" => Some(icons::CALENDAR_MULTISELECT_OUTLINE),
        "alpha-c" => Some(icons::ALPHA_C),
        "arrow-left-top-bold" => Some(icons::ARROW_LEFT_TOP_BOLD),
        "video-3d" => Some(icons::VIDEO_3D),
        "fan-alert" => Some(icons::FAN_ALERT),
        "bell-outline" => Some(icons::BELL_OUTLINE),
        "reflect-vertical" => Some(icons::REFLECT_VERTICAL),
        "keyboard" => Some(icons::KEYBOARD),
        "border-all-variant" => Some(icons::BORDER_ALL_VARIANT),
        "greater-than-or-equal" => Some(icons::GREATER_THAN_OR_EQUAL),
        "standard-definition" => Some(icons::STANDARD_DEFINITION),
        "monitor-speaker-off" => Some(icons::MONITOR_SPEAKER_OFF),
        "tune-variant" => Some(icons::TUNE_VARIANT),
        "treasure-chest-outline" => Some(icons::TREASURE_CHEST_OUTLINE),
        "aspect-ratio" => Some(icons::ASPECT_RATIO),
        "light-flood-up" => Some(icons::LIGHT_FLOOD_UP),
        "key" => Some(icons::KEY),
        "rotate-3d" => Some(icons::ROTATE_3D),
        "book-refresh" => Some(icons::BOOK_REFRESH),
        #[allow(deprecated)]
        "gatsby" => {
            #[cfg(feature = "pyo3")]
            {
                PyDeprecationWarning::new_err("The icon 'gatsby' is deprecated.").print(py);
            }
            Some(icons::GATSBY)
        }
        "emoticon-sick-outline" => Some(icons::EMOTICON_SICK_OUTLINE),
        "star-cog-outline" => Some(icons::STAR_COG_OUTLINE),
        "order-bool-ascending-variant" => Some(icons::ORDER_BOOL_ASCENDING_VARIANT),
        #[allow(deprecated)]
        "semantic-web" => {
            #[cfg(feature = "pyo3")]
            {
                PyDeprecationWarning::new_err("The icon 'semantic-web' is deprecated.").print(py);
            }
            Some(icons::SEMANTIC_WEB)
        }
        "sort-numeric-variant" => Some(icons::SORT_NUMERIC_VARIANT),
        "image-sync-outline" => Some(icons::IMAGE_SYNC_OUTLINE),
        "ray-start-end" => Some(icons::RAY_START_END),
        "invoice-text-arrow-right" => Some(icons::INVOICE_TEXT_ARROW_RIGHT),
        "landslide-outline" => Some(icons::LANDSLIDE_OUTLINE),
        "battery-charging-50" => Some(icons::BATTERY_CHARGING_50),
        "motorbike-off" => Some(icons::MOTORBIKE_OFF),
        "flag-minus" => Some(icons::FLAG_MINUS),
        "share-off" => Some(icons::SHARE_OFF),
        "lan-connect" => Some(icons::LAN_CONNECT),
        "code-block-brackets" => Some(icons::CODE_BLOCK_BRACKETS),
        "lightbulb-on-50" => Some(icons::LIGHTBULB_ON_50),
        "circle-medium" => Some(icons::CIRCLE_MEDIUM),
        "crosshairs" => Some(icons::CROSSHAIRS),
        "database-minus" => Some(icons::DATABASE_MINUS),
        "qrcode-scan" => Some(icons::QRCODE_SCAN),
        "fridge-bottom" => Some(icons::FRIDGE_BOTTOM),
        "pause" => Some(icons::PAUSE),
        "shield-crown" => Some(icons::SHIELD_CROWN),
        "squeegee" => Some(icons::SQUEEGEE),
        "file-download" => Some(icons::FILE_DOWNLOAD),
        "candy" => Some(icons::CANDY),
        "view-dashboard" => Some(icons::VIEW_DASHBOARD),
        "cellphone-nfc-off" => Some(icons::CELLPHONE_NFC_OFF),
        "map-marker-right-outline" => Some(icons::MAP_MARKER_RIGHT_OUTLINE),
        "handball" => Some(icons::HANDBALL),
        "chevron-down-box-outline" => Some(icons::CHEVRON_DOWN_BOX_OUTLINE),
        "trash-can-outline" => Some(icons::TRASH_CAN_OUTLINE),
        "folder-alert-outline" => Some(icons::FOLDER_ALERT_OUTLINE),
        "format-annotation-minus" => Some(icons::FORMAT_ANNOTATION_MINUS),
        "arrow-collapse-up" => Some(icons::ARROW_COLLAPSE_UP),
        "chart-pie" => Some(icons::CHART_PIE),
        "account-box-minus-outline" => Some(icons::ACCOUNT_BOX_MINUS_OUTLINE),
        "database-sync" => Some(icons::DATABASE_SYNC),
        "hand-back-left-off-outline" => Some(icons::HAND_BACK_LEFT_OFF_OUTLINE),
        "flip-horizontal" => Some(icons::FLIP_HORIZONTAL),
        "web-minus" => Some(icons::WEB_MINUS),
        "order-bool-descending-variant" => Some(icons::ORDER_BOOL_DESCENDING_VARIANT),
        "printer-3d-nozzle-alert" => Some(icons::PRINTER_3D_NOZZLE_ALERT),
        "database-sync-outline" => Some(icons::DATABASE_SYNC_OUTLINE),
        "dice-2" => Some(icons::DICE_2),
        "video-minus-outline" => Some(icons::VIDEO_MINUS_OUTLINE),
        "calendar-month" => Some(icons::CALENDAR_MONTH),
        "emoticon-sick" => Some(icons::EMOTICON_SICK),
        "weight-kilogram" => Some(icons::WEIGHT_KILOGRAM),
        "pine-tree" => Some(icons::PINE_TREE),
        "billiards" => Some(icons::BILLIARDS),
        "watch-export" => Some(icons::WATCH_EXPORT),
        "car-wireless" => Some(icons::CAR_WIRELESS),
        "gesture-two-tap" => Some(icons::GESTURE_TWO_TAP),
        "format-float-center" => Some(icons::FORMAT_FLOAT_CENTER),
        "triangle-outline" => Some(icons::TRIANGLE_OUTLINE),
        "wrench-check-outline" => Some(icons::WRENCH_CHECK_OUTLINE),
        "unicorn-variant" => Some(icons::UNICORN_VARIANT),
        "harddisk-remove" => Some(icons::HARDDISK_REMOVE),
        #[allow(deprecated)]
        "bitbucket" => {
            #[cfg(feature = "pyo3")]
            {
                PyDeprecationWarning::new_err("The icon 'bitbucket' is deprecated.").print(py);
            }
            Some(icons::BITBUCKET)
        }
        "video-stabilization" => Some(icons::VIDEO_STABILIZATION),
        "chart-arc" => Some(icons::CHART_ARC),
        "eject-circle" => Some(icons::EJECT_CIRCLE),
        "email-lock" => Some(icons::EMAIL_LOCK),
        "cloud-arrow-right" => Some(icons::CLOUD_ARROW_RIGHT),
        "table-off" => Some(icons::TABLE_OFF),
        "speaker" => Some(icons::SPEAKER),
        "circle-outline" => Some(icons::CIRCLE_OUTLINE),
        "chart-box-plus-outline" => Some(icons::CHART_BOX_PLUS_OUTLINE),
        "currency-sign" => Some(icons::CURRENCY_SIGN),
        "cellphone-nfc" => Some(icons::CELLPHONE_NFC),
        "watering-can" => Some(icons::WATERING_CAN),
        "file-presentation-box" => Some(icons::FILE_PRESENTATION_BOX),
        "desktop-classic" => Some(icons::DESKTOP_CLASSIC),
        "view-column-outline" => Some(icons::VIEW_COLUMN_OUTLINE),
        #[allow(deprecated)]
        "npm" => {
            #[cfg(feature = "pyo3")]
            {
                PyDeprecationWarning::new_err("The icon 'npm' is deprecated.").print(py);
            }
            Some(icons::NPM)
        }
        "thermostat" => Some(icons::THERMOSTAT),
        "selection-off" => Some(icons::SELECTION_OFF),
        "umbrella" => Some(icons::UMBRELLA),
        "home-lightbulb-outline" => Some(icons::HOME_LIGHTBULB_OUTLINE),
        "auto-fix" => Some(icons::AUTO_FIX),
        "table-row-remove" => Some(icons::TABLE_ROW_REMOVE),
        _ => None,
    }
}
