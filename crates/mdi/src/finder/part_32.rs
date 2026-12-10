// This file was generated. DO NOT EDIT.
use crate::{Icon, icons};

#[cfg(feature = "pyo3")]
use pyo3::exceptions::PyDeprecationWarning;

#[cfg(feature = "pyo3")]
use pyo3::prelude::*;

pub(super) fn find_part_32(#[cfg(feature = "pyo3")] py: Python, slug: &str) -> Option<Icon> {
    match slug {
        "coolant-temperature" => Some(icons::COOLANT_TEMPERATURE),
        "inbox-full-outline" => Some(icons::INBOX_FULL_OUTLINE),
        "rectangle" => Some(icons::RECTANGLE),
        "pail-off-outline" => Some(icons::PAIL_OFF_OUTLINE),
        "store-off-outline" => Some(icons::STORE_OFF_OUTLINE),
        "file-key" => Some(icons::FILE_KEY),
        "monitor-small" => Some(icons::MONITOR_SMALL),
        "bed-single" => Some(icons::BED_SINGLE),
        "select-drag" => Some(icons::SELECT_DRAG),
        "car-wrench" => Some(icons::CAR_WRENCH),
        "shark-off" => Some(icons::SHARK_OFF),
        "sort-bool-descending" => Some(icons::SORT_BOOL_DESCENDING),
        "arrow-bottom-left-thick" => Some(icons::ARROW_BOTTOM_LEFT_THICK),
        #[allow(deprecated)]
        "xmpp" => {
            #[cfg(feature = "pyo3")]
            {
                PyDeprecationWarning::new_err("The icon 'xmpp' is deprecated.").print(py);
            }
            Some(icons::XMPP)
        }
        "null" => Some(icons::NULL),
        "map-marker-circle" => Some(icons::MAP_MARKER_CIRCLE),
        "calendar-text" => Some(icons::CALENDAR_TEXT),
        "inbox" => Some(icons::INBOX),
        "disc-alert" => Some(icons::DISC_ALERT),
        "space-station" => Some(icons::SPACE_STATION),
        "wave-arrow-down" => Some(icons::WAVE_ARROW_DOWN),
        "sort-variant-remove" => Some(icons::SORT_VARIANT_REMOVE),
        "garage-alert-variant" => Some(icons::GARAGE_ALERT_VARIANT),
        "music-box" => Some(icons::MUSIC_BOX),
        "laptop" => Some(icons::LAPTOP),
        "alpha-e-circle-outline" => Some(icons::ALPHA_E_CIRCLE_OUTLINE),
        "calendar-text-outline" => Some(icons::CALENDAR_TEXT_OUTLINE),
        "earbuds" => Some(icons::EARBUDS),
        "weather-rainy" => Some(icons::WEATHER_RAINY),
        "calendar-lock-open-outline" => Some(icons::CALENDAR_LOCK_OPEN_OUTLINE),
        "inbox-remove-outline" => Some(icons::INBOX_REMOVE_OUTLINE),
        "puzzle-minus" => Some(icons::PUZZLE_MINUS),
        "alpha-m-circle-outline" => Some(icons::ALPHA_M_CIRCLE_OUTLINE),
        "chevron-triple-right" => Some(icons::CHEVRON_TRIPLE_RIGHT),
        "clipboard-check-multiple" => Some(icons::CLIPBOARD_CHECK_MULTIPLE),
        "flash-auto" => Some(icons::FLASH_AUTO),
        "wifi-check" => Some(icons::WIFI_CHECK),
        "flask" => Some(icons::FLASK),
        "door-closed" => Some(icons::DOOR_CLOSED),
        "numeric-9-box-multiple" => Some(icons::NUMERIC_9_BOX_MULTIPLE),
        "grid-large" => Some(icons::GRID_LARGE),
        "plus-box-outline" => Some(icons::PLUS_BOX_OUTLINE),
        "minus-circle-off" => Some(icons::MINUS_CIRCLE_OFF),
        "invoice-outline" => Some(icons::INVOICE_OUTLINE),
        "weather-hurricane" => Some(icons::WEATHER_HURRICANE),
        #[allow(deprecated)]
        "microsoft-xbox-controller" => {
            #[cfg(feature = "pyo3")]
            {
                PyDeprecationWarning::new_err(
                    "The icon 'microsoft-xbox-controller' is deprecated.",
                )
                .print(py);
            }
            Some(icons::MICROSOFT_XBOX_CONTROLLER)
        }
        "numeric-positive-1" => Some(icons::NUMERIC_POSITIVE_1),
        "printer-3d-nozzle-outline" => Some(icons::PRINTER_3D_NOZZLE_OUTLINE),
        "music-rest-whole" => Some(icons::MUSIC_REST_WHOLE),
        "invoice-text-arrow-right-outline" => Some(icons::INVOICE_TEXT_ARROW_RIGHT_OUTLINE),
        "folder-edit" => Some(icons::FOLDER_EDIT),
        "rewind-60" => Some(icons::REWIND_60),
        "calendar-star-four-points" => Some(icons::CALENDAR_STAR_FOUR_POINTS),
        "floor-lamp-torchiere" => Some(icons::FLOOR_LAMP_TORCHIERE),
        "bullhorn-variant-outline" => Some(icons::BULLHORN_VARIANT_OUTLINE),
        "relation-one-or-many-to-one-or-many" => Some(icons::RELATION_ONE_OR_MANY_TO_ONE_OR_MANY),
        #[allow(deprecated)]
        "humble-bundle" => {
            #[cfg(feature = "pyo3")]
            {
                PyDeprecationWarning::new_err("The icon 'humble-bundle' is deprecated.").print(py);
            }
            Some(icons::HUMBLE_BUNDLE)
        }
        "leak" => Some(icons::LEAK),
        "wifi-strength-lock-open-outline" => Some(icons::WIFI_STRENGTH_LOCK_OPEN_OUTLINE),
        "social-distance-6-feet" => Some(icons::SOCIAL_DISTANCE_6_FEET),
        "desk-lamp-on" => Some(icons::DESK_LAMP_ON),
        "cradle" => Some(icons::CRADLE),
        "shield-plus" => Some(icons::SHIELD_PLUS),
        "badge-account-horizontal" => Some(icons::BADGE_ACCOUNT_HORIZONTAL),
        "page-layout-body" => Some(icons::PAGE_LAYOUT_BODY),
        "voicemail" => Some(icons::VOICEMAIL),
        "selection" => Some(icons::SELECTION),
        "traffic-light-outline" => Some(icons::TRAFFIC_LIGHT_OUTLINE),
        #[allow(deprecated)]
        "webrtc" => {
            #[cfg(feature = "pyo3")]
            {
                PyDeprecationWarning::new_err("The icon 'webrtc' is deprecated.").print(py);
            }
            Some(icons::WEBRTC)
        }
        "apple-keyboard-caps" => Some(icons::APPLE_KEYBOARD_CAPS),
        "arrow-top-right" => Some(icons::ARROW_TOP_RIGHT),
        "tab-search" => Some(icons::TAB_SEARCH),
        "progress-wrench" => Some(icons::PROGRESS_WRENCH),
        "book-arrow-right-outline" => Some(icons::BOOK_ARROW_RIGHT_OUTLINE),
        "clock-time-three" => Some(icons::CLOCK_TIME_THREE),
        "archive-lock-open-outline" => Some(icons::ARCHIVE_LOCK_OPEN_OUTLINE),
        "cone" => Some(icons::CONE),
        "sun-compass" => Some(icons::SUN_COMPASS),
        "battery-charging-80" => Some(icons::BATTERY_CHARGING_80),
        "format-pilcrow-arrow-left" => Some(icons::FORMAT_PILCROW_ARROW_LEFT),
        "sword" => Some(icons::SWORD),
        "town-hall" => Some(icons::TOWN_HALL),
        "checkbox-marked-circle-minus-outline" => Some(icons::CHECKBOX_MARKED_CIRCLE_MINUS_OUTLINE),
        "file-png-box" => Some(icons::FILE_PNG_BOX),
        "video-account" => Some(icons::VIDEO_ACCOUNT),
        "checkbook" => Some(icons::CHECKBOOK),
        "alpha-w-box" => Some(icons::ALPHA_W_BOX),
        "emoticon-angry-outline" => Some(icons::EMOTICON_ANGRY_OUTLINE),
        "account-arrow-right-outline" => Some(icons::ACCOUNT_ARROW_RIGHT_OUTLINE),
        "overscan" => Some(icons::OVERSCAN),
        "monitor-speaker" => Some(icons::MONITOR_SPEAKER),
        "help-network-outline" => Some(icons::HELP_NETWORK_OUTLINE),
        "radiator-off" => Some(icons::RADIATOR_OFF),
        "backspace-outline" => Some(icons::BACKSPACE_OUTLINE),
        "box-cutter-off" => Some(icons::BOX_CUTTER_OFF),
        "folder-heart" => Some(icons::FOLDER_HEART),
        "plus-lock" => Some(icons::PLUS_LOCK),
        "trademark" => Some(icons::TRADEMARK),
        "eye-off-outline" => Some(icons::EYE_OFF_OUTLINE),
        "ambulance" => Some(icons::AMBULANCE),
        "roller-skate-off" => Some(icons::ROLLER_SKATE_OFF),
        "nfc-variant-off" => Some(icons::NFC_VARIANT_OFF),
        "folder-open" => Some(icons::FOLDER_OPEN),
        "zodiac-aquarius" => Some(icons::ZODIAC_AQUARIUS),
        "cookie-outline" => Some(icons::COOKIE_OUTLINE),
        "chevron-down-circle-outline" => Some(icons::CHEVRON_DOWN_CIRCLE_OUTLINE),
        "octagram-edit-outline" => Some(icons::OCTAGRAM_EDIT_OUTLINE),
        "folder-arrow-down" => Some(icons::FOLDER_ARROW_DOWN),
        "camera" => Some(icons::CAMERA),
        "table-filter" => Some(icons::TABLE_FILTER),
        #[allow(deprecated)]
        "quora" => {
            #[cfg(feature = "pyo3")]
            {
                PyDeprecationWarning::new_err("The icon 'quora' is deprecated.").print(py);
            }
            Some(icons::QUORA)
        }
        "movie-play" => Some(icons::MOVIE_PLAY),
        "circular-saw" => Some(icons::CIRCULAR_SAW),
        "text-box-remove" => Some(icons::TEXT_BOX_REMOVE),
        "fit-to-page" => Some(icons::FIT_TO_PAGE),
        "car-brake-retarder" => Some(icons::CAR_BRAKE_RETARDER),
        "puzzle-star" => Some(icons::PUZZLE_STAR),
        "tray-minus" => Some(icons::TRAY_MINUS),
        "paperclip-off" => Some(icons::PAPERCLIP_OFF),
        "archive-music" => Some(icons::ARCHIVE_MUSIC),
        "format-indent-decrease" => Some(icons::FORMAT_INDENT_DECREASE),
        "virtual-reality" => Some(icons::VIRTUAL_REALITY),
        "trackpad-lock" => Some(icons::TRACKPAD_LOCK),
        "image-filter-center-focus-strong-outline" => {
            Some(icons::IMAGE_FILTER_CENTER_FOCUS_STRONG_OUTLINE)
        }
        "dresser-outline" => Some(icons::DRESSER_OUTLINE),
        "variable-box" => Some(icons::VARIABLE_BOX),
        "av-timer" => Some(icons::AV_TIMER),
        "cheese-off" => Some(icons::CHEESE_OFF),
        "arrow-right-top-bold" => Some(icons::ARROW_RIGHT_TOP_BOLD),
        "candy-off-outline" => Some(icons::CANDY_OFF_OUTLINE),
        "archive-alert-outline" => Some(icons::ARCHIVE_ALERT_OUTLINE),
        "account-sync-outline" => Some(icons::ACCOUNT_SYNC_OUTLINE),
        "filter-settings-outline" => Some(icons::FILTER_SETTINGS_OUTLINE),
        "cast-variant" => Some(icons::CAST_VARIANT),
        "tilde-off" => Some(icons::TILDE_OFF),
        #[allow(deprecated)]
        "redhat" => {
            #[cfg(feature = "pyo3")]
            {
                PyDeprecationWarning::new_err("The icon 'redhat' is deprecated.").print(py);
            }
            Some(icons::REDHAT)
        }
        "chevron-up-box" => Some(icons::CHEVRON_UP_BOX),
        "hand-wash-outline" => Some(icons::HAND_WASH_OUTLINE),
        "keyboard-settings" => Some(icons::KEYBOARD_SETTINGS),
        "send-variant" => Some(icons::SEND_VARIANT),
        "horizontal-rotate-counterclockwise" => Some(icons::HORIZONTAL_ROTATE_COUNTERCLOCKWISE),
        "silverware-spoon" => Some(icons::SILVERWARE_SPOON),
        "link-lock" => Some(icons::LINK_LOCK),
        "head-heart-outline" => Some(icons::HEAD_HEART_OUTLINE),
        "ruler" => Some(icons::RULER),
        "notification-clear-all" => Some(icons::NOTIFICATION_CLEAR_ALL),
        "source-commit" => Some(icons::SOURCE_COMMIT),
        "polo" => Some(icons::POLO),
        "eyedropper-minus" => Some(icons::EYEDROPPER_MINUS),
        "car-parking-lights" => Some(icons::CAR_PARKING_LIGHTS),
        "arrow-u-up-left-bold" => Some(icons::ARROW_U_UP_LEFT_BOLD),
        "cards-outline" => Some(icons::CARDS_OUTLINE),
        "robot-confused-outline" => Some(icons::ROBOT_CONFUSED_OUTLINE),
        "email-arrow-left-outline" => Some(icons::EMAIL_ARROW_LEFT_OUTLINE),
        "timer-marker" => Some(icons::TIMER_MARKER),
        "car-brake-low-pressure" => Some(icons::CAR_BRAKE_LOW_PRESSURE),
        "bed-clock" => Some(icons::BED_CLOCK),
        "book-cancel" => Some(icons::BOOK_CANCEL),
        "surround-sound-5-1-2" => Some(icons::SURROUND_SOUND_5_1_2),
        "mouse-variant" => Some(icons::MOUSE_VARIANT),
        "tooltip-plus-outline" => Some(icons::TOOLTIP_PLUS_OUTLINE),
        "earbuds-outline" => Some(icons::EARBUDS_OUTLINE),
        "movie-roll" => Some(icons::MOVIE_ROLL),
        "heart-pulse" => Some(icons::HEART_PULSE),
        "clock-plus" => Some(icons::CLOCK_PLUS),
        "link-edit" => Some(icons::LINK_EDIT),
        "sim-off-outline" => Some(icons::SIM_OFF_OUTLINE),
        "arrow-decision-auto-outline" => Some(icons::ARROW_DECISION_AUTO_OUTLINE),
        #[allow(deprecated)]
        "google-keep" => {
            #[cfg(feature = "pyo3")]
            {
                PyDeprecationWarning::new_err("The icon 'google-keep' is deprecated.").print(py);
            }
            Some(icons::GOOGLE_KEEP)
        }
        "perspective-less" => Some(icons::PERSPECTIVE_LESS),
        "star-four-points-circle" => Some(icons::STAR_FOUR_POINTS_CIRCLE),
        #[allow(deprecated)]
        "material-ui" => {
            #[cfg(feature = "pyo3")]
            {
                PyDeprecationWarning::new_err("The icon 'material-ui' is deprecated.").print(py);
            }
            Some(icons::MATERIAL_UI)
        }
        "sync-off" => Some(icons::SYNC_OFF),
        "battery-plus-outline" => Some(icons::BATTERY_PLUS_OUTLINE),
        "airplane-takeoff" => Some(icons::AIRPLANE_TAKEOFF),
        "relation-zero-or-many-to-one-or-many" => Some(icons::RELATION_ZERO_OR_MANY_TO_ONE_OR_MANY),
        "hand-front-right-outline" => Some(icons::HAND_FRONT_RIGHT_OUTLINE),
        "credit-card-scan" => Some(icons::CREDIT_CARD_SCAN),
        "music-note-bluetooth-off" => Some(icons::MUSIC_NOTE_BLUETOOTH_OFF),
        "copyleft" => Some(icons::COPYLEFT),
        "wifi-arrow-right" => Some(icons::WIFI_ARROW_RIGHT),
        "flower-tulip" => Some(icons::FLOWER_TULIP),
        "chat-remove-outline" => Some(icons::CHAT_REMOVE_OUTLINE),
        "skate-off" => Some(icons::SKATE_OFF),
        "flask-empty-remove-outline" => Some(icons::FLASK_EMPTY_REMOVE_OUTLINE),
        "format-color-fill" => Some(icons::FORMAT_COLOR_FILL),
        "content-save-settings-outline" => Some(icons::CONTENT_SAVE_SETTINGS_OUTLINE),
        "arrow-top-left" => Some(icons::ARROW_TOP_LEFT),
        "gas-station-off-outline" => Some(icons::GAS_STATION_OFF_OUTLINE),
        "ufo" => Some(icons::UFO),
        "firewire" => Some(icons::FIREWIRE),
        "email-search-outline" => Some(icons::EMAIL_SEARCH_OUTLINE),
        "bus-articulated-end" => Some(icons::BUS_ARTICULATED_END),
        "tooltip" => Some(icons::TOOLTIP),
        "laptop-off" => Some(icons::LAPTOP_OFF),
        "umbrella-beach" => Some(icons::UMBRELLA_BEACH),
        "order-alphabetical-descending" => Some(icons::ORDER_ALPHABETICAL_DESCENDING),
        "code-parentheses" => Some(icons::CODE_PARENTHESES),
        "puzzle-heart" => Some(icons::PUZZLE_HEART),
        "water-plus-outline" => Some(icons::WATER_PLUS_OUTLINE),
        _ => None,
    }
}
