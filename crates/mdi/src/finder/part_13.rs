// This file was generated. DO NOT EDIT.
use crate::{Icon, icons};

#[cfg(feature = "pyo3")]
use pyo3::exceptions::PyDeprecationWarning;

#[cfg(feature = "pyo3")]
use pyo3::prelude::*;

pub(super) fn find_part_13(#[cfg(feature = "pyo3")] py: Python, slug: &str) -> Option<Icon> {
    match slug {
        "gesture-swipe-down" => Some(icons::GESTURE_SWIPE_DOWN),
        "deskphone" => Some(icons::DESKPHONE),
        "credit-card-multiple-outline" => Some(icons::CREDIT_CARD_MULTIPLE_OUTLINE),
        "music-note-eighth-dotted" => Some(icons::MUSIC_NOTE_EIGHTH_DOTTED),
        "email-open-heart-outline" => Some(icons::EMAIL_OPEN_HEART_OUTLINE),
        "arrow-up-bold-circle-outline" => Some(icons::ARROW_UP_BOLD_CIRCLE_OUTLINE),
        "family-tree" => Some(icons::FAMILY_TREE),
        "clipboard-arrow-right-outline" => Some(icons::CLIPBOARD_ARROW_RIGHT_OUTLINE),
        "calendar-alert-outline" => Some(icons::CALENDAR_ALERT_OUTLINE),
        "garage-alert" => Some(icons::GARAGE_ALERT),
        "microphone-variant-off" => Some(icons::MICROPHONE_VARIANT_OFF),
        "movie-edit" => Some(icons::MOVIE_EDIT),
        "comment-plus" => Some(icons::COMMENT_PLUS),
        "invoice-multiple-outline" => Some(icons::INVOICE_MULTIPLE_OUTLINE),
        #[allow(deprecated)]
        "ubuntu" => {
            #[cfg(feature = "pyo3")]
            {
                PyDeprecationWarning::new_err("The icon 'ubuntu' is deprecated.").print(py);
            }
            Some(icons::UBUNTU)
        }
        "cog-play" => Some(icons::COG_PLAY),
        "battery-medium" => Some(icons::BATTERY_MEDIUM),
        "playlist-check" => Some(icons::PLAYLIST_CHECK),
        "clipboard-pulse" => Some(icons::CLIPBOARD_PULSE),
        "moon-waxing-gibbous" => Some(icons::MOON_WAXING_GIBBOUS),
        "fan" => Some(icons::FAN),
        "signal-5g" => Some(icons::SIGNAL_5G),
        #[allow(deprecated)]
        "pandora" => {
            #[cfg(feature = "pyo3")]
            {
                PyDeprecationWarning::new_err("The icon 'pandora' is deprecated.").print(py);
            }
            Some(icons::PANDORA)
        }
        "alpha-h-circle" => Some(icons::ALPHA_H_CIRCLE),
        "bed-outline" => Some(icons::BED_OUTLINE),
        "robot-off" => Some(icons::ROBOT_OFF),
        "briefcase-search-outline" => Some(icons::BRIEFCASE_SEARCH_OUTLINE),
        "play-network" => Some(icons::PLAY_NETWORK),
        "water-percent" => Some(icons::WATER_PERCENT),
        "playlist-edit" => Some(icons::PLAYLIST_EDIT),
        "receipt-text-edit-outline" => Some(icons::RECEIPT_TEXT_EDIT_OUTLINE),
        "fruit-citrus" => Some(icons::FRUIT_CITRUS),
        "check-outline" => Some(icons::CHECK_OUTLINE),
        "message-bulleted-off" => Some(icons::MESSAGE_BULLETED_OFF),
        "yoga" => Some(icons::YOGA),
        "timer-sync-outline" => Some(icons::TIMER_SYNC_OUTLINE),
        "ruler-square" => Some(icons::RULER_SQUARE),
        "protocol" => Some(icons::PROTOCOL),
        "check-network-outline" => Some(icons::CHECK_NETWORK_OUTLINE),
        "ticket-outline" => Some(icons::TICKET_OUTLINE),
        "thumb-up-outline" => Some(icons::THUMB_UP_OUTLINE),
        "arrow-horizontal-lock" => Some(icons::ARROW_HORIZONTAL_LOCK),
        "comment-quote" => Some(icons::COMMENT_QUOTE),
        "calendar-weekend" => Some(icons::CALENDAR_WEEKEND),
        "dolly" => Some(icons::DOLLY),
        "timer-sand-paused" => Some(icons::TIMER_SAND_PAUSED),
        "chart-line" => Some(icons::CHART_LINE),
        "calendar-multiple-check" => Some(icons::CALENDAR_MULTIPLE_CHECK),
        "movie-settings-outline" => Some(icons::MOVIE_SETTINGS_OUTLINE),
        "weather-night-partly-cloudy" => Some(icons::WEATHER_NIGHT_PARTLY_CLOUDY),
        "robot-happy-outline" => Some(icons::ROBOT_HAPPY_OUTLINE),
        "bulkhead-light" => Some(icons::BULKHEAD_LIGHT),
        "watch-vibrate-off" => Some(icons::WATCH_VIBRATE_OFF),
        "book-sync" => Some(icons::BOOK_SYNC),
        "crane" => Some(icons::CRANE),
        "page-next-outline" => Some(icons::PAGE_NEXT_OUTLINE),
        "progress-close" => Some(icons::PROGRESS_CLOSE),
        "elephant" => Some(icons::ELEPHANT),
        "apple-keyboard-control" => Some(icons::APPLE_KEYBOARD_CONTROL),
        "content-cut" => Some(icons::CONTENT_CUT),
        "invoice-arrow-right-outline" => Some(icons::INVOICE_ARROW_RIGHT_OUTLINE),
        "music-note-outline" => Some(icons::MUSIC_NOTE_OUTLINE),
        "view-stream-outline" => Some(icons::VIEW_STREAM_OUTLINE),
        "tag" => Some(icons::TAG),
        "cloud-arrow-right-outline" => Some(icons::CLOUD_ARROW_RIGHT_OUTLINE),
        "alpha-f-box" => Some(icons::ALPHA_F_BOX),
        "file-minus" => Some(icons::FILE_MINUS),
        "debug-step-into" => Some(icons::DEBUG_STEP_INTO),
        "sine-wave" => Some(icons::SINE_WAVE),
        "circle-off-outline" => Some(icons::CIRCLE_OFF_OUTLINE),
        "tooltip-remove-outline" => Some(icons::TOOLTIP_REMOVE_OUTLINE),
        "help-network" => Some(icons::HELP_NETWORK),
        #[allow(deprecated)]
        "electron-framework" => {
            #[cfg(feature = "pyo3")]
            {
                PyDeprecationWarning::new_err("The icon 'electron-framework' is deprecated.")
                    .print(py);
            }
            Some(icons::ELECTRON_FRAMEWORK)
        }
        "beaker-remove-outline" => Some(icons::BEAKER_REMOVE_OUTLINE),
        "source-fork" => Some(icons::SOURCE_FORK),
        "rotate-right-variant" => Some(icons::ROTATE_RIGHT_VARIANT),
        "phone-missed" => Some(icons::PHONE_MISSED),
        "window-shutter" => Some(icons::WINDOW_SHUTTER),
        "notebook-plus" => Some(icons::NOTEBOOK_PLUS),
        "chevron-left-circle" => Some(icons::CHEVRON_LEFT_CIRCLE),
        "view-quilt-outline" => Some(icons::VIEW_QUILT_OUTLINE),
        "checkbox-blank-circle" => Some(icons::CHECKBOX_BLANK_CIRCLE),
        "escalator" => Some(icons::ESCALATOR),
        "car-pickup" => Some(icons::CAR_PICKUP),
        #[allow(deprecated)]
        "microsoft-sharepoint" => {
            #[cfg(feature = "pyo3")]
            {
                PyDeprecationWarning::new_err("The icon 'microsoft-sharepoint' is deprecated.")
                    .print(py);
            }
            Some(icons::MICROSOFT_SHAREPOINT)
        }
        "face-mask-outline" => Some(icons::FACE_MASK_OUTLINE),
        "lightbulb-on-outline" => Some(icons::LIGHTBULB_ON_OUTLINE),
        "heart-box" => Some(icons::HEART_BOX),
        "basket-check" => Some(icons::BASKET_CHECK),
        "file-arrow-up-down" => Some(icons::FILE_ARROW_UP_DOWN),
        "layers" => Some(icons::LAYERS),
        "table-search" => Some(icons::TABLE_SEARCH),
        "calendar-question-outline" => Some(icons::CALENDAR_QUESTION_OUTLINE),
        "lightbulb-cfl" => Some(icons::LIGHTBULB_CFL),
        "arrow-right-bold-outline" => Some(icons::ARROW_RIGHT_BOLD_OUTLINE),
        "cursor-text" => Some(icons::CURSOR_TEXT),
        "calendar-edit-outline" => Some(icons::CALENDAR_EDIT_OUTLINE),
        "flask-empty-minus" => Some(icons::FLASK_EMPTY_MINUS),
        "floor-lamp-torchiere-variant-outline" => Some(icons::FLOOR_LAMP_TORCHIERE_VARIANT_OUTLINE),
        "library" => Some(icons::LIBRARY),
        "bank-plus" => Some(icons::BANK_PLUS),
        "pocket" => Some(icons::POCKET),
        "octagon" => Some(icons::OCTAGON),
        "countertop-outline" => Some(icons::COUNTERTOP_OUTLINE),
        "current-ac" => Some(icons::CURRENT_AC),
        "email-arrow-right" => Some(icons::EMAIL_ARROW_RIGHT),
        "parachute" => Some(icons::PARACHUTE),
        "spray" => Some(icons::SPRAY),
        "bike" => Some(icons::BIKE),
        "emoticon-frown-outline" => Some(icons::EMOTICON_FROWN_OUTLINE),
        "arrow-bottom-left-thin" => Some(icons::ARROW_BOTTOM_LEFT_THIN),
        "battery-60-bluetooth" => Some(icons::BATTERY_60_BLUETOOTH),
        "wallet-giftcard" => Some(icons::WALLET_GIFTCARD),
        "chef-hat" => Some(icons::CHEF_HAT),
        "close-octagon-outline" => Some(icons::CLOSE_OCTAGON_OUTLINE),
        "account" => Some(icons::ACCOUNT),
        "animation-play" => Some(icons::ANIMATION_PLAY),
        "format-list-text" => Some(icons::FORMAT_LIST_TEXT),
        "basket-remove-outline" => Some(icons::BASKET_REMOVE_OUTLINE),
        #[allow(deprecated)]
        "microsoft-teams" => {
            #[cfg(feature = "pyo3")]
            {
                PyDeprecationWarning::new_err("The icon 'microsoft-teams' is deprecated.")
                    .print(py);
            }
            Some(icons::MICROSOFT_TEAMS)
        }
        "greenhouse" => Some(icons::GREENHOUSE),
        "security-network" => Some(icons::SECURITY_NETWORK),
        "eye-plus-outline" => Some(icons::EYE_PLUS_OUTLINE),
        "account-clock" => Some(icons::ACCOUNT_CLOCK),
        "signal-hspa" => Some(icons::SIGNAL_HSPA),
        "led-on" => Some(icons::LED_ON),
        "keyboard-off" => Some(icons::KEYBOARD_OFF),
        "printer-pos-plus" => Some(icons::PRINTER_POS_PLUS),
        "spa-outline" => Some(icons::SPA_OUTLINE),
        "credit-card-refresh-outline" => Some(icons::CREDIT_CARD_REFRESH_OUTLINE),
        "water-well-outline" => Some(icons::WATER_WELL_OUTLINE),
        "light-flood-down" => Some(icons::LIGHT_FLOOD_DOWN),
        "home-floor-b" => Some(icons::HOME_FLOOR_B),
        "file-word-box-outline" => Some(icons::FILE_WORD_BOX_OUTLINE),
        "pipe-wrench" => Some(icons::PIPE_WRENCH),
        "tea-outline" => Some(icons::TEA_OUTLINE),
        "webhook" => Some(icons::WEBHOOK),
        "pause-box-outline" => Some(icons::PAUSE_BOX_OUTLINE),
        "airplane-search" => Some(icons::AIRPLANE_SEARCH),
        "shield-lock-open" => Some(icons::SHIELD_LOCK_OPEN),
        "file-document-alert" => Some(icons::FILE_DOCUMENT_ALERT),
        "pen-off" => Some(icons::PEN_OFF),
        "file-sign" => Some(icons::FILE_SIGN),
        "map-clock-outline" => Some(icons::MAP_CLOCK_OUTLINE),
        "screw-round-top" => Some(icons::SCREW_ROUND_TOP),
        "briefcase-plus-outline" => Some(icons::BRIEFCASE_PLUS_OUTLINE),
        "alpha-f" => Some(icons::ALPHA_F),
        "hook" => Some(icons::HOOK),
        "bag-personal-plus" => Some(icons::BAG_PERSONAL_PLUS),
        "garage-open" => Some(icons::GARAGE_OPEN),
        "food-takeout-box-outline" => Some(icons::FOOD_TAKEOUT_BOX_OUTLINE),
        "alpha-z-circle" => Some(icons::ALPHA_Z_CIRCLE),
        "share-circle" => Some(icons::SHARE_CIRCLE),
        "equalizer-outline" => Some(icons::EQUALIZER_OUTLINE),
        "scoreboard-outline" => Some(icons::SCOREBOARD_OUTLINE),
        "butterfly-outline" => Some(icons::BUTTERFLY_OUTLINE),
        "code-less-than" => Some(icons::CODE_LESS_THAN),
        "access-point-check" => Some(icons::ACCESS_POINT_CHECK),
        "image-refresh" => Some(icons::IMAGE_REFRESH),
        "square" => Some(icons::SQUARE),
        "numeric-0-circle-outline" => Some(icons::NUMERIC_0_CIRCLE_OUTLINE),
        "format-header-5" => Some(icons::FORMAT_HEADER_5),
        "violin" => Some(icons::VIOLIN),
        "highway" => Some(icons::HIGHWAY),
        "cog-transfer" => Some(icons::COG_TRANSFER),
        #[allow(deprecated)]
        "google-podcast" => {
            #[cfg(feature = "pyo3")]
            {
                PyDeprecationWarning::new_err("The icon 'google-podcast' is deprecated.").print(py);
            }
            Some(icons::GOOGLE_PODCAST)
        }
        "vector-square-open" => Some(icons::VECTOR_SQUARE_OPEN),
        "mini-sd" => Some(icons::MINI_SD),
        "wiper-wash" => Some(icons::WIPER_WASH),
        "fridge-variant-alert" => Some(icons::FRIDGE_VARIANT_ALERT),
        "fruit-watermelon" => Some(icons::FRUIT_WATERMELON),
        "message-alert" => Some(icons::MESSAGE_ALERT),
        "pound-box-outline" => Some(icons::POUND_BOX_OUTLINE),
        "tally-mark-4" => Some(icons::TALLY_MARK_4),
        "bread-slice" => Some(icons::BREAD_SLICE),
        "axis-z-arrow" => Some(icons::AXIS_Z_ARROW),
        "currency-thb" => Some(icons::CURRENCY_THB),
        "koala" => Some(icons::KOALA),
        "lightbulb-spot-off" => Some(icons::LIGHTBULB_SPOT_OFF),
        "keyboard-f1" => Some(icons::KEYBOARD_F1),
        "package-check" => Some(icons::PACKAGE_CHECK),
        "timer-off-outline" => Some(icons::TIMER_OFF_OUTLINE),
        "clock-edit-outline" => Some(icons::CLOCK_EDIT_OUTLINE),
        "alpha-t-box" => Some(icons::ALPHA_T_BOX),
        "dock-bottom" => Some(icons::DOCK_BOTTOM),
        "diameter" => Some(icons::DIAMETER),
        "garage-variant" => Some(icons::GARAGE_VARIANT),
        "source-commit-start-next-local" => Some(icons::SOURCE_COMMIT_START_NEXT_LOCAL),
        "phone-classic" => Some(icons::PHONE_CLASSIC),
        "battery-charging-medium" => Some(icons::BATTERY_CHARGING_MEDIUM),
        "broadcast" => Some(icons::BROADCAST),
        "image-frame" => Some(icons::IMAGE_FRAME),
        "hamburger-check" => Some(icons::HAMBURGER_CHECK),
        "share-all" => Some(icons::SHARE_ALL),
        "audio-video-off" => Some(icons::AUDIO_VIDEO_OFF),
        "home-lock" => Some(icons::HOME_LOCK),
        "shield-check" => Some(icons::SHIELD_CHECK),
        "timer-sand-empty" => Some(icons::TIMER_SAND_EMPTY),
        "currency-uah" => Some(icons::CURRENCY_UAH),
        "dns-outline" => Some(icons::DNS_OUTLINE),
        _ => None,
    }
}
