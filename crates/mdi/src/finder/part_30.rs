// This file was generated. DO NOT EDIT.
use crate::{Icon, icons};

#[cfg(feature = "pyo3")]
use pyo3::exceptions::PyDeprecationWarning;

#[cfg(feature = "pyo3")]
use pyo3::prelude::*;

pub(super) fn find_part_30(#[cfg(feature = "pyo3")] py: Python, slug: &str) -> Option<Icon> {
    match slug {
        "basket-plus" => Some(icons::BASKET_PLUS),
        "file-compare" => Some(icons::FILE_COMPARE),
        "pin" => Some(icons::PIN),
        "sort-alphabetical-descending" => Some(icons::SORT_ALPHABETICAL_DESCENDING),
        "battery-charging-wireless-20" => Some(icons::BATTERY_CHARGING_WIRELESS_20),
        "book-music-outline" => Some(icons::BOOK_MUSIC_OUTLINE),
        "head-question" => Some(icons::HEAD_QUESTION),
        "cylinder" => Some(icons::CYLINDER),
        "cow-off" => Some(icons::COW_OFF),
        "view-list-outline" => Some(icons::VIEW_LIST_OUTLINE),
        "eyedropper-plus" => Some(icons::EYEDROPPER_PLUS),
        "gate-alert" => Some(icons::GATE_ALERT),
        "fast-forward-30" => Some(icons::FAST_FORWARD_30),
        #[allow(deprecated)]
        "git" => {
            #[cfg(feature = "pyo3")]
            {
                PyDeprecationWarning::new_err("The icon 'git' is deprecated.").print(py);
            }
            Some(icons::GIT)
        }
        "human-female-female-child" => Some(icons::HUMAN_FEMALE_FEMALE_CHILD),
        "music-accidental-sharp" => Some(icons::MUSIC_ACCIDENTAL_SHARP),
        "numeric-5-box-multiple" => Some(icons::NUMERIC_5_BOX_MULTIPLE),
        "file-key-outline" => Some(icons::FILE_KEY_OUTLINE),
        "numeric-1-box-outline" => Some(icons::NUMERIC_1_BOX_OUTLINE),
        "qrcode-plus" => Some(icons::QRCODE_PLUS),
        "glass-flute" => Some(icons::GLASS_FLUTE),
        "smart-card-off" => Some(icons::SMART_CARD_OFF),
        #[allow(deprecated)]
        "snapchat" => {
            #[cfg(feature = "pyo3")]
            {
                PyDeprecationWarning::new_err("The icon 'snapchat' is deprecated.").print(py);
            }
            Some(icons::SNAPCHAT)
        }
        "eye-lock-outline" => Some(icons::EYE_LOCK_OUTLINE),
        "file-code-outline" => Some(icons::FILE_CODE_OUTLINE),
        "music-note-minus" => Some(icons::MUSIC_NOTE_MINUS),
        "book-cog-outline" => Some(icons::BOOK_COG_OUTLINE),
        "border-radius" => Some(icons::BORDER_RADIUS),
        "lightbulb-outline" => Some(icons::LIGHTBULB_OUTLINE),
        "backspace" => Some(icons::BACKSPACE),
        "headset" => Some(icons::HEADSET),
        "view-grid-compact" => Some(icons::VIEW_GRID_COMPACT),
        "pan-bottom-right" => Some(icons::PAN_BOTTOM_RIGHT),
        "truck-check" => Some(icons::TRUCK_CHECK),
        "sim-alert-outline" => Some(icons::SIM_ALERT_OUTLINE),
        "layers-search-outline" => Some(icons::LAYERS_SEARCH_OUTLINE),
        "set-center-right" => Some(icons::SET_CENTER_RIGHT),
        "door-closed-cancel" => Some(icons::DOOR_CLOSED_CANCEL),
        "radiobox-blank" => Some(icons::RADIOBOX_BLANK),
        "car-shift-pattern" => Some(icons::CAR_SHIFT_PATTERN),
        "latitude" => Some(icons::LATITUDE),
        #[allow(deprecated)]
        "microsoft-azure-devops" => {
            #[cfg(feature = "pyo3")]
            {
                PyDeprecationWarning::new_err("The icon 'microsoft-azure-devops' is deprecated.")
                    .print(py);
            }
            Some(icons::MICROSOFT_AZURE_DEVOPS)
        }
        "arrow-right-circle-outline" => Some(icons::ARROW_RIGHT_CIRCLE_OUTLINE),
        "picture-in-picture-bottom-right" => Some(icons::PICTURE_IN_PICTURE_BOTTOM_RIGHT),
        "package-variant-closed" => Some(icons::PACKAGE_VARIANT_CLOSED),
        "arrow-down-right-bold" => Some(icons::ARROW_DOWN_RIGHT_BOLD),
        "ceiling-light-outline" => Some(icons::CEILING_LIGHT_OUTLINE),
        "table-arrow-down" => Some(icons::TABLE_ARROW_DOWN),
        "tractor" => Some(icons::TRACTOR),
        "power-plug-battery-outline" => Some(icons::POWER_PLUG_BATTERY_OUTLINE),
        "land-plots-circle" => Some(icons::LAND_PLOTS_CIRCLE),
        "barcode-scan" => Some(icons::BARCODE_SCAN),
        "home-clock-outline" => Some(icons::HOME_CLOCK_OUTLINE),
        "ev-plug-type2" => Some(icons::EV_PLUG_TYPE2),
        "briefcase-arrow-up-down" => Some(icons::BRIEFCASE_ARROW_UP_DOWN),
        "cookie-off-outline" => Some(icons::COOKIE_OFF_OUTLINE),
        "bus-electric" => Some(icons::BUS_ELECTRIC),
        "bluetooth-settings" => Some(icons::BLUETOOTH_SETTINGS),
        "file-account-outline" => Some(icons::FILE_ACCOUNT_OUTLINE),
        "axis-x-rotate-clockwise" => Some(icons::AXIS_X_ROTATE_CLOCKWISE),
        "fire-hydrant-alert" => Some(icons::FIRE_HYDRANT_ALERT),
        "unfold-less-vertical" => Some(icons::UNFOLD_LESS_VERTICAL),
        "thermometer-probe-off" => Some(icons::THERMOMETER_PROBE_OFF),
        "emoticon-plus" => Some(icons::EMOTICON_PLUS),
        "hand-pointing-right" => Some(icons::HAND_POINTING_RIGHT),
        "calendar-heart-outline" => Some(icons::CALENDAR_HEART_OUTLINE),
        "keyboard-settings-outline" => Some(icons::KEYBOARD_SETTINGS_OUTLINE),
        "wiper" => Some(icons::WIPER),
        "food-apple" => Some(icons::FOOD_APPLE),
        "emoticon-angry" => Some(icons::EMOTICON_ANGRY),
        "ev-plug-type1" => Some(icons::EV_PLUG_TYPE1),
        "glass-wine" => Some(icons::GLASS_WINE),
        "pencil" => Some(icons::PENCIL),
        "gate" => Some(icons::GATE),
        "human-capacity-decrease" => Some(icons::HUMAN_CAPACITY_DECREASE),
        "target-account" => Some(icons::TARGET_ACCOUNT),
        "emoticon-lol-outline" => Some(icons::EMOTICON_LOL_OUTLINE),
        "alpha-a" => Some(icons::ALPHA_A),
        "receipt-text-arrow-left" => Some(icons::RECEIPT_TEXT_ARROW_LEFT),
        "alpha-w" => Some(icons::ALPHA_W),
        "water-sync" => Some(icons::WATER_SYNC),
        "bus-wrench" => Some(icons::BUS_WRENCH),
        "water-opacity" => Some(icons::WATER_OPACITY),
        "robot-outline" => Some(icons::ROBOT_OUTLINE),
        "folder-play" => Some(icons::FOLDER_PLAY),
        "trash-can" => Some(icons::TRASH_CAN),
        "camera-burst" => Some(icons::CAMERA_BURST),
        "drag" => Some(icons::DRAG),
        "boomerang" => Some(icons::BOOMERANG),
        "magnify-remove-cursor" => Some(icons::MAGNIFY_REMOVE_CURSOR),
        "boom-gate-outline" => Some(icons::BOOM_GATE_OUTLINE),
        "lock-open" => Some(icons::LOCK_OPEN),
        "help-box-outline" => Some(icons::HELP_BOX_OUTLINE),
        "close-box-outline" => Some(icons::CLOSE_BOX_OUTLINE),
        "mace" => Some(icons::MACE),
        "inbox-multiple" => Some(icons::INBOX_MULTIPLE),
        "table-merge-cells" => Some(icons::TABLE_MERGE_CELLS),
        "heart-settings-outline" => Some(icons::HEART_SETTINGS_OUTLINE),
        "view-carousel-outline" => Some(icons::VIEW_CAROUSEL_OUTLINE),
        "deathly-hallows" => Some(icons::DEATHLY_HALLOWS),
        "alpha-u" => Some(icons::ALPHA_U),
        "cloud-remove" => Some(icons::CLOUD_REMOVE),
        "account-plus" => Some(icons::ACCOUNT_PLUS),
        "usb" => Some(icons::USB),
        "comment-search" => Some(icons::COMMENT_SEARCH),
        "printer-pos-remove-outline" => Some(icons::PRINTER_POS_REMOVE_OUTLINE),
        "application-variable-outline" => Some(icons::APPLICATION_VARIABLE_OUTLINE),
        "toaster-off" => Some(icons::TOASTER_OFF),
        "octagram-minus" => Some(icons::OCTAGRAM_MINUS),
        "format-vertical-align-bottom" => Some(icons::FORMAT_VERTICAL_ALIGN_BOTTOM),
        "dome-light" => Some(icons::DOME_LIGHT),
        "network" => Some(icons::NETWORK),
        "smoke-detector-off" => Some(icons::SMOKE_DETECTOR_OFF),
        "nuke" => Some(icons::NUKE),
        "car-brake-fluid-level" => Some(icons::CAR_BRAKE_FLUID_LEVEL),
        "earth-box-remove" => Some(icons::EARTH_BOX_REMOVE),
        "run-fast" => Some(icons::RUN_FAST),
        "file-document-remove-outline" => Some(icons::FILE_DOCUMENT_REMOVE_OUTLINE),
        "egg-easter" => Some(icons::EGG_EASTER),
        #[allow(deprecated)]
        "apache-kafka" => {
            #[cfg(feature = "pyo3")]
            {
                PyDeprecationWarning::new_err("The icon 'apache-kafka' is deprecated.").print(py);
            }
            Some(icons::APACHE_KAFKA)
        }
        "ray-end" => Some(icons::RAY_END),
        "format-float-left" => Some(icons::FORMAT_FLOAT_LEFT),
        "comment-arrow-right" => Some(icons::COMMENT_ARROW_RIGHT),
        "clipboard-list-outline" => Some(icons::CLIPBOARD_LIST_OUTLINE),
        "office-building-plus" => Some(icons::OFFICE_BUILDING_PLUS),
        "hockey-sticks" => Some(icons::HOCKEY_STICKS),
        "stethoscope" => Some(icons::STETHOSCOPE),
        "math-sin" => Some(icons::MATH_SIN),
        "less-than" => Some(icons::LESS_THAN),
        "emoticon-excited-outline" => Some(icons::EMOTICON_EXCITED_OUTLINE),
        "dna" => Some(icons::DNA),
        "lifebuoy" => Some(icons::LIFEBUOY),
        "key-wireless" => Some(icons::KEY_WIRELESS),
        "skip-next-circle-outline" => Some(icons::SKIP_NEXT_CIRCLE_OUTLINE),
        "receipt-clock" => Some(icons::RECEIPT_CLOCK),
        "chart-timeline-variant" => Some(icons::CHART_TIMELINE_VARIANT),
        "bee-flower" => Some(icons::BEE_FLOWER),
        "repeat-once" => Some(icons::REPEAT_ONCE),
        "arrow-down-circle-outline" => Some(icons::ARROW_DOWN_CIRCLE_OUTLINE),
        "sim" => Some(icons::SIM),
        "bookmark-box-multiple" => Some(icons::BOOKMARK_BOX_MULTIPLE),
        "map-marker-plus-outline" => Some(icons::MAP_MARKER_PLUS_OUTLINE),
        "surround-sound-7-1" => Some(icons::SURROUND_SOUND_7_1),
        "shield-refresh" => Some(icons::SHIELD_REFRESH),
        #[allow(deprecated)]
        "minecraft" => {
            #[cfg(feature = "pyo3")]
            {
                PyDeprecationWarning::new_err("The icon 'minecraft' is deprecated.").print(py);
            }
            Some(icons::MINECRAFT)
        }
        "robot-industrial-outline" => Some(icons::ROBOT_INDUSTRIAL_OUTLINE),
        "account-key-outline" => Some(icons::ACCOUNT_KEY_OUTLINE),
        "briefcase-remove" => Some(icons::BRIEFCASE_REMOVE),
        "message-minus" => Some(icons::MESSAGE_MINUS),
        "cards-heart-outline" => Some(icons::CARDS_HEART_OUTLINE),
        "map-marker-check" => Some(icons::MAP_MARKER_CHECK),
        "account-card-outline" => Some(icons::ACCOUNT_CARD_OUTLINE),
        #[allow(deprecated)]
        "reddit" => {
            #[cfg(feature = "pyo3")]
            {
                PyDeprecationWarning::new_err("The icon 'reddit' is deprecated.").print(py);
            }
            Some(icons::REDDIT)
        }
        "camera-switch" => Some(icons::CAMERA_SWITCH),
        "shield-bug" => Some(icons::SHIELD_BUG),
        "battery-60" => Some(icons::BATTERY_60),
        "monitor-screenshot" => Some(icons::MONITOR_SCREENSHOT),
        "brightness-percent" => Some(icons::BRIGHTNESS_PERCENT),
        "clock-time-five-outline" => Some(icons::CLOCK_TIME_FIVE_OUTLINE),
        #[allow(deprecated)]
        "pinterest" => {
            #[cfg(feature = "pyo3")]
            {
                PyDeprecationWarning::new_err("The icon 'pinterest' is deprecated.").print(py);
            }
            Some(icons::PINTEREST)
        }
        "transfer-left" => Some(icons::TRANSFER_LEFT),
        "sort-clock-descending" => Some(icons::SORT_CLOCK_DESCENDING),
        "car-light-high" => Some(icons::CAR_LIGHT_HIGH),
        "car-search" => Some(icons::CAR_SEARCH),
        "room-service" => Some(icons::ROOM_SERVICE),
        "jeepney" => Some(icons::JEEPNEY),
        "decimal" => Some(icons::DECIMAL),
        "alpha-s-box" => Some(icons::ALPHA_S_BOX),
        "alpha-f-box-outline" => Some(icons::ALPHA_F_BOX_OUTLINE),
        "printer-3d-nozzle-heat-outline" => Some(icons::PRINTER_3D_NOZZLE_HEAT_OUTLINE),
        "arrow-u-right-top-bold" => Some(icons::ARROW_U_RIGHT_TOP_BOLD),
        "tsunami" => Some(icons::TSUNAMI),
        "brightness-7" => Some(icons::BRIGHTNESS_7),
        "battery-alert-variant" => Some(icons::BATTERY_ALERT_VARIANT),
        "timer-cog-outline" => Some(icons::TIMER_COG_OUTLINE),
        "code-equal" => Some(icons::CODE_EQUAL),
        "label-off" => Some(icons::LABEL_OFF),
        "bookshelf" => Some(icons::BOOKSHELF),
        "compass-off" => Some(icons::COMPASS_OFF),
        "texture-box" => Some(icons::TEXTURE_BOX),
        #[allow(deprecated)]
        "kubernetes" => {
            #[cfg(feature = "pyo3")]
            {
                PyDeprecationWarning::new_err("The icon 'kubernetes' is deprecated.").print(py);
            }
            Some(icons::KUBERNETES)
        }
        "timer-alert" => Some(icons::TIMER_ALERT),
        "playlist-star" => Some(icons::PLAYLIST_STAR),
        "home-heart" => Some(icons::HOME_HEART),
        "basket-plus-outline" => Some(icons::BASKET_PLUS_OUTLINE),
        "checkbox-marked-circle-auto-outline" => Some(icons::CHECKBOX_MARKED_CIRCLE_AUTO_OUTLINE),
        "theater" => Some(icons::THEATER),
        "lock-open-variant-outline" => Some(icons::LOCK_OPEN_VARIANT_OUTLINE),
        "car-emergency" => Some(icons::CAR_EMERGENCY),
        "book-play-outline" => Some(icons::BOOK_PLAY_OUTLINE),
        "head-dots-horizontal" => Some(icons::HEAD_DOTS_HORIZONTAL),
        "numeric" => Some(icons::NUMERIC),
        "book-open" => Some(icons::BOOK_OPEN),
        "application-braces" => Some(icons::APPLICATION_BRACES),
        "card-account-phone" => Some(icons::CARD_ACCOUNT_PHONE),
        "book-plus-multiple" => Some(icons::BOOK_PLUS_MULTIPLE),
        "database" => Some(icons::DATABASE),
        "beaker-check-outline" => Some(icons::BEAKER_CHECK_OUTLINE),
        "tab-unselected" => Some(icons::TAB_UNSELECTED),
        "home-sound-in-outline" => Some(icons::HOME_SOUND_IN_OUTLINE),
        _ => None,
    }
}
