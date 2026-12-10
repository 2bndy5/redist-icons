// This file was generated. DO NOT EDIT.
use crate::{Icon, icons};

#[cfg(feature = "pyo3")]
use pyo3::exceptions::PyDeprecationWarning;

#[cfg(feature = "pyo3")]
use pyo3::prelude::*;

pub(super) fn find_part_6(#[cfg(feature = "pyo3")] py: Python, slug: &str) -> Option<Icon> {
    match slug {
        "comment-flash-outline" => Some(icons::COMMENT_FLASH_OUTLINE),
        "image-album" => Some(icons::IMAGE_ALBUM),
        "cash-fast" => Some(icons::CASH_FAST),
        "wifi-minus" => Some(icons::WIFI_MINUS),
        "swap-vertical" => Some(icons::SWAP_VERTICAL),
        "head-plus-outline" => Some(icons::HEAD_PLUS_OUTLINE),
        "invoice-send" => Some(icons::INVOICE_SEND),
        "table-clock" => Some(icons::TABLE_CLOCK),
        "printer-pos-sync-outline" => Some(icons::PRINTER_POS_SYNC_OUTLINE),
        "assistant" => Some(icons::ASSISTANT),
        "hand-front-left-outline" => Some(icons::HAND_FRONT_LEFT_OUTLINE),
        "volume-equal" => Some(icons::VOLUME_EQUAL),
        #[allow(deprecated)]
        "google-street-view" => {
            #[cfg(feature = "pyo3")]
            {
                PyDeprecationWarning::new_err("The icon 'google-street-view' is deprecated.")
                    .print(py);
            }
            Some(icons::GOOGLE_STREET_VIEW)
        }
        "fan-clock" => Some(icons::FAN_CLOCK),
        "volume-medium" => Some(icons::VOLUME_MEDIUM),
        "download-network-outline" => Some(icons::DOWNLOAD_NETWORK_OUTLINE),
        "synagogue-outline" => Some(icons::SYNAGOGUE_OUTLINE),
        "fit-to-screen" => Some(icons::FIT_TO_SCREEN),
        "seesaw" => Some(icons::SEESAW),
        "printer-3d-nozzle" => Some(icons::PRINTER_3D_NOZZLE),
        "card-account-details-outline" => Some(icons::CARD_ACCOUNT_DETAILS_OUTLINE),
        "chess-rook" => Some(icons::CHESS_ROOK),
        "weather-snowy-rainy" => Some(icons::WEATHER_SNOWY_RAINY),
        "dip-switch" => Some(icons::DIP_SWITCH),
        "text-box-minus" => Some(icons::TEXT_BOX_MINUS),
        "elevator-passenger-outline" => Some(icons::ELEVATOR_PASSENGER_OUTLINE),
        "invoice-text-remove-outline" => Some(icons::INVOICE_TEXT_REMOVE_OUTLINE),
        "calendar-multiselect" => Some(icons::CALENDAR_MULTISELECT),
        "playlist-plus" => Some(icons::PLAYLIST_PLUS),
        "eraser" => Some(icons::ERASER),
        "percent-box-outline" => Some(icons::PERCENT_BOX_OUTLINE),
        "snowshoeing" => Some(icons::SNOWSHOEING),
        "relation-only-one-to-only-one" => Some(icons::RELATION_ONLY_ONE_TO_ONLY_ONE),
        "book-marker" => Some(icons::BOOK_MARKER),
        "message-check" => Some(icons::MESSAGE_CHECK),
        "lava-lamp" => Some(icons::LAVA_LAMP),
        "timer-edit" => Some(icons::TIMER_EDIT),
        "calendar-sync-outline" => Some(icons::CALENDAR_SYNC_OUTLINE),
        "account-check-outline" => Some(icons::ACCOUNT_CHECK_OUTLINE),
        "navigation-variant-outline" => Some(icons::NAVIGATION_VARIANT_OUTLINE),
        "car-multiple" => Some(icons::CAR_MULTIPLE),
        "sticker" => Some(icons::STICKER),
        "filter-menu-outline" => Some(icons::FILTER_MENU_OUTLINE),
        "folder-eye" => Some(icons::FOLDER_EYE),
        "butterfly" => Some(icons::BUTTERFLY),
        #[allow(deprecated)]
        "unicode" => {
            #[cfg(feature = "pyo3")]
            {
                PyDeprecationWarning::new_err("The icon 'unicode' is deprecated.").print(py);
            }
            Some(icons::UNICODE)
        }
        "server-off" => Some(icons::SERVER_OFF),
        "home-lock-open" => Some(icons::HOME_LOCK_OPEN),
        "numeric-9" => Some(icons::NUMERIC_9),
        "view-dashboard-outline" => Some(icons::VIEW_DASHBOARD_OUTLINE),
        "home-sound-out" => Some(icons::HOME_SOUND_OUT),
        "train-bus" => Some(icons::TRAIN_BUS),
        "home-silo" => Some(icons::HOME_SILO),
        "printer-pos-alert-outline" => Some(icons::PRINTER_POS_ALERT_OUTLINE),
        "sort-numeric-ascending" => Some(icons::SORT_NUMERIC_ASCENDING),
        "cash-check" => Some(icons::CASH_CHECK),
        "emoticon-poop-outline" => Some(icons::EMOTICON_POOP_OUTLINE),
        "battery-alert" => Some(icons::BATTERY_ALERT),
        "play-box-lock-outline" => Some(icons::PLAY_BOX_LOCK_OUTLINE),
        "shield-sword-outline" => Some(icons::SHIELD_SWORD_OUTLINE),
        "signal-cellular-2" => Some(icons::SIGNAL_CELLULAR_2),
        "code-brackets" => Some(icons::CODE_BRACKETS),
        "view-day-outline" => Some(icons::VIEW_DAY_OUTLINE),
        #[allow(deprecated)]
        "language-java" => {
            #[cfg(feature = "pyo3")]
            {
                PyDeprecationWarning::new_err("The icon 'language-java' is deprecated.").print(py);
            }
            Some(icons::LANGUAGE_JAVA)
        }
        "account-injury" => Some(icons::ACCOUNT_INJURY),
        "router-network" => Some(icons::ROUTER_NETWORK),
        "ferry" => Some(icons::FERRY),
        "robot-vacuum-alert" => Some(icons::ROBOT_VACUUM_ALERT),
        "rss" => Some(icons::RSS),
        "filter-cog" => Some(icons::FILTER_COG),
        "arrow-up-bold-box-outline" => Some(icons::ARROW_UP_BOLD_BOX_OUTLINE),
        "invoice-import-outline" => Some(icons::INVOICE_IMPORT_OUTLINE),
        "alpha-a-circle" => Some(icons::ALPHA_A_CIRCLE),
        "equal-box" => Some(icons::EQUAL_BOX),
        "router" => Some(icons::ROUTER),
        "network-outline" => Some(icons::NETWORK_OUTLINE),
        "archive" => Some(icons::ARCHIVE),
        "image-plus" => Some(icons::IMAGE_PLUS),
        "axis-y-rotate-clockwise" => Some(icons::AXIS_Y_ROTATE_CLOCKWISE),
        "format-list-group" => Some(icons::FORMAT_LIST_GROUP),
        "email-open-outline" => Some(icons::EMAIL_OPEN_OUTLINE),
        "movie-open-cog" => Some(icons::MOVIE_OPEN_COG),
        "comment-text-outline" => Some(icons::COMMENT_TEXT_OUTLINE),
        "magnify-minus-cursor" => Some(icons::MAGNIFY_MINUS_CURSOR),
        "notebook-remove" => Some(icons::NOTEBOOK_REMOVE),
        "sun-thermometer" => Some(icons::SUN_THERMOMETER),
        "home-variant-outline" => Some(icons::HOME_VARIANT_OUTLINE),
        "gas-cylinder" => Some(icons::GAS_CYLINDER),
        "cloud-key" => Some(icons::CLOUD_KEY),
        "lock-open-check" => Some(icons::LOCK_OPEN_CHECK),
        "image-filter-drama" => Some(icons::IMAGE_FILTER_DRAMA),
        "message-outline" => Some(icons::MESSAGE_OUTLINE),
        "relation-one-or-many-to-zero-or-one" => Some(icons::RELATION_ONE_OR_MANY_TO_ZERO_OR_ONE),
        "terrain" => Some(icons::TERRAIN),
        "phone-voip" => Some(icons::PHONE_VOIP),
        "map-marker-star" => Some(icons::MAP_MARKER_STAR),
        "battery-heart-outline" => Some(icons::BATTERY_HEART_OUTLINE),
        "filter-off-outline" => Some(icons::FILTER_OFF_OUTLINE),
        "image-size-select-small" => Some(icons::IMAGE_SIZE_SELECT_SMALL),
        "bucket-outline" => Some(icons::BUCKET_OUTLINE),
        "clock-time-eleven-outline" => Some(icons::CLOCK_TIME_ELEVEN_OUTLINE),
        "slope-downhill" => Some(icons::SLOPE_DOWNHILL),
        "diameter-variant" => Some(icons::DIAMETER_VARIANT),
        "map-outline" => Some(icons::MAP_OUTLINE),
        "television-stop" => Some(icons::TELEVISION_STOP),
        "sign-text" => Some(icons::SIGN_TEXT),
        "archive-edit" => Some(icons::ARCHIVE_EDIT),
        "pan-top-right" => Some(icons::PAN_TOP_RIGHT),
        "help-box-multiple-outline" => Some(icons::HELP_BOX_MULTIPLE_OUTLINE),
        "arrow-decision-outline" => Some(icons::ARROW_DECISION_OUTLINE),
        "train-car-hopper-full" => Some(icons::TRAIN_CAR_HOPPER_FULL),
        "image-broken-variant" => Some(icons::IMAGE_BROKEN_VARIANT),
        "timer-cancel-outline" => Some(icons::TIMER_CANCEL_OUTLINE),
        "movie-open-check-outline" => Some(icons::MOVIE_OPEN_CHECK_OUTLINE),
        #[allow(deprecated)]
        "language-swift" => {
            #[cfg(feature = "pyo3")]
            {
                PyDeprecationWarning::new_err("The icon 'language-swift' is deprecated.").print(py);
            }
            Some(icons::LANGUAGE_SWIFT)
        }
        "alpha-k-circle-outline" => Some(icons::ALPHA_K_CIRCLE_OUTLINE),
        "fire-off" => Some(icons::FIRE_OFF),
        "alert-octagon-outline" => Some(icons::ALERT_OCTAGON_OUTLINE),
        "inbox-arrow-down-outline" => Some(icons::INBOX_ARROW_DOWN_OUTLINE),
        "police-station" => Some(icons::POLICE_STATION),
        "volume-variant-off" => Some(icons::VOLUME_VARIANT_OFF),
        "camera-control" => Some(icons::CAMERA_CONTROL),
        "wizard-hat" => Some(icons::WIZARD_HAT),
        "account-music" => Some(icons::ACCOUNT_MUSIC),
        "image-area-close" => Some(icons::IMAGE_AREA_CLOSE),
        "puzzle-remove" => Some(icons::PUZZLE_REMOVE),
        "video-outline" => Some(icons::VIDEO_OUTLINE),
        "account-details" => Some(icons::ACCOUNT_DETAILS),
        "router-wireless-settings" => Some(icons::ROUTER_WIRELESS_SETTINGS),
        "battery-charging-20" => Some(icons::BATTERY_CHARGING_20),
        "clipboard-off-outline" => Some(icons::CLIPBOARD_OFF_OUTLINE),
        "decimal-comma-decrease" => Some(icons::DECIMAL_COMMA_DECREASE),
        "cards-playing-diamond-outline" => Some(icons::CARDS_PLAYING_DIAMOND_OUTLINE),
        "closed-caption-outline" => Some(icons::CLOSED_CAPTION_OUTLINE),
        "star-face" => Some(icons::STAR_FACE),
        "arrow-down-thin-circle-outline" => Some(icons::ARROW_DOWN_THIN_CIRCLE_OUTLINE),
        "hand-back-left" => Some(icons::HAND_BACK_LEFT),
        "dice-6" => Some(icons::DICE_6),
        "arrow-right-box" => Some(icons::ARROW_RIGHT_BOX),
        "emoticon-cool-outline" => Some(icons::EMOTICON_COOL_OUTLINE),
        "play-box-lock-open-outline" => Some(icons::PLAY_BOX_LOCK_OPEN_OUTLINE),
        "thermometer-plus" => Some(icons::THERMOMETER_PLUS),
        "vacuum-outline" => Some(icons::VACUUM_OUTLINE),
        "clipboard-play-outline" => Some(icons::CLIPBOARD_PLAY_OUTLINE),
        "table-lock" => Some(icons::TABLE_LOCK),
        "shuffle-disabled" => Some(icons::SHUFFLE_DISABLED),
        "playlist-minus" => Some(icons::PLAYLIST_MINUS),
        "email-off-outline" => Some(icons::EMAIL_OFF_OUTLINE),
        "flag-variant-plus" => Some(icons::FLAG_VARIANT_PLUS),
        "water-polo" => Some(icons::WATER_POLO),
        "border-left-variant" => Some(icons::BORDER_LEFT_VARIANT),
        "cog-box" => Some(icons::COG_BOX),
        "movie-off-outline" => Some(icons::MOVIE_OFF_OUTLINE),
        "text-box-edit-outline" => Some(icons::TEXT_BOX_EDIT_OUTLINE),
        "data-matrix-minus" => Some(icons::DATA_MATRIX_MINUS),
        "stadium-outline" => Some(icons::STADIUM_OUTLINE),
        "train-car-caboose" => Some(icons::TRAIN_CAR_CABOOSE),
        "vanity-light" => Some(icons::VANITY_LIGHT),
        "sort-variant" => Some(icons::SORT_VARIANT),
        "power-standby" => Some(icons::POWER_STANDBY),
        "delete-clock-outline" => Some(icons::DELETE_CLOCK_OUTLINE),
        #[allow(deprecated)]
        "instagram" => {
            #[cfg(feature = "pyo3")]
            {
                PyDeprecationWarning::new_err("The icon 'instagram' is deprecated.").print(py);
            }
            Some(icons::INSTAGRAM)
        }
        "image-lock-outline" => Some(icons::IMAGE_LOCK_OUTLINE),
        "close-outline" => Some(icons::CLOSE_OUTLINE),
        "alarm-plus" => Some(icons::ALARM_PLUS),
        "cards-variant" => Some(icons::CARDS_VARIANT),
        "spotlight" => Some(icons::SPOTLIGHT),
        "application-parentheses-outline" => Some(icons::APPLICATION_PARENTHESES_OUTLINE),
        "printer-pos-network" => Some(icons::PRINTER_POS_NETWORK),
        "hammer-sickle" => Some(icons::HAMMER_SICKLE),
        "wallet-travel" => Some(icons::WALLET_TRAVEL),
        "broadcast-off" => Some(icons::BROADCAST_OFF),
        "diving-snorkel" => Some(icons::DIVING_SNORKEL),
        "land-plots" => Some(icons::LAND_PLOTS),
        "link-plus" => Some(icons::LINK_PLUS),
        "leaf" => Some(icons::LEAF),
        "lock-off-outline" => Some(icons::LOCK_OFF_OUTLINE),
        "bell-ring-outline" => Some(icons::BELL_RING_OUTLINE),
        "turnstile" => Some(icons::TURNSTILE),
        "transmission-tower-export" => Some(icons::TRANSMISSION_TOWER_EXPORT),
        "head-minus-outline" => Some(icons::HEAD_MINUS_OUTLINE),
        "map-marker-remove-outline" => Some(icons::MAP_MARKER_REMOVE_OUTLINE),
        "chili-alert-outline" => Some(icons::CHILI_ALERT_OUTLINE),
        "briefcase-off-outline" => Some(icons::BRIEFCASE_OFF_OUTLINE),
        "backspace-reverse" => Some(icons::BACKSPACE_REVERSE),
        "relation-zero-or-many-to-zero-or-many" => {
            Some(icons::RELATION_ZERO_OR_MANY_TO_ZERO_OR_MANY)
        }
        "select-arrow-up" => Some(icons::SELECT_ARROW_UP),
        "hand-back-right" => Some(icons::HAND_BACK_RIGHT),
        "seat-individual-suite" => Some(icons::SEAT_INDIVIDUAL_SUITE),
        "minus-circle" => Some(icons::MINUS_CIRCLE),
        "radiator-disabled" => Some(icons::RADIATOR_DISABLED),
        "rhombus-medium-outline" => Some(icons::RHOMBUS_MEDIUM_OUTLINE),
        "format-title" => Some(icons::FORMAT_TITLE),
        "baby-buggy-off" => Some(icons::BABY_BUGGY_OFF),
        "car-hatchback" => Some(icons::CAR_HATCHBACK),
        "spear" => Some(icons::SPEAR),
        "note-multiple-outline" => Some(icons::NOTE_MULTIPLE_OUTLINE),
        "pig" => Some(icons::PIG),
        "glass-fragile" => Some(icons::GLASS_FRAGILE),
        #[allow(deprecated)]
        "facebook-workplace" => {
            #[cfg(feature = "pyo3")]
            {
                PyDeprecationWarning::new_err("The icon 'facebook-workplace' is deprecated.")
                    .print(py);
            }
            Some(icons::FACEBOOK_WORKPLACE)
        }
        _ => None,
    }
}
