// This file was generated. DO NOT EDIT.
use crate::{Icon, icons};

#[cfg(feature = "pyo3")]
use pyo3::exceptions::PyDeprecationWarning;

#[cfg(feature = "pyo3")]
use pyo3::prelude::*;

pub(super) fn find_part_7(#[cfg(feature = "pyo3")] py: Python, slug: &str) -> Option<Icon> {
    match slug {
        "file-clock-outline" => Some(icons::FILE_CLOCK_OUTLINE),
        "view-list" => Some(icons::VIEW_LIST),
        "pan" => Some(icons::PAN),
        "credit-card-wireless" => Some(icons::CREDIT_CARD_WIRELESS),
        "human-handsup" => Some(icons::HUMAN_HANDSUP),
        "bus-stop" => Some(icons::BUS_STOP),
        "wrench-cog-outline" => Some(icons::WRENCH_COG_OUTLINE),
        "dice-d8" => Some(icons::DICE_D8),
        "file-rotate-right" => Some(icons::FILE_ROTATE_RIGHT),
        "logout-variant" => Some(icons::LOGOUT_VARIANT),
        "snail" => Some(icons::SNAIL),
        "folder-music" => Some(icons::FOLDER_MUSIC),
        "home-import-outline" => Some(icons::HOME_IMPORT_OUTLINE),
        "artboard" => Some(icons::ARTBOARD),
        "cog-sync-outline" => Some(icons::COG_SYNC_OUTLINE),
        "music" => Some(icons::MUSIC),
        "file-cabinet" => Some(icons::FILE_CABINET),
        "mower-on" => Some(icons::MOWER_ON),
        "recycle-variant" => Some(icons::RECYCLE_VARIANT),
        "wifi-strength-2-alert" => Some(icons::WIFI_STRENGTH_2_ALERT),
        "message-image-outline" => Some(icons::MESSAGE_IMAGE_OUTLINE),
        "led-variant-outline" => Some(icons::LED_VARIANT_OUTLINE),
        "plus-minus-variant" => Some(icons::PLUS_MINUS_VARIANT),
        "camera-image" => Some(icons::CAMERA_IMAGE),
        "desk-lamp" => Some(icons::DESK_LAMP),
        "cards-spade" => Some(icons::CARDS_SPADE),
        "bell-off" => Some(icons::BELL_OFF),
        "bullhorn" => Some(icons::BULLHORN),
        #[allow(deprecated)]
        "stack-overflow" => {
            #[cfg(feature = "pyo3")]
            {
                PyDeprecationWarning::new_err("The icon 'stack-overflow' is deprecated.").print(py);
            }
            Some(icons::STACK_OVERFLOW)
        }
        "camera-gopro" => Some(icons::CAMERA_GOPRO),
        "size-m" => Some(icons::SIZE_M),
        "medication" => Some(icons::MEDICATION),
        "triangle-wave" => Some(icons::TRIANGLE_WAVE),
        "printer-pos-play-outline" => Some(icons::PRINTER_POS_PLAY_OUTLINE),
        "file-alert-outline" => Some(icons::FILE_ALERT_OUTLINE),
        "bottle-wine" => Some(icons::BOTTLE_WINE),
        "check-decagram-outline" => Some(icons::CHECK_DECAGRAM_OUTLINE),
        "human-dolly" => Some(icons::HUMAN_DOLLY),
        "lock-percent-outline" => Some(icons::LOCK_PERCENT_OUTLINE),
        "syllabary-katakana-halfwidth" => Some(icons::SYLLABARY_KATAKANA_HALFWIDTH),
        "cookie-alert-outline" => Some(icons::COOKIE_ALERT_OUTLINE),
        "invoice-text-send" => Some(icons::INVOICE_TEXT_SEND),
        "cloud-upload" => Some(icons::CLOUD_UPLOAD),
        #[allow(deprecated)]
        "google-translate" => {
            #[cfg(feature = "pyo3")]
            {
                PyDeprecationWarning::new_err("The icon 'google-translate' is deprecated.")
                    .print(py);
            }
            Some(icons::GOOGLE_TRANSLATE)
        }
        "basket-off-outline" => Some(icons::BASKET_OFF_OUTLINE),
        "vector-triangle" => Some(icons::VECTOR_TRIANGLE),
        "text-box" => Some(icons::TEXT_BOX),
        "stomach" => Some(icons::STOMACH),
        "format-header-3" => Some(icons::FORMAT_HEADER_3),
        "seed-plus-outline" => Some(icons::SEED_PLUS_OUTLINE),
        "database-edit-outline" => Some(icons::DATABASE_EDIT_OUTLINE),
        "animation" => Some(icons::ANIMATION),
        "flash-triangle" => Some(icons::FLASH_TRIANGLE),
        "cellphone-cog" => Some(icons::CELLPHONE_COG),
        "radar" => Some(icons::RADAR),
        "smart-card-outline" => Some(icons::SMART_CARD_OUTLINE),
        "printer-pos-edit" => Some(icons::PRINTER_POS_EDIT),
        "invert-colors-off" => Some(icons::INVERT_COLORS_OFF),
        "fountain-pen-tip" => Some(icons::FOUNTAIN_PEN_TIP),
        "arrow-up-thin-circle-outline" => Some(icons::ARROW_UP_THIN_CIRCLE_OUTLINE),
        "clipboard-account-outline" => Some(icons::CLIPBOARD_ACCOUNT_OUTLINE),
        "numeric-9-plus-circle-outline" => Some(icons::NUMERIC_9_PLUS_CIRCLE_OUTLINE),
        "attachment-off" => Some(icons::ATTACHMENT_OFF),
        "calendar-arrow-left" => Some(icons::CALENDAR_ARROW_LEFT),
        "poll" => Some(icons::POLL),
        "arrow-up-circle-outline" => Some(icons::ARROW_UP_CIRCLE_OUTLINE),
        "water-pump-off" => Some(icons::WATER_PUMP_OFF),
        "clock-time-eight" => Some(icons::CLOCK_TIME_EIGHT),
        "alpha-t-box-outline" => Some(icons::ALPHA_T_BOX_OUTLINE),
        "screw-machine-flat-top" => Some(icons::SCREW_MACHINE_FLAT_TOP),
        "table-headers-eye-off" => Some(icons::TABLE_HEADERS_EYE_OFF),
        "peanut-off" => Some(icons::PEANUT_OFF),
        "key-alert-outline" => Some(icons::KEY_ALERT_OUTLINE),
        "tshirt-crew" => Some(icons::TSHIRT_CREW),
        "account-settings-outline" => Some(icons::ACCOUNT_SETTINGS_OUTLINE),
        "bell-remove-outline" => Some(icons::BELL_REMOVE_OUTLINE),
        "arrow-right-bold-hexagon-outline" => Some(icons::ARROW_RIGHT_BOLD_HEXAGON_OUTLINE),
        "orbit" => Some(icons::ORBIT),
        "motion-outline" => Some(icons::MOTION_OUTLINE),
        "timer-alert-outline" => Some(icons::TIMER_ALERT_OUTLINE),
        "alpha-l-circle" => Some(icons::ALPHA_L_CIRCLE),
        "ampersand" => Some(icons::AMPERSAND),
        #[allow(deprecated)]
        "twitch" => {
            #[cfg(feature = "pyo3")]
            {
                PyDeprecationWarning::new_err("The icon 'twitch' is deprecated.").print(py);
            }
            Some(icons::TWITCH)
        }
        "seatbelt" => Some(icons::SEATBELT),
        "link-circle-outline" => Some(icons::LINK_CIRCLE_OUTLINE),
        "format-text-variant-outline" => Some(icons::FORMAT_TEXT_VARIANT_OUTLINE),
        "solar-power-variant-outline" => Some(icons::SOLAR_POWER_VARIANT_OUTLINE),
        #[allow(deprecated)]
        "nintendo-wiiu" => {
            #[cfg(feature = "pyo3")]
            {
                PyDeprecationWarning::new_err("The icon 'nintendo-wiiu' is deprecated.").print(py);
            }
            Some(icons::NINTENDO_WIIU)
        }
        "home-remove" => Some(icons::HOME_REMOVE),
        "seed-plus" => Some(icons::SEED_PLUS),
        "kettle" => Some(icons::KETTLE),
        "clover" => Some(icons::CLOVER),
        #[allow(deprecated)]
        "soundcloud" => {
            #[cfg(feature = "pyo3")]
            {
                PyDeprecationWarning::new_err("The icon 'soundcloud' is deprecated.").print(py);
            }
            Some(icons::SOUNDCLOUD)
        }
        "flask-remove" => Some(icons::FLASK_REMOVE),
        "home-variant" => Some(icons::HOME_VARIANT),
        "briefcase-account" => Some(icons::BRIEFCASE_ACCOUNT),
        "package-variant-minus" => Some(icons::PACKAGE_VARIANT_MINUS),
        "file-arrow-up-down-outline" => Some(icons::FILE_ARROW_UP_DOWN_OUTLINE),
        "post-outline" => Some(icons::POST_OUTLINE),
        "arrow-right-bottom-bold" => Some(icons::ARROW_RIGHT_BOTTOM_BOLD),
        "flask-outline" => Some(icons::FLASK_OUTLINE),
        "shield-sun" => Some(icons::SHIELD_SUN),
        "pail-outline" => Some(icons::PAIL_OUTLINE),
        "clipboard-arrow-right" => Some(icons::CLIPBOARD_ARROW_RIGHT),
        "ab-testing" => Some(icons::AB_TESTING),
        "white-balance-iridescent" => Some(icons::WHITE_BALANCE_IRIDESCENT),
        "gift-off" => Some(icons::GIFT_OFF),
        "office-building-marker-outline" => Some(icons::OFFICE_BUILDING_MARKER_OUTLINE),
        "jellyfish-outline" => Some(icons::JELLYFISH_OUTLINE),
        "numeric-3-box-outline" => Some(icons::NUMERIC_3_BOX_OUTLINE),
        "bus-sign" => Some(icons::BUS_SIGN),
        "newspaper-variant-multiple" => Some(icons::NEWSPAPER_VARIANT_MULTIPLE),
        "play-box-edit-outline" => Some(icons::PLAY_BOX_EDIT_OUTLINE),
        "clipboard-plus" => Some(icons::CLIPBOARD_PLUS),
        "movie-open-settings" => Some(icons::MOVIE_OPEN_SETTINGS),
        "flag-variant-minus" => Some(icons::FLAG_VARIANT_MINUS),
        "swap-vertical-bold" => Some(icons::SWAP_VERTICAL_BOLD),
        "library-shelves" => Some(icons::LIBRARY_SHELVES),
        "screen-rotation-lock" => Some(icons::SCREEN_ROTATION_LOCK),
        "coffin" => Some(icons::COFFIN),
        "vector-link" => Some(icons::VECTOR_LINK),
        "thermostat-auto" => Some(icons::THERMOSTAT_AUTO),
        "virus-off" => Some(icons::VIRUS_OFF),
        "alpha-x-circle" => Some(icons::ALPHA_X_CIRCLE),
        "table-headers-eye" => Some(icons::TABLE_HEADERS_EYE),
        "file-document-multiple-outline" => Some(icons::FILE_DOCUMENT_MULTIPLE_OUTLINE),
        "silverware-fork-knife" => Some(icons::SILVERWARE_FORK_KNIFE),
        "magazine-pistol" => Some(icons::MAGAZINE_PISTOL),
        "gamepad-square" => Some(icons::GAMEPAD_SQUARE),
        "television-speaker" => Some(icons::TELEVISION_SPEAKER),
        "roman-numeral-1" => Some(icons::ROMAN_NUMERAL_1),
        "floor-lamp-dual" => Some(icons::FLOOR_LAMP_DUAL),
        "bottle-soda" => Some(icons::BOTTLE_SODA),
        "face-man-shimmer-outline" => Some(icons::FACE_MAN_SHIMMER_OUTLINE),
        "gesture-swipe-horizontal" => Some(icons::GESTURE_SWIPE_HORIZONTAL),
        "bowl-mix-outline" => Some(icons::BOWL_MIX_OUTLINE),
        "alpha-e-box" => Some(icons::ALPHA_E_BOX),
        "navigation" => Some(icons::NAVIGATION),
        "arrow-oscillating" => Some(icons::ARROW_OSCILLATING),
        "hand-pointing-down" => Some(icons::HAND_POINTING_DOWN),
        "printer-3d-off" => Some(icons::PRINTER_3D_OFF),
        "table-tennis" => Some(icons::TABLE_TENNIS),
        "download-box" => Some(icons::DOWNLOAD_BOX),
        "chart-bell-curve" => Some(icons::CHART_BELL_CURVE),
        "account-tie-outline" => Some(icons::ACCOUNT_TIE_OUTLINE),
        "checkbox-multiple-blank-outline" => Some(icons::CHECKBOX_MULTIPLE_BLANK_OUTLINE),
        "alpha-c-circle" => Some(icons::ALPHA_C_CIRCLE),
        #[allow(deprecated)]
        "youtube-studio" => {
            #[cfg(feature = "pyo3")]
            {
                PyDeprecationWarning::new_err("The icon 'youtube-studio' is deprecated.").print(py);
            }
            Some(icons::YOUTUBE_STUDIO)
        }
        "message-text-clock-outline" => Some(icons::MESSAGE_TEXT_CLOCK_OUTLINE),
        "syllabary-hiragana" => Some(icons::SYLLABARY_HIRAGANA),
        "bell-circle-outline" => Some(icons::BELL_CIRCLE_OUTLINE),
        "forum-minus-outline" => Some(icons::FORUM_MINUS_OUTLINE),
        "lead-pencil" => Some(icons::LEAD_PENCIL),
        "mushroom" => Some(icons::MUSHROOM),
        "emoticon-sad" => Some(icons::EMOTICON_SAD),
        "ammunition" => Some(icons::AMMUNITION),
        "fan-plus" => Some(icons::FAN_PLUS),
        "cash-edit" => Some(icons::CASH_EDIT),
        "sprout-outline" => Some(icons::SPROUT_OUTLINE),
        "home-off" => Some(icons::HOME_OFF),
        "exponent-box" => Some(icons::EXPONENT_BOX),
        "car-speed-limiter" => Some(icons::CAR_SPEED_LIMITER),
        "format-list-bulleted-type" => Some(icons::FORMAT_LIST_BULLETED_TYPE),
        "note-search-outline" => Some(icons::NOTE_SEARCH_OUTLINE),
        "forum-remove-outline" => Some(icons::FORUM_REMOVE_OUTLINE),
        "bottle-soda-classic-outline" => Some(icons::BOTTLE_SODA_CLASSIC_OUTLINE),
        "content-save-settings" => Some(icons::CONTENT_SAVE_SETTINGS),
        "receipt-clock-outline" => Some(icons::RECEIPT_CLOCK_OUTLINE),
        "account-heart-outline" => Some(icons::ACCOUNT_HEART_OUTLINE),
        "credit-card-clock" => Some(icons::CREDIT_CARD_CLOCK),
        "human-greeting-variant" => Some(icons::HUMAN_GREETING_VARIANT),
        "phone-rotate-landscape" => Some(icons::PHONE_ROTATE_LANDSCAPE),
        "wifi-lock" => Some(icons::WIFI_LOCK),
        "vector-difference-ab" => Some(icons::VECTOR_DIFFERENCE_AB),
        #[allow(deprecated)]
        "language-ruby" => {
            #[cfg(feature = "pyo3")]
            {
                PyDeprecationWarning::new_err("The icon 'language-ruby' is deprecated.").print(py);
            }
            Some(icons::LANGUAGE_RUBY)
        }
        "sign-direction" => Some(icons::SIGN_DIRECTION),
        "calendar-refresh" => Some(icons::CALENDAR_REFRESH),
        "format-letter-spacing-variant" => Some(icons::FORMAT_LETTER_SPACING_VARIANT),
        "projector-screen" => Some(icons::PROJECTOR_SCREEN),
        "airplane-settings" => Some(icons::AIRPLANE_SETTINGS),
        "syllabary-katakana" => Some(icons::SYLLABARY_KATAKANA),
        "water-thermometer-outline" => Some(icons::WATER_THERMOMETER_OUTLINE),
        #[allow(deprecated)]
        "dlna" => {
            #[cfg(feature = "pyo3")]
            {
                PyDeprecationWarning::new_err("The icon 'dlna' is deprecated.").print(py);
            }
            Some(icons::DLNA)
        }
        "shape-plus-outline" => Some(icons::SHAPE_PLUS_OUTLINE),
        "archive-check" => Some(icons::ARCHIVE_CHECK),
        "battery-plus" => Some(icons::BATTERY_PLUS),
        "tag-multiple-outline" => Some(icons::TAG_MULTIPLE_OUTLINE),
        "wifi-strength-lock-outline" => Some(icons::WIFI_STRENGTH_LOCK_OUTLINE),
        "battery-charging-wireless-30" => Some(icons::BATTERY_CHARGING_WIRELESS_30),
        "turnstile-outline" => Some(icons::TURNSTILE_OUTLINE),
        "tunnel" => Some(icons::TUNNEL),
        "airbag" => Some(icons::AIRBAG),
        "cake-variant" => Some(icons::CAKE_VARIANT),
        "vector-arrange-below" => Some(icons::VECTOR_ARRANGE_BELOW),
        "credit-card-marker-outline" => Some(icons::CREDIT_CARD_MARKER_OUTLINE),
        "format-text-variant" => Some(icons::FORMAT_TEXT_VARIANT),
        "cookie-check" => Some(icons::COOKIE_CHECK),
        "magnet" => Some(icons::MAGNET),
        "bottle-tonic-outline" => Some(icons::BOTTLE_TONIC_OUTLINE),
        "wrench-outline" => Some(icons::WRENCH_OUTLINE),
        _ => None,
    }
}
