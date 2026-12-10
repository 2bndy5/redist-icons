// This file was generated. DO NOT EDIT.
use crate::{Icon, icons};

#[cfg(feature = "pyo3")]
use pyo3::exceptions::PyDeprecationWarning;

#[cfg(feature = "pyo3")]
use pyo3::prelude::*;

pub(super) fn find_part_26(#[cfg(feature = "pyo3")] py: Python, slug: &str) -> Option<Icon> {
    match slug {
        "flag-remove" => Some(icons::FLAG_REMOVE),
        "cookie-minus" => Some(icons::COOKIE_MINUS),
        "globe-model" => Some(icons::GLOBE_MODEL),
        "alpha-y-circle-outline" => Some(icons::ALPHA_Y_CIRCLE_OUTLINE),
        "keyboard-off-outline" => Some(icons::KEYBOARD_OFF_OUTLINE),
        "email-newsletter" => Some(icons::EMAIL_NEWSLETTER),
        "hexagon-slice-1" => Some(icons::HEXAGON_SLICE_1),
        "remote" => Some(icons::REMOTE),
        "fire-truck" => Some(icons::FIRE_TRUCK),
        "alarm-light-outline" => Some(icons::ALARM_LIGHT_OUTLINE),
        "hockey-puck" => Some(icons::HOCKEY_PUCK),
        "map-marker-account" => Some(icons::MAP_MARKER_ACCOUNT),
        "application-settings" => Some(icons::APPLICATION_SETTINGS),
        "clipboard-search-outline" => Some(icons::CLIPBOARD_SEARCH_OUTLINE),
        #[allow(deprecated)]
        "google-assistant" => {
            #[cfg(feature = "pyo3")]
            {
                PyDeprecationWarning::new_err("The icon 'google-assistant' is deprecated.")
                    .print(py);
            }
            Some(icons::GOOGLE_ASSISTANT)
        }
        "music-note-off-outline" => Some(icons::MUSIC_NOTE_OFF_OUTLINE),
        "invoice-text-fast-outline" => Some(icons::INVOICE_TEXT_FAST_OUTLINE),
        "volume-plus" => Some(icons::VOLUME_PLUS),
        "mushroom-off" => Some(icons::MUSHROOM_OFF),
        "video-minus" => Some(icons::VIDEO_MINUS),
        "clock" => Some(icons::CLOCK),
        "home" => Some(icons::HOME),
        "heart" => Some(icons::HEART),
        "book-heart-outline" => Some(icons::BOOK_HEART_OUTLINE),
        "account-arrow-left-outline" => Some(icons::ACCOUNT_ARROW_LEFT_OUTLINE),
        "battery-10-bluetooth" => Some(icons::BATTERY_10_BLUETOOTH),
        "clock-time-eight-outline" => Some(icons::CLOCK_TIME_EIGHT_OUTLINE),
        #[allow(deprecated)]
        "gnome" => {
            #[cfg(feature = "pyo3")]
            {
                PyDeprecationWarning::new_err("The icon 'gnome' is deprecated.").print(py);
            }
            Some(icons::GNOME)
        }
        "heat-wave" => Some(icons::HEAT_WAVE),
        "pretzel" => Some(icons::PRETZEL),
        "home-lightbulb" => Some(icons::HOME_LIGHTBULB),
        "star-plus" => Some(icons::STAR_PLUS),
        "wind-turbine-check" => Some(icons::WIND_TURBINE_CHECK),
        "signal-variant" => Some(icons::SIGNAL_VARIANT),
        "roller-skate" => Some(icons::ROLLER_SKATE),
        "domain-switch" => Some(icons::DOMAIN_SWITCH),
        "credit-card-sync-outline" => Some(icons::CREDIT_CARD_SYNC_OUTLINE),
        "camera-metering-partial" => Some(icons::CAMERA_METERING_PARTIAL),
        "file-move" => Some(icons::FILE_MOVE),
        "window-shutter-auto" => Some(icons::WINDOW_SHUTTER_AUTO),
        "mailbox-open-outline" => Some(icons::MAILBOX_OPEN_OUTLINE),
        "swap-vertical-variant" => Some(icons::SWAP_VERTICAL_VARIANT),
        "compass-rose" => Some(icons::COMPASS_ROSE),
        "satellite-uplink" => Some(icons::SATELLITE_UPLINK),
        #[allow(deprecated)]
        "spotify" => {
            #[cfg(feature = "pyo3")]
            {
                PyDeprecationWarning::new_err("The icon 'spotify' is deprecated.").print(py);
            }
            Some(icons::SPOTIFY)
        }
        "paper-roll-outline" => Some(icons::PAPER_ROLL_OUTLINE),
        "arrow-left-thin" => Some(icons::ARROW_LEFT_THIN),
        "format-underline" => Some(icons::FORMAT_UNDERLINE),
        "network-strength-off-outline" => Some(icons::NETWORK_STRENGTH_OFF_OUTLINE),
        "octagram-plus" => Some(icons::OCTAGRAM_PLUS),
        "chili-mild" => Some(icons::CHILI_MILD),
        "typewriter" => Some(icons::TYPEWRITER),
        "lock-open-remove" => Some(icons::LOCK_OPEN_REMOVE),
        "tooltip-remove" => Some(icons::TOOLTIP_REMOVE),
        "airplane-minus" => Some(icons::AIRPLANE_MINUS),
        "creation" => Some(icons::CREATION),
        "step-backward" => Some(icons::STEP_BACKWARD),
        "file-rotate-left-outline" => Some(icons::FILE_ROTATE_LEFT_OUTLINE),
        "puzzle" => Some(icons::PUZZLE),
        "book-multiple" => Some(icons::BOOK_MULTIPLE),
        "table-eye" => Some(icons::TABLE_EYE),
        "arrow-right-thin-circle-outline" => Some(icons::ARROW_RIGHT_THIN_CIRCLE_OUTLINE),
        "lightbulb-multiple-off" => Some(icons::LIGHTBULB_MULTIPLE_OFF),
        "battery-50-bluetooth" => Some(icons::BATTERY_50_BLUETOOTH),
        "file-excel" => Some(icons::FILE_EXCEL),
        "bluetooth-transfer" => Some(icons::BLUETOOTH_TRANSFER),
        "account-network-off" => Some(icons::ACCOUNT_NETWORK_OFF),
        "fan-auto" => Some(icons::FAN_AUTO),
        "flashlight-off" => Some(icons::FLASHLIGHT_OFF),
        "snowflake-off" => Some(icons::SNOWFLAKE_OFF),
        "pill-multiple" => Some(icons::PILL_MULTIPLE),
        "account-settings" => Some(icons::ACCOUNT_SETTINGS),
        "table-column-plus-before" => Some(icons::TABLE_COLUMN_PLUS_BEFORE),
        "food-hot-dog" => Some(icons::FOOD_HOT_DOG),
        "eye" => Some(icons::EYE),
        "comment-processing-outline" => Some(icons::COMMENT_PROCESSING_OUTLINE),
        "head-question-outline" => Some(icons::HEAD_QUESTION_OUTLINE),
        "ballot-recount-outline" => Some(icons::BALLOT_RECOUNT_OUTLINE),
        "directions-fork" => Some(icons::DIRECTIONS_FORK),
        "bus-articulated-front" => Some(icons::BUS_ARTICULATED_FRONT),
        "relation-many-to-many" => Some(icons::RELATION_MANY_TO_MANY),
        "video-switch" => Some(icons::VIDEO_SWITCH),
        "arrow-collapse-horizontal" => Some(icons::ARROW_COLLAPSE_HORIZONTAL),
        "pan-top-left" => Some(icons::PAN_TOP_LEFT),
        "sort-variant-lock-open" => Some(icons::SORT_VARIANT_LOCK_OPEN),
        "file-arrow-left-right" => Some(icons::FILE_ARROW_LEFT_RIGHT),
        "police-badge" => Some(icons::POLICE_BADGE),
        "card-bulleted-settings" => Some(icons::CARD_BULLETED_SETTINGS),
        "glass-tulip" => Some(icons::GLASS_TULIP),
        "sofa-outline" => Some(icons::SOFA_OUTLINE),
        "electric-switch" => Some(icons::ELECTRIC_SWITCH),
        "message-draw" => Some(icons::MESSAGE_DRAW),
        "download-off-outline" => Some(icons::DOWNLOAD_OFF_OUTLINE),
        "ghost-outline" => Some(icons::GHOST_OUTLINE),
        "star-half-full" => Some(icons::STAR_HALF_FULL),
        "filter-outline" => Some(icons::FILTER_OUTLINE),
        "tooltip-outline" => Some(icons::TOOLTIP_OUTLINE),
        "heart-box-outline" => Some(icons::HEART_BOX_OUTLINE),
        "link-variant-minus" => Some(icons::LINK_VARIANT_MINUS),
        "content-save-minus" => Some(icons::CONTENT_SAVE_MINUS),
        "fast-forward-45" => Some(icons::FAST_FORWARD_45),
        "motion" => Some(icons::MOTION),
        "book-minus-outline" => Some(icons::BOOK_MINUS_OUTLINE),
        "minus-box-multiple" => Some(icons::MINUS_BOX_MULTIPLE),
        "file-document-refresh-outline" => Some(icons::FILE_DOCUMENT_REFRESH_OUTLINE),
        "tag-search" => Some(icons::TAG_SEARCH),
        "drawing" => Some(icons::DRAWING),
        "toothbrush" => Some(icons::TOOTHBRUSH),
        "key-plus" => Some(icons::KEY_PLUS),
        "file-sync-outline" => Some(icons::FILE_SYNC_OUTLINE),
        "smoke-detector-alert-outline" => Some(icons::SMOKE_DETECTOR_ALERT_OUTLINE),
        "chat-outline" => Some(icons::CHAT_OUTLINE),
        "table-column-plus-after" => Some(icons::TABLE_COLUMN_PLUS_AFTER),
        "send-clock-outline" => Some(icons::SEND_CLOCK_OUTLINE),
        "cloud-cancel-outline" => Some(icons::CLOUD_CANCEL_OUTLINE),
        "lamp-outline" => Some(icons::LAMP_OUTLINE),
        "skateboard" => Some(icons::SKATEBOARD),
        "dice-d8-outline" => Some(icons::DICE_D8_OUTLINE),
        "plane-car" => Some(icons::PLANE_CAR),
        "view-array" => Some(icons::VIEW_ARRAY),
        "turkey" => Some(icons::TURKEY),
        "heart-cog-outline" => Some(icons::HEART_COG_OUTLINE),
        "clipboard-pulse-outline" => Some(icons::CLIPBOARD_PULSE_OUTLINE),
        "bug-pause" => Some(icons::BUG_PAUSE),
        "credit-card-search" => Some(icons::CREDIT_CARD_SEARCH),
        "dresser" => Some(icons::DRESSER),
        #[allow(deprecated)]
        "language-javascript" => {
            #[cfg(feature = "pyo3")]
            {
                PyDeprecationWarning::new_err("The icon 'language-javascript' is deprecated.")
                    .print(py);
            }
            Some(icons::LANGUAGE_JAVASCRIPT)
        }
        "water-alert-outline" => Some(icons::WATER_ALERT_OUTLINE),
        "panorama-wide-angle" => Some(icons::PANORAMA_WIDE_ANGLE),
        "bowling" => Some(icons::BOWLING),
        "blinds-vertical" => Some(icons::BLINDS_VERTICAL),
        #[allow(deprecated)]
        "language-ruby-on-rails" => {
            #[cfg(feature = "pyo3")]
            {
                PyDeprecationWarning::new_err("The icon 'language-ruby-on-rails' is deprecated.")
                    .print(py);
            }
            Some(icons::LANGUAGE_RUBY_ON_RAILS)
        }
        "battery-charging" => Some(icons::BATTERY_CHARGING),
        "music-accidental-double-flat" => Some(icons::MUSIC_ACCIDENTAL_DOUBLE_FLAT),
        "delete-forever" => Some(icons::DELETE_FOREVER),
        "reload-alert" => Some(icons::RELOAD_ALERT),
        "scale" => Some(icons::SCALE),
        "movie-open-settings-outline" => Some(icons::MOVIE_OPEN_SETTINGS_OUTLINE),
        "seal" => Some(icons::SEAL),
        "email-multiple-outline" => Some(icons::EMAIL_MULTIPLE_OUTLINE),
        "hand-pointing-up" => Some(icons::HAND_POINTING_UP),
        "bookmark-off-outline" => Some(icons::BOOKMARK_OFF_OUTLINE),
        "vector-combine" => Some(icons::VECTOR_COMBINE),
        "chart-box-multiple-outline" => Some(icons::CHART_BOX_MULTIPLE_OUTLINE),
        "island" => Some(icons::ISLAND),
        "bag-personal-tag" => Some(icons::BAG_PERSONAL_TAG),
        "sleep" => Some(icons::SLEEP),
        "bed-king" => Some(icons::BED_KING),
        "arrow-left-circle-outline" => Some(icons::ARROW_LEFT_CIRCLE_OUTLINE),
        "file-image-outline" => Some(icons::FILE_IMAGE_OUTLINE),
        "music-note-quarter-dotted" => Some(icons::MUSIC_NOTE_QUARTER_DOTTED),
        "liquid-spot" => Some(icons::LIQUID_SPOT),
        "content-save-cog" => Some(icons::CONTENT_SAVE_COG),
        "folder-minus" => Some(icons::FOLDER_MINUS),
        "phone-hangup" => Some(icons::PHONE_HANGUP),
        "card-text" => Some(icons::CARD_TEXT),
        "medication-outline" => Some(icons::MEDICATION_OUTLINE),
        "chevron-down-box" => Some(icons::CHEVRON_DOWN_BOX),
        "human-capacity-increase" => Some(icons::HUMAN_CAPACITY_INCREASE),
        "steering" => Some(icons::STEERING),
        "alpha-k-box-outline" => Some(icons::ALPHA_K_BOX_OUTLINE),
        "newspaper-variant-multiple-outline" => Some(icons::NEWSPAPER_VARIANT_MULTIPLE_OUTLINE),
        "penguin" => Some(icons::PENGUIN),
        "check-circle-outline" => Some(icons::CHECK_CIRCLE_OUTLINE),
        "ferris-wheel" => Some(icons::FERRIS_WHEEL),
        "skip-previous-circle-outline" => Some(icons::SKIP_PREVIOUS_CIRCLE_OUTLINE),
        "eye-refresh-outline" => Some(icons::EYE_REFRESH_OUTLINE),
        "shopping-music" => Some(icons::SHOPPING_MUSIC),
        "email-multiple" => Some(icons::EMAIL_MULTIPLE),
        "gesture-tap-box" => Some(icons::GESTURE_TAP_BOX),
        "calendar-alert" => Some(icons::CALENDAR_ALERT),
        "fuse" => Some(icons::FUSE),
        "gift-outline" => Some(icons::GIFT_OUTLINE),
        "glass-mug-off" => Some(icons::GLASS_MUG_OFF),
        "clipboard-check" => Some(icons::CLIPBOARD_CHECK),
        "camera-marker-outline" => Some(icons::CAMERA_MARKER_OUTLINE),
        #[allow(deprecated)]
        "microsoft-xbox" => {
            #[cfg(feature = "pyo3")]
            {
                PyDeprecationWarning::new_err("The icon 'microsoft-xbox' is deprecated.").print(py);
            }
            Some(icons::MICROSOFT_XBOX)
        }
        "clipboard-check-outline" => Some(icons::CLIPBOARD_CHECK_OUTLINE),
        "printer-wireless" => Some(icons::PRINTER_WIRELESS),
        "developer-board" => Some(icons::DEVELOPER_BOARD),
        "message-fast" => Some(icons::MESSAGE_FAST),
        "delete-outline" => Some(icons::DELETE_OUTLINE),
        "cloud-sync-outline" => Some(icons::CLOUD_SYNC_OUTLINE),
        "thought-bubble" => Some(icons::THOUGHT_BUBBLE),
        "tree" => Some(icons::TREE),
        "flash-alert" => Some(icons::FLASH_ALERT),
        "application-braces-outline" => Some(icons::APPLICATION_BRACES_OUTLINE),
        "sprout" => Some(icons::SPROUT),
        "account-cowboy-hat" => Some(icons::ACCOUNT_COWBOY_HAT),
        "skip-forward" => Some(icons::SKIP_FORWARD),
        "projector-screen-variant-outline" => Some(icons::PROJECTOR_SCREEN_VARIANT_OUTLINE),
        "format-letter-starts-with" => Some(icons::FORMAT_LETTER_STARTS_WITH),
        "cards-playing-spade-outline" => Some(icons::CARDS_PLAYING_SPADE_OUTLINE),
        #[allow(deprecated)]
        "mastodon" => {
            #[cfg(feature = "pyo3")]
            {
                PyDeprecationWarning::new_err("The icon 'mastodon' is deprecated.").print(py);
            }
            Some(icons::MASTODON)
        }
        "cloud-download-outline" => Some(icons::CLOUD_DOWNLOAD_OUTLINE),
        "timer-sync" => Some(icons::TIMER_SYNC),
        "weather-partly-rainy" => Some(icons::WEATHER_PARTLY_RAINY),
        "receipt-text-send-outline" => Some(icons::RECEIPT_TEXT_SEND_OUTLINE),
        "calendar-check" => Some(icons::CALENDAR_CHECK),
        "expansion-card-variant" => Some(icons::EXPANSION_CARD_VARIANT),
        _ => None,
    }
}
