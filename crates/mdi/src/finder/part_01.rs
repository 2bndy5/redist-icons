// This file was generated. DO NOT EDIT.
use crate::{Icon, icons};

#[cfg(feature = "pyo3")]
use pyo3::exceptions::PyDeprecationWarning;

#[cfg(feature = "pyo3")]
use pyo3::prelude::*;

pub(super) fn find_part_1(#[cfg(feature = "pyo3")] py: Python, slug: &str) -> Option<Icon> {
    match slug {
        "guitar-acoustic" => Some(icons::GUITAR_ACOUSTIC),
        "archive-check-outline" => Some(icons::ARCHIVE_CHECK_OUTLINE),
        "tower-beach" => Some(icons::TOWER_BEACH),
        "credit-card-outline" => Some(icons::CREDIT_CARD_OUTLINE),
        "weather-dust" => Some(icons::WEATHER_DUST),
        "database-arrow-down-outline" => Some(icons::DATABASE_ARROW_DOWN_OUTLINE),
        "clock-time-twelve" => Some(icons::CLOCK_TIME_TWELVE),
        "waveform" => Some(icons::WAVEFORM),
        "smart-card" => Some(icons::SMART_CARD),
        "dog" => Some(icons::DOG),
        "projector" => Some(icons::PROJECTOR),
        "wan" => Some(icons::WAN),
        "invoice-remove" => Some(icons::INVOICE_REMOVE),
        "credit-card-plus-outline" => Some(icons::CREDIT_CARD_PLUS_OUTLINE),
        "emoticon-confused" => Some(icons::EMOTICON_CONFUSED),
        "table-sync" => Some(icons::TABLE_SYNC),
        "script-text" => Some(icons::SCRIPT_TEXT),
        "menu-right" => Some(icons::MENU_RIGHT),
        "arrow-up-bold-box" => Some(icons::ARROW_UP_BOLD_BOX),
        "music-box-multiple" => Some(icons::MUSIC_BOX_MULTIPLE),
        "bookmark-box-multiple-outline" => Some(icons::BOOKMARK_BOX_MULTIPLE_OUTLINE),
        "emoticon-happy-outline" => Some(icons::EMOTICON_HAPPY_OUTLINE),
        "checkbox-multiple-marked-circle" => Some(icons::CHECKBOX_MULTIPLE_MARKED_CIRCLE),
        "menu-swap-outline" => Some(icons::MENU_SWAP_OUTLINE),
        "human-male-female" => Some(icons::HUMAN_MALE_FEMALE),
        "account-question-outline" => Some(icons::ACCOUNT_QUESTION_OUTLINE),
        "credit-card-refund" => Some(icons::CREDIT_CARD_REFUND),
        "ticket-account" => Some(icons::TICKET_ACCOUNT),
        #[allow(deprecated)]
        "facebook-gaming" => {
            #[cfg(feature = "pyo3")]
            {
                PyDeprecationWarning::new_err("The icon 'facebook-gaming' is deprecated.")
                    .print(py);
            }
            Some(icons::FACEBOOK_GAMING)
        }
        "skull-crossbones-outline" => Some(icons::SKULL_CROSSBONES_OUTLINE),
        "watch-import-variant" => Some(icons::WATCH_IMPORT_VARIANT),
        "domino-mask" => Some(icons::DOMINO_MASK),
        "flower-pollen" => Some(icons::FLOWER_POLLEN),
        "wrench-check" => Some(icons::WRENCH_CHECK),
        "minus-box-multiple-outline" => Some(icons::MINUS_BOX_MULTIPLE_OUTLINE),
        "volume-high" => Some(icons::VOLUME_HIGH),
        "palette-swatch" => Some(icons::PALETTE_SWATCH),
        "baby-bottle-outline" => Some(icons::BABY_BOTTLE_OUTLINE),
        "contain" => Some(icons::CONTAIN),
        "wheelchair-accessibility" => Some(icons::WHEELCHAIR_ACCESSIBILITY),
        "target" => Some(icons::TARGET),
        "border-all" => Some(icons::BORDER_ALL),
        "checkerboard-remove" => Some(icons::CHECKERBOARD_REMOVE),
        #[allow(deprecated)]
        "microsoft-dynamics-365" => {
            #[cfg(feature = "pyo3")]
            {
                PyDeprecationWarning::new_err("The icon 'microsoft-dynamics-365' is deprecated.")
                    .print(py);
            }
            Some(icons::MICROSOFT_DYNAMICS_365)
        }
        "clipboard-edit-outline" => Some(icons::CLIPBOARD_EDIT_OUTLINE),
        "land-rows-horizontal" => Some(icons::LAND_ROWS_HORIZONTAL),
        "cart-outline" => Some(icons::CART_OUTLINE),
        "hanger" => Some(icons::HANGER),
        "clipboard-play-multiple-outline" => Some(icons::CLIPBOARD_PLAY_MULTIPLE_OUTLINE),
        "camera-flip" => Some(icons::CAMERA_FLIP),
        "format-header-equal" => Some(icons::FORMAT_HEADER_EQUAL),
        "calendar-range-outline" => Some(icons::CALENDAR_RANGE_OUTLINE),
        "numeric-10-box-outline" => Some(icons::NUMERIC_10_BOX_OUTLINE),
        "pencil-circle-outline" => Some(icons::PENCIL_CIRCLE_OUTLINE),
        "quality-low" => Some(icons::QUALITY_LOW),
        "circle-slice-4" => Some(icons::CIRCLE_SLICE_4),
        "pool-thermometer" => Some(icons::POOL_THERMOMETER),
        "camera-plus" => Some(icons::CAMERA_PLUS),
        "lock-alert" => Some(icons::LOCK_ALERT),
        "circle-box" => Some(icons::CIRCLE_BOX),
        "moon-first-quarter" => Some(icons::MOON_FIRST_QUARTER),
        "home-map-marker" => Some(icons::HOME_MAP_MARKER),
        "shoe-cleat" => Some(icons::SHOE_CLEAT),
        "credit-card-chip-outline" => Some(icons::CREDIT_CARD_CHIP_OUTLINE),
        "handshake" => Some(icons::HANDSHAKE),
        "face-recognition" => Some(icons::FACE_RECOGNITION),
        "call-made" => Some(icons::CALL_MADE),
        "train-car-intermodal" => Some(icons::TRAIN_CAR_INTERMODAL),
        "scale-unbalanced" => Some(icons::SCALE_UNBALANCED),
        "database-minus-outline" => Some(icons::DATABASE_MINUS_OUTLINE),
        "align-vertical-top" => Some(icons::ALIGN_VERTICAL_TOP),
        "cloud-print" => Some(icons::CLOUD_PRINT),
        #[allow(deprecated)]
        "nuxt" => {
            #[cfg(feature = "pyo3")]
            {
                PyDeprecationWarning::new_err("The icon 'nuxt' is deprecated.").print(py);
            }
            Some(icons::NUXT)
        }
        "package-variant-closed-plus" => Some(icons::PACKAGE_VARIANT_CLOSED_PLUS),
        "square-medium-outline" => Some(icons::SQUARE_MEDIUM_OUTLINE),
        "server-minus-outline" => Some(icons::SERVER_MINUS_OUTLINE),
        #[allow(deprecated)]
        "simple-icons" => {
            #[cfg(feature = "pyo3")]
            {
                PyDeprecationWarning::new_err("The icon 'simple-icons' is deprecated.").print(py);
            }
            Some(icons::SIMPLE_ICONS)
        }
        "storage-tank" => Some(icons::STORAGE_TANK),
        "gift-open-outline" => Some(icons::GIFT_OPEN_OUTLINE),
        "selection-marker" => Some(icons::SELECTION_MARKER),
        "phone-bluetooth" => Some(icons::PHONE_BLUETOOTH),
        "cloud-minus-outline" => Some(icons::CLOUD_MINUS_OUTLINE),
        "lightbulb-on-70" => Some(icons::LIGHTBULB_ON_70),
        #[allow(deprecated)]
        "apple-icloud" => {
            #[cfg(feature = "pyo3")]
            {
                PyDeprecationWarning::new_err("The icon 'apple-icloud' is deprecated.").print(py);
            }
            Some(icons::APPLE_ICLOUD)
        }
        "format-header-6" => Some(icons::FORMAT_HEADER_6),
        "lightbulb-cfl-off" => Some(icons::LIGHTBULB_CFL_OFF),
        "rug" => Some(icons::RUG),
        "source-branch-remove" => Some(icons::SOURCE_BRANCH_REMOVE),
        "hexagon-slice-3" => Some(icons::HEXAGON_SLICE_3),
        "smoke-detector-alert" => Some(icons::SMOKE_DETECTOR_ALERT),
        "currency-cny" => Some(icons::CURRENCY_CNY),
        "camera-lock" => Some(icons::CAMERA_LOCK),
        "fan-chevron-up" => Some(icons::FAN_CHEVRON_UP),
        "stairs-box" => Some(icons::STAIRS_BOX),
        "paperclip-lock" => Some(icons::PAPERCLIP_LOCK),
        "check-bold" => Some(icons::CHECK_BOLD),
        "store-alert-outline" => Some(icons::STORE_ALERT_OUTLINE),
        "clipboard-arrow-up-outline" => Some(icons::CLIPBOARD_ARROW_UP_OUTLINE),
        "folder-lock-open" => Some(icons::FOLDER_LOCK_OPEN),
        "human-greeting-proximity" => Some(icons::HUMAN_GREETING_PROXIMITY),
        "peanut" => Some(icons::PEANUT),
        "file-undo-outline" => Some(icons::FILE_UNDO_OUTLINE),
        "watering-can-outline" => Some(icons::WATERING_CAN_OUTLINE),
        "human-white-cane" => Some(icons::HUMAN_WHITE_CANE),
        "arrow-top-left-bold-outline" => Some(icons::ARROW_TOP_LEFT_BOLD_OUTLINE),
        "cash-multiple" => Some(icons::CASH_MULTIPLE),
        "lighthouse-on" => Some(icons::LIGHTHOUSE_ON),
        "account-lock" => Some(icons::ACCOUNT_LOCK),
        "graph-outline" => Some(icons::GRAPH_OUTLINE),
        "stretch-to-page" => Some(icons::STRETCH_TO_PAGE),
        "book-lock-open" => Some(icons::BOOK_LOCK_OPEN),
        "web" => Some(icons::WEB),
        "rocket-launch-outline" => Some(icons::ROCKET_LAUNCH_OUTLINE),
        "alpha-v-box-outline" => Some(icons::ALPHA_V_BOX_OUTLINE),
        "sprinkler-fire" => Some(icons::SPRINKLER_FIRE),
        "bomb" => Some(icons::BOMB),
        "credit-card-remove" => Some(icons::CREDIT_CARD_REMOVE),
        "alpha-g-box-outline" => Some(icons::ALPHA_G_BOX_OUTLINE),
        "pencil-box-multiple-outline" => Some(icons::PENCIL_BOX_MULTIPLE_OUTLINE),
        "monitor-vertical" => Some(icons::MONITOR_VERTICAL),
        "close-circle-multiple-outline" => Some(icons::CLOSE_CIRCLE_MULTIPLE_OUTLINE),
        "database-eye-off-outline" => Some(icons::DATABASE_EYE_OFF_OUTLINE),
        "triangle-small-down" => Some(icons::TRIANGLE_SMALL_DOWN),
        "newspaper-variant" => Some(icons::NEWSPAPER_VARIANT),
        "email-remove" => Some(icons::EMAIL_REMOVE),
        "submarine" => Some(icons::SUBMARINE),
        "account-convert" => Some(icons::ACCOUNT_CONVERT),
        "home-floor-g" => Some(icons::HOME_FLOOR_G),
        "city" => Some(icons::CITY),
        "lock-open-remove-outline" => Some(icons::LOCK_OPEN_REMOVE_OUTLINE),
        "printer-pos-cog" => Some(icons::PRINTER_POS_COG),
        "cards-club-outline" => Some(icons::CARDS_CLUB_OUTLINE),
        "fingerprint" => Some(icons::FINGERPRINT),
        "beach" => Some(icons::BEACH),
        "account-network" => Some(icons::ACCOUNT_NETWORK),
        "video-box" => Some(icons::VIDEO_BOX),
        "rhombus-medium" => Some(icons::RHOMBUS_MEDIUM),
        "message-badge-outline" => Some(icons::MESSAGE_BADGE_OUTLINE),
        "hand-peace-variant" => Some(icons::HAND_PEACE_VARIANT),
        "scale-balance" => Some(icons::SCALE_BALANCE),
        "database-settings" => Some(icons::DATABASE_SETTINGS),
        "lock-minus-outline" => Some(icons::LOCK_MINUS_OUTLINE),
        "human-male-height-variant" => Some(icons::HUMAN_MALE_HEIGHT_VARIANT),
        "baby-face-outline" => Some(icons::BABY_FACE_OUTLINE),
        "store-edit-outline" => Some(icons::STORE_EDIT_OUTLINE),
        "speaker-pause" => Some(icons::SPEAKER_PAUSE),
        "cube-outline" => Some(icons::CUBE_OUTLINE),
        "home-group-minus" => Some(icons::HOME_GROUP_MINUS),
        "book-minus-multiple" => Some(icons::BOOK_MINUS_MULTIPLE),
        "file-pdf-box" => Some(icons::FILE_PDF_BOX),
        "hours-24" => Some(icons::HOURS_24),
        "keyboard-f9" => Some(icons::KEYBOARD_F9),
        "email-minus-outline" => Some(icons::EMAIL_MINUS_OUTLINE),
        "puzzle-edit" => Some(icons::PUZZLE_EDIT),
        "balcony" => Some(icons::BALCONY),
        "shield-account-variant" => Some(icons::SHIELD_ACCOUNT_VARIANT),
        "text-search" => Some(icons::TEXT_SEARCH),
        "gavel" => Some(icons::GAVEL),
        "checkbox-intermediate-variant" => Some(icons::CHECKBOX_INTERMEDIATE_VARIANT),
        "airplane-alert" => Some(icons::AIRPLANE_ALERT),
        "fit-to-page-outline" => Some(icons::FIT_TO_PAGE_OUTLINE),
        "music-clef-treble" => Some(icons::MUSIC_CLEF_TREBLE),
        "weather-sunset-down" => Some(icons::WEATHER_SUNSET_DOWN),
        "hydraulic-oil-temperature" => Some(icons::HYDRAULIC_OIL_TEMPERATURE),
        "web-check" => Some(icons::WEB_CHECK),
        "star-four-points-box" => Some(icons::STAR_FOUR_POINTS_BOX),
        "car-door-lock-open" => Some(icons::CAR_DOOR_LOCK_OPEN),
        "phone-refresh" => Some(icons::PHONE_REFRESH),
        "garage-open-variant" => Some(icons::GARAGE_OPEN_VARIANT),
        #[allow(deprecated)]
        "microsoft-visual-studio" => {
            #[cfg(feature = "pyo3")]
            {
                PyDeprecationWarning::new_err("The icon 'microsoft-visual-studio' is deprecated.")
                    .print(py);
            }
            Some(icons::MICROSOFT_VISUAL_STUDIO)
        }
        "heart-remove" => Some(icons::HEART_REMOVE),
        "email-check" => Some(icons::EMAIL_CHECK),
        "numeric-8-circle-outline" => Some(icons::NUMERIC_8_CIRCLE_OUTLINE),
        "file-refresh" => Some(icons::FILE_REFRESH),
        "chevron-right-box" => Some(icons::CHEVRON_RIGHT_BOX),
        "open-in-new" => Some(icons::OPEN_IN_NEW),
        "information-off" => Some(icons::INFORMATION_OFF),
        "purse-outline" => Some(icons::PURSE_OUTLINE),
        "numeric-5-circle-outline" => Some(icons::NUMERIC_5_CIRCLE_OUTLINE),
        "weather-tornado" => Some(icons::WEATHER_TORNADO),
        "cannabis-off" => Some(icons::CANNABIS_OFF),
        "view-compact-outline" => Some(icons::VIEW_COMPACT_OUTLINE),
        "battery-charging-wireless-60" => Some(icons::BATTERY_CHARGING_WIRELESS_60),
        "table-row-height" => Some(icons::TABLE_ROW_HEIGHT),
        "toy-brick-outline" => Some(icons::TOY_BRICK_OUTLINE),
        "book-education-outline" => Some(icons::BOOK_EDUCATION_OUTLINE),
        "metronome-tick" => Some(icons::METRONOME_TICK),
        "phone-lock" => Some(icons::PHONE_LOCK),
        "transmission-tower" => Some(icons::TRANSMISSION_TOWER),
        "cloud-alert-outline" => Some(icons::CLOUD_ALERT_OUTLINE),
        "folder-swap" => Some(icons::FOLDER_SWAP),
        "mail" => Some(icons::MAIL),
        "face-woman-outline" => Some(icons::FACE_WOMAN_OUTLINE),
        "shark" => Some(icons::SHARK),
        "incognito-off" => Some(icons::INCOGNITO_OFF),
        "flag-remove-outline" => Some(icons::FLAG_REMOVE_OUTLINE),
        "home-roof" => Some(icons::HOME_ROOF),
        "account-eye" => Some(icons::ACCOUNT_EYE),
        "chevron-double-left" => Some(icons::CHEVRON_DOUBLE_LEFT),
        "star-remove" => Some(icons::STAR_REMOVE),
        _ => None,
    }
}
