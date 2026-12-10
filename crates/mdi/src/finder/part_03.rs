// This file was generated. DO NOT EDIT.
use crate::{Icon, icons};

#[cfg(feature = "pyo3")]
use pyo3::exceptions::PyDeprecationWarning;

#[cfg(feature = "pyo3")]
use pyo3::prelude::*;

pub(super) fn find_part_3(#[cfg(feature = "pyo3")] py: Python, slug: &str) -> Option<Icon> {
    match slug {
        #[allow(deprecated)]
        "google-spreadsheet" => {
            #[cfg(feature = "pyo3")]
            {
                PyDeprecationWarning::new_err("The icon 'google-spreadsheet' is deprecated.")
                    .print(py);
            }
            Some(icons::GOOGLE_SPREADSHEET)
        }
        "lightbulb-on-80" => Some(icons::LIGHTBULB_ON_80),
        "power-sleep" => Some(icons::POWER_SLEEP),
        "chess-bishop" => Some(icons::CHESS_BISHOP),
        "group" => Some(icons::GROUP),
        "clipboard-text-multiple-outline" => Some(icons::CLIPBOARD_TEXT_MULTIPLE_OUTLINE),
        "alert-plus-outline" => Some(icons::ALERT_PLUS_OUTLINE),
        "thermostat-box-auto" => Some(icons::THERMOSTAT_BOX_AUTO),
        "movie-open-play-outline" => Some(icons::MOVIE_OPEN_PLAY_OUTLINE),
        "hours-12" => Some(icons::HOURS_12),
        "reiterate" => Some(icons::REITERATE),
        "transcribe" => Some(icons::TRANSCRIBE),
        "folder-star" => Some(icons::FOLDER_STAR),
        "clipboard-edit" => Some(icons::CLIPBOARD_EDIT),
        "magnify-minus" => Some(icons::MAGNIFY_MINUS),
        "wind-turbine" => Some(icons::WIND_TURBINE),
        "roller-shade-closed" => Some(icons::ROLLER_SHADE_CLOSED),
        "soccer" => Some(icons::SOCCER),
        #[allow(deprecated)]
        "microsoft-onedrive" => {
            #[cfg(feature = "pyo3")]
            {
                PyDeprecationWarning::new_err("The icon 'microsoft-onedrive' is deprecated.")
                    .print(py);
            }
            Some(icons::MICROSOFT_ONEDRIVE)
        }
        "headphones-off" => Some(icons::HEADPHONES_OFF),
        "phone-check" => Some(icons::PHONE_CHECK),
        "music-rest-quarter" => Some(icons::MUSIC_REST_QUARTER),
        "clock-time-eleven" => Some(icons::CLOCK_TIME_ELEVEN),
        "clock-time-one" => Some(icons::CLOCK_TIME_ONE),
        "folder-download" => Some(icons::FOLDER_DOWNLOAD),
        "clipboard" => Some(icons::CLIPBOARD),
        "human-walker" => Some(icons::HUMAN_WALKER),
        "upload-circle" => Some(icons::UPLOAD_CIRCLE),
        "file-delimited" => Some(icons::FILE_DELIMITED),
        "selection-multiple-marker" => Some(icons::SELECTION_MULTIPLE_MARKER),
        "flask-plus" => Some(icons::FLASK_PLUS),
        "alert-octagram" => Some(icons::ALERT_OCTAGRAM),
        "diving-scuba-flag" => Some(icons::DIVING_SCUBA_FLAG),
        "arrow-top-right-bottom-left-bold" => Some(icons::ARROW_TOP_RIGHT_BOTTOM_LEFT_BOLD),
        "oar" => Some(icons::OAR),
        "bow-tie" => Some(icons::BOW_TIE),
        "data-matrix-scan" => Some(icons::DATA_MATRIX_SCAN),
        "dots-square" => Some(icons::DOTS_SQUARE),
        "train-car-flatbed-car" => Some(icons::TRAIN_CAR_FLATBED_CAR),
        "barley-off" => Some(icons::BARLEY_OFF),
        "folder-check" => Some(icons::FOLDER_CHECK),
        "gate-xor" => Some(icons::GATE_XOR),
        "steering-off" => Some(icons::STEERING_OFF),
        "chart-box-multiple" => Some(icons::CHART_BOX_MULTIPLE),
        "record-circle" => Some(icons::RECORD_CIRCLE),
        "wifi-strength-3-alert" => Some(icons::WIFI_STRENGTH_3_ALERT),
        "phone-settings" => Some(icons::PHONE_SETTINGS),
        #[allow(deprecated)]
        "steam" => {
            #[cfg(feature = "pyo3")]
            {
                PyDeprecationWarning::new_err("The icon 'steam' is deprecated.").print(py);
            }
            Some(icons::STEAM)
        }
        "wrench-cog" => Some(icons::WRENCH_COG),
        "invert-colors" => Some(icons::INVERT_COLORS),
        "rhombus-split" => Some(icons::RHOMBUS_SPLIT),
        "message-bulleted" => Some(icons::MESSAGE_BULLETED),
        "shield-airplane-outline" => Some(icons::SHIELD_AIRPLANE_OUTLINE),
        "power-off" => Some(icons::POWER_OFF),
        "cellphone-message" => Some(icons::CELLPHONE_MESSAGE),
        "pan-right" => Some(icons::PAN_RIGHT),
        "numeric-off" => Some(icons::NUMERIC_OFF),
        "battery-bluetooth-variant" => Some(icons::BATTERY_BLUETOOTH_VARIANT),
        "sphere" => Some(icons::SPHERE),
        "clipboard-play-multiple" => Some(icons::CLIPBOARD_PLAY_MULTIPLE),
        "network-strength-3" => Some(icons::NETWORK_STRENGTH_3),
        "panorama-horizontal" => Some(icons::PANORAMA_HORIZONTAL),
        "format-paragraph-spacing" => Some(icons::FORMAT_PARAGRAPH_SPACING),
        "food-variant-off" => Some(icons::FOOD_VARIANT_OFF),
        "rewind-10" => Some(icons::REWIND_10),
        "projector-screen-off-outline" => Some(icons::PROJECTOR_SCREEN_OFF_OUTLINE),
        "dump-truck" => Some(icons::DUMP_TRUCK),
        "map-clock" => Some(icons::MAP_CLOCK),
        "gesture-spread" => Some(icons::GESTURE_SPREAD),
        "airballoon-outline" => Some(icons::AIRBALLOON_OUTLINE),
        "wifi-strength-1-lock-open" => Some(icons::WIFI_STRENGTH_1_LOCK_OPEN),
        "lock-check" => Some(icons::LOCK_CHECK),
        "battery-heart" => Some(icons::BATTERY_HEART),
        "alpha-v-circle-outline" => Some(icons::ALPHA_V_CIRCLE_OUTLINE),
        "watch-variant" => Some(icons::WATCH_VARIANT),
        #[allow(deprecated)]
        "linux" => {
            #[cfg(feature = "pyo3")]
            {
                PyDeprecationWarning::new_err("The icon 'linux' is deprecated.").print(py);
            }
            Some(icons::LINUX)
        }
        "form-textbox-password" => Some(icons::FORM_TEXTBOX_PASSWORD),
        "square-rounded-outline" => Some(icons::SQUARE_ROUNDED_OUTLINE),
        "helicopter" => Some(icons::HELICOPTER),
        "iron" => Some(icons::IRON),
        "eye-lock-open" => Some(icons::EYE_LOCK_OPEN),
        "egg-outline" => Some(icons::EGG_OUTLINE),
        "pen" => Some(icons::PEN),
        "sim-off" => Some(icons::SIM_OFF),
        "database-marker" => Some(icons::DATABASE_MARKER),
        "spider" => Some(icons::SPIDER),
        "diving-scuba-mask" => Some(icons::DIVING_SCUBA_MASK),
        "laptop-account" => Some(icons::LAPTOP_ACCOUNT),
        "hydro-power" => Some(icons::HYDRO_POWER),
        "share-off-outline" => Some(icons::SHARE_OFF_OUTLINE),
        "kettle-steam-outline" => Some(icons::KETTLE_STEAM_OUTLINE),
        "printer-pos-off" => Some(icons::PRINTER_POS_OFF),
        "blur" => Some(icons::BLUR),
        "format-quote-close-outline" => Some(icons::FORMAT_QUOTE_CLOSE_OUTLINE),
        "image" => Some(icons::IMAGE),
        "step-forward" => Some(icons::STEP_FORWARD),
        "message-minus-outline" => Some(icons::MESSAGE_MINUS_OUTLINE),
        "filter-variant-plus" => Some(icons::FILTER_VARIANT_PLUS),
        "view-split-vertical" => Some(icons::VIEW_SPLIT_VERTICAL),
        "view-compact" => Some(icons::VIEW_COMPACT),
        "arrow-top-left-thin" => Some(icons::ARROW_TOP_LEFT_THIN),
        "car-esp" => Some(icons::CAR_ESP),
        "dice-1" => Some(icons::DICE_1),
        "mailbox-up" => Some(icons::MAILBOX_UP),
        "archive-sync" => Some(icons::ARCHIVE_SYNC),
        "briefcase-eye" => Some(icons::BRIEFCASE_EYE),
        "timeline-alert-outline" => Some(icons::TIMELINE_ALERT_OUTLINE),
        "phone-forward" => Some(icons::PHONE_FORWARD),
        "set-square" => Some(icons::SET_SQUARE),
        #[allow(deprecated)]
        "google-fit" => {
            #[cfg(feature = "pyo3")]
            {
                PyDeprecationWarning::new_err("The icon 'google-fit' is deprecated.").print(py);
            }
            Some(icons::GOOGLE_FIT)
        }
        "robot-vacuum-off" => Some(icons::ROBOT_VACUUM_OFF),
        "hand-okay" => Some(icons::HAND_OKAY),
        "phone-sync-outline" => Some(icons::PHONE_SYNC_OUTLINE),
        "counter" => Some(icons::COUNTER),
        "minus-circle-multiple" => Some(icons::MINUS_CIRCLE_MULTIPLE),
        "format-color-text" => Some(icons::FORMAT_COLOR_TEXT),
        "numeric-0" => Some(icons::NUMERIC_0),
        "egg" => Some(icons::EGG),
        "rotate-360" => Some(icons::ROTATE_360),
        "magnify-expand" => Some(icons::MAGNIFY_EXPAND),
        "globe-light-outline" => Some(icons::GLOBE_LIGHT_OUTLINE),
        "content-save" => Some(icons::CONTENT_SAVE),
        "arrow-u-right-bottom-bold" => Some(icons::ARROW_U_RIGHT_BOTTOM_BOLD),
        "amplifier-off" => Some(icons::AMPLIFIER_OFF),
        "toggle-switch-off-outline" => Some(icons::TOGGLE_SWITCH_OFF_OUTLINE),
        "power-plug-battery" => Some(icons::POWER_PLUG_BATTERY),
        "format-align-left" => Some(icons::FORMAT_ALIGN_LEFT),
        "air-filter" => Some(icons::AIR_FILTER),
        "cube-off-outline" => Some(icons::CUBE_OFF_OUTLINE),
        "arrow-up-bold-hexagon-outline" => Some(icons::ARROW_UP_BOLD_HEXAGON_OUTLINE),
        "clipboard-minus" => Some(icons::CLIPBOARD_MINUS),
        "book-lock" => Some(icons::BOOK_LOCK),
        "shield-lock-open-outline" => Some(icons::SHIELD_LOCK_OPEN_OUTLINE),
        "tennis-ball-outline" => Some(icons::TENNIS_BALL_OUTLINE),
        "message-question-outline" => Some(icons::MESSAGE_QUESTION_OUTLINE),
        "flash-off" => Some(icons::FLASH_OFF),
        "book-remove" => Some(icons::BOOK_REMOVE),
        "format-letter-case" => Some(icons::FORMAT_LETTER_CASE),
        "cart-percent" => Some(icons::CART_PERCENT),
        "invoice-list" => Some(icons::INVOICE_LIST),
        "axis-arrow-info" => Some(icons::AXIS_ARROW_INFO),
        "account-box-multiple-outline" => Some(icons::ACCOUNT_BOX_MULTIPLE_OUTLINE),
        "filter-remove" => Some(icons::FILTER_REMOVE),
        "alpha-u-box-outline" => Some(icons::ALPHA_U_BOX_OUTLINE),
        "soy-sauce" => Some(icons::SOY_SAUCE),
        #[allow(deprecated)]
        "drupal" => {
            #[cfg(feature = "pyo3")]
            {
                PyDeprecationWarning::new_err("The icon 'drupal' is deprecated.").print(py);
            }
            Some(icons::DRUPAL)
        }
        "arrow-projectile" => Some(icons::ARROW_PROJECTILE),
        "ray-end-arrow" => Some(icons::RAY_END_ARROW),
        "roller-shade" => Some(icons::ROLLER_SHADE),
        "axis-x-arrow-lock" => Some(icons::AXIS_X_ARROW_LOCK),
        "plus-circle" => Some(icons::PLUS_CIRCLE),
        "pencil-lock" => Some(icons::PENCIL_LOCK),
        "screw-machine-round-top" => Some(icons::SCREW_MACHINE_ROUND_TOP),
        "bank-circle-outline" => Some(icons::BANK_CIRCLE_OUTLINE),
        "clock-time-four-outline" => Some(icons::CLOCK_TIME_FOUR_OUTLINE),
        "bookmark-check-outline" => Some(icons::BOOKMARK_CHECK_OUTLINE),
        "slot-machine-outline" => Some(icons::SLOT_MACHINE_OUTLINE),
        "temple-buddhist" => Some(icons::TEMPLE_BUDDHIST),
        "gate-not" => Some(icons::GATE_NOT),
        "file-search-outline" => Some(icons::FILE_SEARCH_OUTLINE),
        "comment-check" => Some(icons::COMMENT_CHECK),
        "car-electric-outline" => Some(icons::CAR_ELECTRIC_OUTLINE),
        #[allow(deprecated)]
        "arch" => {
            #[cfg(feature = "pyo3")]
            {
                PyDeprecationWarning::new_err("The icon 'arch' is deprecated.").print(py);
            }
            Some(icons::ARCH)
        }
        "dolphin" => Some(icons::DOLPHIN),
        "crown-outline" => Some(icons::CROWN_OUTLINE),
        "account-alert-outline" => Some(icons::ACCOUNT_ALERT_OUTLINE),
        "bicycle-cargo" => Some(icons::BICYCLE_CARGO),
        "bandage" => Some(icons::BANDAGE),
        "bicycle-electric" => Some(icons::BICYCLE_ELECTRIC),
        "alert-minus" => Some(icons::ALERT_MINUS),
        "ticket-confirmation-outline" => Some(icons::TICKET_CONFIRMATION_OUTLINE),
        "soccer-field" => Some(icons::SOCCER_FIELD),
        "phone-log" => Some(icons::PHONE_LOG),
        "brightness-1" => Some(icons::BRIGHTNESS_1),
        "heart-multiple-outline" => Some(icons::HEART_MULTIPLE_OUTLINE),
        "circle-slice-5" => Some(icons::CIRCLE_SLICE_5),
        "fast-forward" => Some(icons::FAST_FORWARD),
        "moon-full" => Some(icons::MOON_FULL),
        "email-open" => Some(icons::EMAIL_OPEN),
        "boom-gate-arrow-down" => Some(icons::BOOM_GATE_ARROW_DOWN),
        "alphabet-piqad" => Some(icons::ALPHABET_PIQAD),
        "auto-mode" => Some(icons::AUTO_MODE),
        "nut" => Some(icons::NUT),
        "guitar-pick" => Some(icons::GUITAR_PICK),
        "lightbulb-variant" => Some(icons::LIGHTBULB_VARIANT),
        "lightbulb-variant-outline" => Some(icons::LIGHTBULB_VARIANT_OUTLINE),
        "comment-text-multiple-outline" => Some(icons::COMMENT_TEXT_MULTIPLE_OUTLINE),
        "greater-than" => Some(icons::GREATER_THAN),
        "office-building-marker" => Some(icons::OFFICE_BUILDING_MARKER),
        "eye-minus" => Some(icons::EYE_MINUS),
        "mower" => Some(icons::MOWER),
        "pi-box" => Some(icons::PI_BOX),
        "church" => Some(icons::CHURCH),
        "clock-edit" => Some(icons::CLOCK_EDIT),
        "head-cog" => Some(icons::HEAD_COG),
        "cctv-off" => Some(icons::CCTV_OFF),
        "download-lock-outline" => Some(icons::DOWNLOAD_LOCK_OUTLINE),
        "progress-question" => Some(icons::PROGRESS_QUESTION),
        "thermostat-cog" => Some(icons::THERMOSTAT_COG),
        "sheep" => Some(icons::SHEEP),
        _ => None,
    }
}
