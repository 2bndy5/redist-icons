// This file was generated. DO NOT EDIT.
use crate::{Icon, icons};

#[cfg(feature = "pyo3")]
use pyo3::exceptions::PyDeprecationWarning;

#[cfg(feature = "pyo3")]
use pyo3::prelude::*;

pub(super) fn find_part_15(#[cfg(feature = "pyo3")] py: Python, slug: &str) -> Option<Icon> {
    match slug {
        "emoticon-plus-outline" => Some(icons::EMOTICON_PLUS_OUTLINE),
        #[allow(deprecated)]
        "google-circles-communities" => {
            #[cfg(feature = "pyo3")]
            {
                PyDeprecationWarning::new_err(
                    "The icon 'google-circles-communities' is deprecated.",
                )
                .print(py);
            }
            Some(icons::GOOGLE_CIRCLES_COMMUNITIES)
        }
        "keyboard-f7" => Some(icons::KEYBOARD_F7),
        "close-circle" => Some(icons::CLOSE_CIRCLE),
        "chip" => Some(icons::CHIP),
        "folder-plus-outline" => Some(icons::FOLDER_PLUS_OUTLINE),
        "movie-minus-outline" => Some(icons::MOVIE_MINUS_OUTLINE),
        "arrow-right-bold-circle-outline" => Some(icons::ARROW_RIGHT_BOLD_CIRCLE_OUTLINE),
        "sale" => Some(icons::SALE),
        "invoice-text-arrow-left-outline" => Some(icons::INVOICE_TEXT_ARROW_LEFT_OUTLINE),
        "pier" => Some(icons::PIER),
        "timer" => Some(icons::TIMER),
        "router-wireless" => Some(icons::ROUTER_WIRELESS),
        "relation-zero-or-one-to-many" => Some(icons::RELATION_ZERO_OR_ONE_TO_MANY),
        "football" => Some(icons::FOOTBALL),
        "email-lock-outline" => Some(icons::EMAIL_LOCK_OUTLINE),
        "subdirectory-arrow-right" => Some(icons::SUBDIRECTORY_ARROW_RIGHT),
        "pier-crane" => Some(icons::PIER_CRANE),
        "horizontal-rotate-clockwise" => Some(icons::HORIZONTAL_ROTATE_CLOCKWISE),
        "flask-empty-off" => Some(icons::FLASK_EMPTY_OFF),
        "information-variant-box" => Some(icons::INFORMATION_VARIANT_BOX),
        "calendar-collapse-horizontal" => Some(icons::CALENDAR_COLLAPSE_HORIZONTAL),
        "copyright" => Some(icons::COPYRIGHT),
        "arrow-all" => Some(icons::ARROW_ALL),
        "chart-line-stacked" => Some(icons::CHART_LINE_STACKED),
        "badge-account-alert-outline" => Some(icons::BADGE_ACCOUNT_ALERT_OUTLINE),
        "lock-open-variant" => Some(icons::LOCK_OPEN_VARIANT),
        "map-marker-multiple" => Some(icons::MAP_MARKER_MULTIPLE),
        "smart-card-reader" => Some(icons::SMART_CARD_READER),
        "airplane-off" => Some(icons::AIRPLANE_OFF),
        "ceiling-light-multiple-outline" => Some(icons::CEILING_LIGHT_MULTIPLE_OUTLINE),
        "progress-helper" => Some(icons::PROGRESS_HELPER),
        "card-plus-outline" => Some(icons::CARD_PLUS_OUTLINE),
        "timer-check" => Some(icons::TIMER_CHECK),
        "beer-outline" => Some(icons::BEER_OUTLINE),
        "folder-eye-outline" => Some(icons::FOLDER_EYE_OUTLINE),
        "code-block-parentheses" => Some(icons::CODE_BLOCK_PARENTHESES),
        "distribute-vertical-center" => Some(icons::DISTRIBUTE_VERTICAL_CENTER),
        "shield-moon-outline" => Some(icons::SHIELD_MOON_OUTLINE),
        "message-off" => Some(icons::MESSAGE_OFF),
        "barrel-outline" => Some(icons::BARREL_OUTLINE),
        "account-network-off-outline" => Some(icons::ACCOUNT_NETWORK_OFF_OUTLINE),
        "invoice-text-outline" => Some(icons::INVOICE_TEXT_OUTLINE),
        "tag-hidden" => Some(icons::TAG_HIDDEN),
        "frequently-asked-questions" => Some(icons::FREQUENTLY_ASKED_QUESTIONS),
        "signal-distance-variant" => Some(icons::SIGNAL_DISTANCE_VARIANT),
        "face-woman-profile" => Some(icons::FACE_WOMAN_PROFILE),
        "flip-to-front" => Some(icons::FLIP_TO_FRONT),
        "account-tie" => Some(icons::ACCOUNT_TIE),
        "file-table-box-multiple" => Some(icons::FILE_TABLE_BOX_MULTIPLE),
        "numeric-1" => Some(icons::NUMERIC_1),
        "music-circle" => Some(icons::MUSIC_CIRCLE),
        "umbrella-beach-outline" => Some(icons::UMBRELLA_BEACH_OUTLINE),
        "camera-party-mode" => Some(icons::CAMERA_PARTY_MODE),
        "contrast" => Some(icons::CONTRAST),
        "emoticon-frown" => Some(icons::EMOTICON_FROWN),
        "car-light-alert" => Some(icons::CAR_LIGHT_ALERT),
        "battery" => Some(icons::BATTERY),
        "scoreboard" => Some(icons::SCOREBOARD),
        "mailbox" => Some(icons::MAILBOX),
        "bow-arrow" => Some(icons::BOW_ARROW),
        "whistle" => Some(icons::WHISTLE),
        "pencil-minus" => Some(icons::PENCIL_MINUS),
        "golf-cart" => Some(icons::GOLF_CART),
        "chevron-right-circle-outline" => Some(icons::CHEVRON_RIGHT_CIRCLE_OUTLINE),
        "table-account" => Some(icons::TABLE_ACCOUNT),
        "ray-start" => Some(icons::RAY_START),
        "archive-eye" => Some(icons::ARCHIVE_EYE),
        "volume-vibrate" => Some(icons::VOLUME_VIBRATE),
        "message-image" => Some(icons::MESSAGE_IMAGE),
        "cloud-print-outline" => Some(icons::CLOUD_PRINT_OUTLINE),
        "calendar-end" => Some(icons::CALENDAR_END),
        "radioactive-circle-outline" => Some(icons::RADIOACTIVE_CIRCLE_OUTLINE),
        "folder" => Some(icons::FOLDER),
        "heart-minus" => Some(icons::HEART_MINUS),
        "map-marker-off-outline" => Some(icons::MAP_MARKER_OFF_OUTLINE),
        "dice-3" => Some(icons::DICE_3),
        "leaf-circle-outline" => Some(icons::LEAF_CIRCLE_OUTLINE),
        "signal-3g" => Some(icons::SIGNAL_3G),
        "doctor" => Some(icons::DOCTOR),
        "newspaper-plus" => Some(icons::NEWSPAPER_PLUS),
        "domain-plus" => Some(icons::DOMAIN_PLUS),
        "drag-horizontal-variant" => Some(icons::DRAG_HORIZONTAL_VARIANT),
        #[allow(deprecated)]
        "graphql" => {
            #[cfg(feature = "pyo3")]
            {
                PyDeprecationWarning::new_err("The icon 'graphql' is deprecated.").print(py);
            }
            Some(icons::GRAPHQL)
        }
        "flash" => Some(icons::FLASH),
        "beta" => Some(icons::BETA),
        "battery-clock" => Some(icons::BATTERY_CLOCK),
        "lan-disconnect" => Some(icons::LAN_DISCONNECT),
        "battery-check-outline" => Some(icons::BATTERY_CHECK_OUTLINE),
        "numeric-3-box-multiple" => Some(icons::NUMERIC_3_BOX_MULTIPLE),
        "cards-playing-heart" => Some(icons::CARDS_PLAYING_HEART),
        "kettle-alert" => Some(icons::KETTLE_ALERT),
        "truck-alert" => Some(icons::TRUCK_ALERT),
        "file" => Some(icons::FILE),
        "volcano" => Some(icons::VOLCANO),
        #[allow(deprecated)]
        "microsoft-onenote" => {
            #[cfg(feature = "pyo3")]
            {
                PyDeprecationWarning::new_err("The icon 'microsoft-onenote' is deprecated.")
                    .print(py);
            }
            Some(icons::MICROSOFT_ONENOTE)
        }
        "cash-minus" => Some(icons::CASH_MINUS),
        "airplane-cog" => Some(icons::AIRPLANE_COG),
        "tooltip-edit-outline" => Some(icons::TOOLTIP_EDIT_OUTLINE),
        "wave-undercurrent" => Some(icons::WAVE_UNDERCURRENT),
        "account-multiple-plus-outline" => Some(icons::ACCOUNT_MULTIPLE_PLUS_OUTLINE),
        "align-horizontal-left" => Some(icons::ALIGN_HORIZONTAL_LEFT),
        "numeric-8-box-multiple" => Some(icons::NUMERIC_8_BOX_MULTIPLE),
        "ornament-variant" => Some(icons::ORNAMENT_VARIANT),
        #[allow(deprecated)]
        "vimeo" => {
            #[cfg(feature = "pyo3")]
            {
                PyDeprecationWarning::new_err("The icon 'vimeo' is deprecated.").print(py);
            }
            Some(icons::VIMEO)
        }
        "snowflake-alert" => Some(icons::SNOWFLAKE_ALERT),
        "barcode" => Some(icons::BARCODE),
        "wall-sconce-round-variant-outline" => Some(icons::WALL_SCONCE_ROUND_VARIANT_OUTLINE),
        "format-textbox" => Some(icons::FORMAT_TEXTBOX),
        "motorbike" => Some(icons::MOTORBIKE),
        "hexagon-slice-2" => Some(icons::HEXAGON_SLICE_2),
        "cards-playing-spade-multiple" => Some(icons::CARDS_PLAYING_SPADE_MULTIPLE),
        "remote-off" => Some(icons::REMOTE_OFF),
        "fountain-pen" => Some(icons::FOUNTAIN_PEN),
        "cloud-arrow-left-outline" => Some(icons::CLOUD_ARROW_LEFT_OUTLINE),
        "heart-settings" => Some(icons::HEART_SETTINGS),
        #[allow(deprecated)]
        "waze" => {
            #[cfg(feature = "pyo3")]
            {
                PyDeprecationWarning::new_err("The icon 'waze' is deprecated.").print(py);
            }
            Some(icons::WAZE)
        }
        "car-battery" => Some(icons::CAR_BATTERY),
        "replay" => Some(icons::REPLAY),
        "stool-outline" => Some(icons::STOOL_OUTLINE),
        "hand-wave-outline" => Some(icons::HAND_WAVE_OUTLINE),
        "folder-table-outline" => Some(icons::FOLDER_TABLE_OUTLINE),
        "movie-open-off" => Some(icons::MOVIE_OPEN_OFF),
        "tag-arrow-right-outline" => Some(icons::TAG_ARROW_RIGHT_OUTLINE),
        "tree-outline" => Some(icons::TREE_OUTLINE),
        "border-inside" => Some(icons::BORDER_INSIDE),
        "account-card" => Some(icons::ACCOUNT_CARD),
        "backburger" => Some(icons::BACKBURGER),
        "format-letter-case-lower" => Some(icons::FORMAT_LETTER_CASE_LOWER),
        #[allow(deprecated)]
        "polymer" => {
            #[cfg(feature = "pyo3")]
            {
                PyDeprecationWarning::new_err("The icon 'polymer' is deprecated.").print(py);
            }
            Some(icons::POLYMER)
        }
        "select-all" => Some(icons::SELECT_ALL),
        "arrow-down-circle" => Some(icons::ARROW_DOWN_CIRCLE),
        "folder-pound" => Some(icons::FOLDER_POUND),
        "vibrate-off" => Some(icons::VIBRATE_OFF),
        "tooth" => Some(icons::TOOTH),
        "lightbulb-fluorescent-tube-outline" => Some(icons::LIGHTBULB_FLUORESCENT_TUBE_OUTLINE),
        "sticker-minus-outline" => Some(icons::STICKER_MINUS_OUTLINE),
        "view-day" => Some(icons::VIEW_DAY),
        "credit-card-remove-outline" => Some(icons::CREDIT_CARD_REMOVE_OUTLINE),
        "speaker-play" => Some(icons::SPEAKER_PLAY),
        #[allow(deprecated)]
        "zigbee" => {
            #[cfg(feature = "pyo3")]
            {
                PyDeprecationWarning::new_err("The icon 'zigbee' is deprecated.").print(py);
            }
            Some(icons::ZIGBEE)
        }
        "fridge-industrial-outline" => Some(icons::FRIDGE_INDUSTRIAL_OUTLINE),
        "basket-check-outline" => Some(icons::BASKET_CHECK_OUTLINE),
        "source-commit-start" => Some(icons::SOURCE_COMMIT_START),
        "wifi-alert" => Some(icons::WIFI_ALERT),
        #[allow(deprecated)]
        "stackpath" => {
            #[cfg(feature = "pyo3")]
            {
                PyDeprecationWarning::new_err("The icon 'stackpath' is deprecated.").print(py);
            }
            Some(icons::STACKPATH)
        }
        "text-shadow" => Some(icons::TEXT_SHADOW),
        "image-area" => Some(icons::IMAGE_AREA),
        "numeric-8-box-outline" => Some(icons::NUMERIC_8_BOX_OUTLINE),
        "relative-scale" => Some(icons::RELATIVE_SCALE),
        "timer-lock" => Some(icons::TIMER_LOCK),
        "view-dashboard-variant" => Some(icons::VIEW_DASHBOARD_VARIANT),
        "compare-horizontal" => Some(icons::COMPARE_HORIZONTAL),
        "scale-bathroom" => Some(icons::SCALE_BATHROOM),
        "weather-partly-lightning" => Some(icons::WEATHER_PARTLY_LIGHTNING),
        "math-integral" => Some(icons::MATH_INTEGRAL),
        "file-restore" => Some(icons::FILE_RESTORE),
        "invoice-text-minus" => Some(icons::INVOICE_TEXT_MINUS),
        "raw" => Some(icons::RAW),
        "gesture-swipe-up" => Some(icons::GESTURE_SWIPE_UP),
        "menu-up" => Some(icons::MENU_UP),
        "bookmark-multiple" => Some(icons::BOOKMARK_MULTIPLE),
        "ice-pop" => Some(icons::ICE_POP),
        "sort" => Some(icons::SORT),
        "arrow-top-right-bold-outline" => Some(icons::ARROW_TOP_RIGHT_BOLD_OUTLINE),
        "truck-minus-outline" => Some(icons::TRUCK_MINUS_OUTLINE),
        "cog-off-outline" => Some(icons::COG_OFF_OUTLINE),
        "resize-bottom-right" => Some(icons::RESIZE_BOTTOM_RIGHT),
        "cash-100" => Some(icons::CASH_100),
        "home-floor-0" => Some(icons::HOME_FLOOR_0),
        "folder-zip" => Some(icons::FOLDER_ZIP),
        "toy-brick" => Some(icons::TOY_BRICK),
        "car-search-outline" => Some(icons::CAR_SEARCH_OUTLINE),
        "signal-cellular-outline" => Some(icons::SIGNAL_CELLULAR_OUTLINE),
        "account-wrench" => Some(icons::ACCOUNT_WRENCH),
        "alert-minus-outline" => Some(icons::ALERT_MINUS_OUTLINE),
        "message-arrow-left" => Some(icons::MESSAGE_ARROW_LEFT),
        "notebook" => Some(icons::NOTEBOOK),
        "feather" => Some(icons::FEATHER),
        "text-box-multiple-outline" => Some(icons::TEXT_BOX_MULTIPLE_OUTLINE),
        "gesture-swipe-vertical" => Some(icons::GESTURE_SWIPE_VERTICAL),
        "numeric-6" => Some(icons::NUMERIC_6),
        "excavator" => Some(icons::EXCAVATOR),
        "advertisements-off" => Some(icons::ADVERTISEMENTS_OFF),
        "timer-music-outline" => Some(icons::TIMER_MUSIC_OUTLINE),
        "key-change" => Some(icons::KEY_CHANGE),
        "led-off" => Some(icons::LED_OFF),
        "folder-search" => Some(icons::FOLDER_SEARCH),
        "sausage-off" => Some(icons::SAUSAGE_OFF),
        #[allow(deprecated)]
        "language-lua" => {
            #[cfg(feature = "pyo3")]
            {
                PyDeprecationWarning::new_err("The icon 'language-lua' is deprecated.").print(py);
            }
            Some(icons::LANGUAGE_LUA)
        }
        "network-off-outline" => Some(icons::NETWORK_OFF_OUTLINE),
        "cookie-lock-outline" => Some(icons::COOKIE_LOCK_OUTLINE),
        "anvil" => Some(icons::ANVIL),
        "eye-remove" => Some(icons::EYE_REMOVE),
        "server-network-off" => Some(icons::SERVER_NETWORK_OFF),
        "arrow-u-up-right" => Some(icons::ARROW_U_UP_RIGHT),
        "key-alert" => Some(icons::KEY_ALERT),
        "brush-variant" => Some(icons::BRUSH_VARIANT),
        "landslide" => Some(icons::LANDSLIDE),
        "note-edit-outline" => Some(icons::NOTE_EDIT_OUTLINE),
        _ => None,
    }
}
