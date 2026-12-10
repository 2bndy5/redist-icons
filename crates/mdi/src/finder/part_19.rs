// This file was generated. DO NOT EDIT.
use crate::{Icon, icons};

#[cfg(feature = "pyo3")]
use pyo3::exceptions::PyDeprecationWarning;

#[cfg(feature = "pyo3")]
use pyo3::prelude::*;

pub(super) fn find_part_19(#[cfg(feature = "pyo3")] py: Python, slug: &str) -> Option<Icon> {
    match slug {
        #[allow(deprecated)]
        "wordpress" => {
            #[cfg(feature = "pyo3")]
            {
                PyDeprecationWarning::new_err("The icon 'wordpress' is deprecated.").print(py);
            }
            Some(icons::WORDPRESS)
        }
        "snowflake-variant" => Some(icons::SNOWFLAKE_VARIANT),
        #[allow(deprecated)]
        "language-markdown" => {
            #[cfg(feature = "pyo3")]
            {
                PyDeprecationWarning::new_err("The icon 'language-markdown' is deprecated.")
                    .print(py);
            }
            Some(icons::LANGUAGE_MARKDOWN)
        }
        "view-agenda" => Some(icons::VIEW_AGENDA),
        "camcorder" => Some(icons::CAMCORDER),
        "tooltip-question" => Some(icons::TOOLTIP_QUESTION),
        "chili-medium-outline" => Some(icons::CHILI_MEDIUM_OUTLINE),
        "poker-chip" => Some(icons::POKER_CHIP),
        "shield-sun-outline" => Some(icons::SHIELD_SUN_OUTLINE),
        "format-letter-ends-with" => Some(icons::FORMAT_LETTER_ENDS_WITH),
        "magnify-plus" => Some(icons::MAGNIFY_PLUS),
        "store-plus" => Some(icons::STORE_PLUS),
        "star-cog" => Some(icons::STAR_COG),
        "arrow-u-left-bottom-bold" => Some(icons::ARROW_U_LEFT_BOTTOM_BOLD),
        "file-question" => Some(icons::FILE_QUESTION),
        "file-export" => Some(icons::FILE_EXPORT),
        #[allow(deprecated)]
        "ethereum" => {
            #[cfg(feature = "pyo3")]
            {
                PyDeprecationWarning::new_err("The icon 'ethereum' is deprecated.").print(py);
            }
            Some(icons::ETHEREUM)
        }
        "account-arrow-left" => Some(icons::ACCOUNT_ARROW_LEFT),
        "account-cash" => Some(icons::ACCOUNT_CASH),
        "file-document-minus" => Some(icons::FILE_DOCUMENT_MINUS),
        "arrow-left-bold-box-outline" => Some(icons::ARROW_LEFT_BOLD_BOX_OUTLINE),
        "brush-outline" => Some(icons::BRUSH_OUTLINE),
        "file-certificate-outline" => Some(icons::FILE_CERTIFICATE_OUTLINE),
        "needle" => Some(icons::NEEDLE),
        "apple-keyboard-shift" => Some(icons::APPLE_KEYBOARD_SHIFT),
        "solar-panel" => Some(icons::SOLAR_PANEL),
        "card-outline" => Some(icons::CARD_OUTLINE),
        "micro-sd" => Some(icons::MICRO_SD),
        "vanish-quarter" => Some(icons::VANISH_QUARTER),
        "movie-open-off-outline" => Some(icons::MOVIE_OPEN_OFF_OUTLINE),
        "arrow-decision" => Some(icons::ARROW_DECISION),
        "book-play" => Some(icons::BOOK_PLAY),
        "ceiling-fan-light" => Some(icons::CEILING_FAN_LIGHT),
        "zodiac-libra" => Some(icons::ZODIAC_LIBRA),
        "toy-brick-marker-outline" => Some(icons::TOY_BRICK_MARKER_OUTLINE),
        "wall" => Some(icons::WALL),
        "pan-down" => Some(icons::PAN_DOWN),
        "clock-alert-outline" => Some(icons::CLOCK_ALERT_OUTLINE),
        "domain-off" => Some(icons::DOMAIN_OFF),
        "note-alert" => Some(icons::NOTE_ALERT),
        "folder-network" => Some(icons::FOLDER_NETWORK),
        "eye-arrow-left" => Some(icons::EYE_ARROW_LEFT),
        "database-check-outline" => Some(icons::DATABASE_CHECK_OUTLINE),
        #[allow(deprecated)]
        "symfony" => {
            #[cfg(feature = "pyo3")]
            {
                PyDeprecationWarning::new_err("The icon 'symfony' is deprecated.").print(py);
            }
            Some(icons::SYMFONY)
        }
        "key-chain-variant" => Some(icons::KEY_CHAIN_VARIANT),
        "account-tie-voice-off" => Some(icons::ACCOUNT_TIE_VOICE_OFF),
        "emoticon-tongue" => Some(icons::EMOTICON_TONGUE),
        "account-eye-outline" => Some(icons::ACCOUNT_EYE_OUTLINE),
        "ev-station" => Some(icons::EV_STATION),
        "social-distance-2-meters" => Some(icons::SOCIAL_DISTANCE_2_METERS),
        "human-male-board" => Some(icons::HUMAN_MALE_BOARD),
        "flask-empty-remove" => Some(icons::FLASK_EMPTY_REMOVE),
        "hamburger-plus" => Some(icons::HAMBURGER_PLUS),
        "play" => Some(icons::PLAY),
        "lotion-outline" => Some(icons::LOTION_OUTLINE),
        "contain-end" => Some(icons::CONTAIN_END),
        "pail-remove" => Some(icons::PAIL_REMOVE),
        "parking" => Some(icons::PARKING),
        "credit-card-lock" => Some(icons::CREDIT_CARD_LOCK),
        "bed-double-outline" => Some(icons::BED_DOUBLE_OUTLINE),
        "label-outline" => Some(icons::LABEL_OUTLINE),
        "battery-charging-low" => Some(icons::BATTERY_CHARGING_LOW),
        "patio-heater" => Some(icons::PATIO_HEATER),
        "vacuum" => Some(icons::VACUUM),
        "skull-crossbones" => Some(icons::SKULL_CROSSBONES),
        "file-star-four-points-outline" => Some(icons::FILE_STAR_FOUR_POINTS_OUTLINE),
        "folder-edit-outline" => Some(icons::FOLDER_EDIT_OUTLINE),
        "arrow-expand-all" => Some(icons::ARROW_EXPAND_ALL),
        "calendar-filter" => Some(icons::CALENDAR_FILTER),
        "car-connected" => Some(icons::CAR_CONNECTED),
        "chat-alert-outline" => Some(icons::CHAT_ALERT_OUTLINE),
        "alpha-u-circle-outline" => Some(icons::ALPHA_U_CIRCLE_OUTLINE),
        "fingerprint-off" => Some(icons::FINGERPRINT_OFF),
        "outdoor-lamp" => Some(icons::OUTDOOR_LAMP),
        "cup-water" => Some(icons::CUP_WATER),
        "surround-sound-5-1" => Some(icons::SURROUND_SOUND_5_1),
        "navigation-variant" => Some(icons::NAVIGATION_VARIANT),
        "zodiac-scorpio" => Some(icons::ZODIAC_SCORPIO),
        "arrow-left-bottom-bold" => Some(icons::ARROW_LEFT_BOTTOM_BOLD),
        "briefcase-arrow-left-right" => Some(icons::BRIEFCASE_ARROW_LEFT_RIGHT),
        "zodiac-cancer" => Some(icons::ZODIAC_CANCER),
        "sort-calendar-descending" => Some(icons::SORT_CALENDAR_DESCENDING),
        "tune-vertical" => Some(icons::TUNE_VERTICAL),
        "image-filter-black-white" => Some(icons::IMAGE_FILTER_BLACK_WHITE),
        "server-plus" => Some(icons::SERVER_PLUS),
        "glasses" => Some(icons::GLASSES),
        "numeric-5-box-multiple-outline" => Some(icons::NUMERIC_5_BOX_MULTIPLE_OUTLINE),
        "pitchfork" => Some(icons::PITCHFORK),
        "account-multiple" => Some(icons::ACCOUNT_MULTIPLE),
        "power-settings" => Some(icons::POWER_SETTINGS),
        #[allow(deprecated)]
        "skype-business" => {
            #[cfg(feature = "pyo3")]
            {
                PyDeprecationWarning::new_err("The icon 'skype-business' is deprecated.").print(py);
            }
            Some(icons::SKYPE_BUSINESS)
        }
        "circle-multiple" => Some(icons::CIRCLE_MULTIPLE),
        "image-auto-adjust" => Some(icons::IMAGE_AUTO_ADJUST),
        "alarm-panel-outline" => Some(icons::ALARM_PANEL_OUTLINE),
        "book-arrow-right" => Some(icons::BOOK_ARROW_RIGHT),
        "usb-c-port" => Some(icons::USB_C_PORT),
        "weather-snowy-heavy" => Some(icons::WEATHER_SNOWY_HEAVY),
        "numeric-negative-1" => Some(icons::NUMERIC_NEGATIVE_1),
        "content-save-alert" => Some(icons::CONTENT_SAVE_ALERT),
        "diabetes" => Some(icons::DIABETES),
        "tag-edit" => Some(icons::TAG_EDIT),
        "sleep-off" => Some(icons::SLEEP_OFF),
        "folder-star-multiple-outline" => Some(icons::FOLDER_STAR_MULTIPLE_OUTLINE),
        "printer-pos-check" => Some(icons::PRINTER_POS_CHECK),
        "clipboard-text-multiple" => Some(icons::CLIPBOARD_TEXT_MULTIPLE),
        "clipboard-play" => Some(icons::CLIPBOARD_PLAY),
        "move-resize" => Some(icons::MOVE_RESIZE),
        "arrow-left-bold-box" => Some(icons::ARROW_LEFT_BOLD_BOX),
        "help-circle-outline" => Some(icons::HELP_CIRCLE_OUTLINE),
        "content-save-move-outline" => Some(icons::CONTENT_SAVE_MOVE_OUTLINE),
        "briefcase-arrow-up-down-outline" => Some(icons::BRIEFCASE_ARROW_UP_DOWN_OUTLINE),
        "application-brackets" => Some(icons::APPLICATION_BRACKETS),
        "gate-nand" => Some(icons::GATE_NAND),
        "rename-box-outline" => Some(icons::RENAME_BOX_OUTLINE),
        "timer-remove" => Some(icons::TIMER_REMOVE),
        "hand-front-left" => Some(icons::HAND_FRONT_LEFT),
        "stairs-up" => Some(icons::STAIRS_UP),
        "square-rounded-badge-outline" => Some(icons::SQUARE_ROUNDED_BADGE_OUTLINE),
        "food-apple-outline" => Some(icons::FOOD_APPLE_OUTLINE),
        "ballot-recount" => Some(icons::BALLOT_RECOUNT),
        "panorama-fisheye" => Some(icons::PANORAMA_FISHEYE),
        "lightbulb-night-outline" => Some(icons::LIGHTBULB_NIGHT_OUTLINE),
        "battery-arrow-down" => Some(icons::BATTERY_ARROW_DOWN),
        "file-powerpoint-outline" => Some(icons::FILE_POWERPOINT_OUTLINE),
        "gesture-double-tap" => Some(icons::GESTURE_DOUBLE_TAP),
        "chart-tree" => Some(icons::CHART_TREE),
        "lock-remove-outline" => Some(icons::LOCK_REMOVE_OUTLINE),
        "chili-alert" => Some(icons::CHILI_ALERT),
        "playlist-music" => Some(icons::PLAYLIST_MUSIC),
        "alpha-x-box" => Some(icons::ALPHA_X_BOX),
        "dots-horizontal-circle-outline" => Some(icons::DOTS_HORIZONTAL_CIRCLE_OUTLINE),
        "book-arrow-left" => Some(icons::BOOK_ARROW_LEFT),
        "cake" => Some(icons::CAKE),
        "relation-only-one-to-zero-or-one" => Some(icons::RELATION_ONLY_ONE_TO_ZERO_OR_ONE),
        "pen-lock" => Some(icons::PEN_LOCK),
        "invoice-export-outline" => Some(icons::INVOICE_EXPORT_OUTLINE),
        "numeric-6-circle" => Some(icons::NUMERIC_6_CIRCLE),
        "car-brake-worn-linings" => Some(icons::CAR_BRAKE_WORN_LININGS),
        "lightbulb-on" => Some(icons::LIGHTBULB_ON),
        "stairs" => Some(icons::STAIRS),
        "check-underline-circle" => Some(icons::CHECK_UNDERLINE_CIRCLE),
        "tumble-dryer" => Some(icons::TUMBLE_DRYER),
        "arrow-bottom-left-thin-circle-outline" => {
            Some(icons::ARROW_BOTTOM_LEFT_THIN_CIRCLE_OUTLINE)
        }
        "numeric-0-box" => Some(icons::NUMERIC_0_BOX),
        "content-save-off-outline" => Some(icons::CONTENT_SAVE_OFF_OUTLINE),
        #[allow(deprecated)]
        "android" => {
            #[cfg(feature = "pyo3")]
            {
                PyDeprecationWarning::new_err("The icon 'android' is deprecated.").print(py);
            }
            Some(icons::ANDROID)
        }
        "file-phone-outline" => Some(icons::FILE_PHONE_OUTLINE),
        "lotion" => Some(icons::LOTION),
        "hexagram-outline" => Some(icons::HEXAGRAM_OUTLINE),
        "owl" => Some(icons::OWL),
        "tape-measure" => Some(icons::TAPE_MEASURE),
        "relation-only-one-to-many" => Some(icons::RELATION_ONLY_ONE_TO_MANY),
        "clock-time-four" => Some(icons::CLOCK_TIME_FOUR),
        "square-opacity" => Some(icons::SQUARE_OPACITY),
        "power-on" => Some(icons::POWER_ON),
        "popcorn" => Some(icons::POPCORN),
        "movie-open-check" => Some(icons::MOVIE_OPEN_CHECK),
        "flask-remove-outline" => Some(icons::FLASK_REMOVE_OUTLINE),
        "book-information-variant" => Some(icons::BOOK_INFORMATION_VARIANT),
        "arrow-left-bold-hexagon-outline" => Some(icons::ARROW_LEFT_BOLD_HEXAGON_OUTLINE),
        "purse" => Some(icons::PURSE),
        "link-variant" => Some(icons::LINK_VARIANT),
        "list-box-outline" => Some(icons::LIST_BOX_OUTLINE),
        "arrow-top-left-bold-box-outline" => Some(icons::ARROW_TOP_LEFT_BOLD_BOX_OUTLINE),
        "truck-fast" => Some(icons::TRUCK_FAST),
        "account-search" => Some(icons::ACCOUNT_SEARCH),
        "pokeball" => Some(icons::POKEBALL),
        "alarm-check" => Some(icons::ALARM_CHECK),
        "bag-carry-on" => Some(icons::BAG_CARRY_ON),
        "gamepad-round-outline" => Some(icons::GAMEPAD_ROUND_OUTLINE),
        "air-purifier" => Some(icons::AIR_PURIFIER),
        "gauge-full" => Some(icons::GAUGE_FULL),
        "nas" => Some(icons::NAS),
        "card-minus" => Some(icons::CARD_MINUS),
        "progress-pencil" => Some(icons::PROGRESS_PENCIL),
        "brightness-2" => Some(icons::BRIGHTNESS_2),
        "cast-education" => Some(icons::CAST_EDUCATION),
        "basketball-hoop-outline" => Some(icons::BASKETBALL_HOOP_OUTLINE),
        "battery-charging-wireless-90" => Some(icons::BATTERY_CHARGING_WIRELESS_90),
        #[allow(deprecated)]
        "google-circles-group" => {
            #[cfg(feature = "pyo3")]
            {
                PyDeprecationWarning::new_err("The icon 'google-circles-group' is deprecated.")
                    .print(py);
            }
            Some(icons::GOOGLE_CIRCLES_GROUP)
        }
        "battery-70-bluetooth" => Some(icons::BATTERY_70_BLUETOOTH),
        "checkbox-intermediate" => Some(icons::CHECKBOX_INTERMEDIATE),
        "share" => Some(icons::SHARE),
        "select-place" => Some(icons::SELECT_PLACE),
        "calendar-blank" => Some(icons::CALENDAR_BLANK),
        "monitor-arrow-down-variant" => Some(icons::MONITOR_ARROW_DOWN_VARIANT),
        "palette-swatch-outline" => Some(icons::PALETTE_SWATCH_OUTLINE),
        "lightbulb-alert" => Some(icons::LIGHTBULB_ALERT),
        "gesture-tap-hold" => Some(icons::GESTURE_TAP_HOLD),
        "numeric-4" => Some(icons::NUMERIC_4),
        "help-box" => Some(icons::HELP_BOX),
        "folder-open-outline" => Some(icons::FOLDER_OPEN_OUTLINE),
        "store-clock" => Some(icons::STORE_CLOCK),
        "printer-pos-star-outline" => Some(icons::PRINTER_POS_STAR_OUTLINE),
        "delete-sweep" => Some(icons::DELETE_SWEEP),
        "format-header-1" => Some(icons::FORMAT_HEADER_1),
        "storefront-minus" => Some(icons::STOREFRONT_MINUS),
        "flask-round-bottom-outline" => Some(icons::FLASK_ROUND_BOTTOM_OUTLINE),
        #[allow(deprecated)]
        "lumx" => {
            #[cfg(feature = "pyo3")]
            {
                PyDeprecationWarning::new_err("The icon 'lumx' is deprecated.").print(py);
            }
            Some(icons::LUMX)
        }
        "tag-edit-outline" => Some(icons::TAG_EDIT_OUTLINE),
        _ => None,
    }
}
