// This file was generated. DO NOT EDIT.
use crate::{Icon, icons};

#[cfg(feature = "pyo3")]
use pyo3::exceptions::PyDeprecationWarning;

#[cfg(feature = "pyo3")]
use pyo3::prelude::*;

pub(super) fn find_part_21(#[cfg(feature = "pyo3")] py: Python, slug: &str) -> Option<Icon> {
    match slug {
        "ray-start-arrow" => Some(icons::RAY_START_ARROW),
        "email-plus" => Some(icons::EMAIL_PLUS),
        "book-arrow-down" => Some(icons::BOOK_ARROW_DOWN),
        "silverware" => Some(icons::SILVERWARE),
        "play-box-outline" => Some(icons::PLAY_BOX_OUTLINE),
        "alpha-w-box-outline" => Some(icons::ALPHA_W_BOX_OUTLINE),
        "shimmer" => Some(icons::SHIMMER),
        "printer-pos-stop" => Some(icons::PRINTER_POS_STOP),
        "cards-playing-diamond" => Some(icons::CARDS_PLAYING_DIAMOND),
        #[allow(deprecated)]
        "language-markdown-outline" => {
            #[cfg(feature = "pyo3")]
            {
                PyDeprecationWarning::new_err(
                    "The icon 'language-markdown-outline' is deprecated.",
                )
                .print(py);
            }
            Some(icons::LANGUAGE_MARKDOWN_OUTLINE)
        }
        "newspaper-check" => Some(icons::NEWSPAPER_CHECK),
        "selection-ellipse-arrow-inside" => Some(icons::SELECTION_ELLIPSE_ARROW_INSIDE),
        "advertisements" => Some(icons::ADVERTISEMENTS),
        "music-note-off" => Some(icons::MUSIC_NOTE_OFF),
        "phone-incoming" => Some(icons::PHONE_INCOMING),
        "paw-outline" => Some(icons::PAW_OUTLINE),
        "cookie-plus-outline" => Some(icons::COOKIE_PLUS_OUTLINE),
        "microphone-minus" => Some(icons::MICROPHONE_MINUS),
        "clock-in" => Some(icons::CLOCK_IN),
        "multimedia" => Some(icons::MULTIMEDIA),
        "dice-d20-outline" => Some(icons::DICE_D20_OUTLINE),
        #[allow(deprecated)]
        "sina-weibo" => {
            #[cfg(feature = "pyo3")]
            {
                PyDeprecationWarning::new_err("The icon 'sina-weibo' is deprecated.").print(py);
            }
            Some(icons::SINA_WEIBO)
        }
        "home-switch" => Some(icons::HOME_SWITCH),
        #[allow(deprecated)]
        "microsoft-edge" => {
            #[cfg(feature = "pyo3")]
            {
                PyDeprecationWarning::new_err("The icon 'microsoft-edge' is deprecated.").print(py);
            }
            Some(icons::MICROSOFT_EDGE)
        }
        "hexagram" => Some(icons::HEXAGRAM),
        "seat-passenger" => Some(icons::SEAT_PASSENGER),
        "temple-hindu-outline" => Some(icons::TEMPLE_HINDU_OUTLINE),
        "server-outline" => Some(icons::SERVER_OUTLINE),
        "train-car-hopper-covered" => Some(icons::TRAIN_CAR_HOPPER_COVERED),
        "resize" => Some(icons::RESIZE),
        "format-header-increase" => Some(icons::FORMAT_HEADER_INCREASE),
        "clipboard-file" => Some(icons::CLIPBOARD_FILE),
        "reply-circle" => Some(icons::REPLY_CIRCLE),
        "menu-left" => Some(icons::MENU_LEFT),
        "all-inclusive-box" => Some(icons::ALL_INCLUSIVE_BOX),
        "queue-first-in-last-out" => Some(icons::QUEUE_FIRST_IN_LAST_OUT),
        "filter-remove-outline" => Some(icons::FILTER_REMOVE_OUTLINE),
        "skate" => Some(icons::SKATE),
        "sort-clock-ascending" => Some(icons::SORT_CLOCK_ASCENDING),
        "cash-plus" => Some(icons::CASH_PLUS),
        "sticker-minus" => Some(icons::STICKER_MINUS),
        "printer-pos-refresh" => Some(icons::PRINTER_POS_REFRESH),
        "car-clock" => Some(icons::CAR_CLOCK),
        "filter-menu" => Some(icons::FILTER_MENU),
        "panorama-variant" => Some(icons::PANORAMA_VARIANT),
        "qrcode-edit" => Some(icons::QRCODE_EDIT),
        "folder-off-outline" => Some(icons::FOLDER_OFF_OUTLINE),
        "account-lock-outline" => Some(icons::ACCOUNT_LOCK_OUTLINE),
        "relation-zero-or-one-to-one-or-many" => Some(icons::RELATION_ZERO_OR_ONE_TO_ONE_OR_MANY),
        "orbit-variant" => Some(icons::ORBIT_VARIANT),
        "align-vertical-distribute" => Some(icons::ALIGN_VERTICAL_DISTRIBUTE),
        "flag-off-outline" => Some(icons::FLAG_OFF_OUTLINE),
        "table" => Some(icons::TABLE),
        "text-box-search-outline" => Some(icons::TEXT_BOX_SEARCH_OUTLINE),
        #[allow(deprecated)]
        "youtube" => {
            #[cfg(feature = "pyo3")]
            {
                PyDeprecationWarning::new_err("The icon 'youtube' is deprecated.").print(py);
            }
            Some(icons::YOUTUBE)
        }
        "database-export" => Some(icons::DATABASE_EXPORT),
        "printer-3d" => Some(icons::PRINTER_3D),
        "table-star" => Some(icons::TABLE_STAR),
        "angle-obtuse" => Some(icons::ANGLE_OBTUSE),
        "receipt-text-clock" => Some(icons::RECEIPT_TEXT_CLOCK),
        "umbrella-closed-variant" => Some(icons::UMBRELLA_CLOSED_VARIANT),
        "resistor" => Some(icons::RESISTOR),
        "text-box-check" => Some(icons::TEXT_BOX_CHECK),
        "bookmark-box" => Some(icons::BOOKMARK_BOX),
        "checkbox-multiple-marked" => Some(icons::CHECKBOX_MULTIPLE_MARKED),
        #[allow(deprecated)]
        "gitlab" => {
            #[cfg(feature = "pyo3")]
            {
                PyDeprecationWarning::new_err("The icon 'gitlab' is deprecated.").print(py);
            }
            Some(icons::GITLAB)
        }
        "wifi-strength-3-lock-open" => Some(icons::WIFI_STRENGTH_3_LOCK_OPEN),
        "information-variant-circle-outline" => Some(icons::INFORMATION_VARIANT_CIRCLE_OUTLINE),
        "sticker-emoji" => Some(icons::STICKER_EMOJI),
        "basket" => Some(icons::BASKET),
        "package" => Some(icons::PACKAGE),
        "football-helmet" => Some(icons::FOOTBALL_HELMET),
        "phone-hangup-outline" => Some(icons::PHONE_HANGUP_OUTLINE),
        "call-merge" => Some(icons::CALL_MERGE),
        "timeline-check-outline" => Some(icons::TIMELINE_CHECK_OUTLINE),
        "sun-wireless" => Some(icons::SUN_WIRELESS),
        "eye-settings" => Some(icons::EYE_SETTINGS),
        "format-pilcrow-arrow-right" => Some(icons::FORMAT_PILCROW_ARROW_RIGHT),
        #[allow(deprecated)]
        "github" => {
            #[cfg(feature = "pyo3")]
            {
                PyDeprecationWarning::new_err("The icon 'github' is deprecated.").print(py);
            }
            Some(icons::GITHUB)
        }
        "bookmark-off" => Some(icons::BOOKMARK_OFF),
        "inbox-outline" => Some(icons::INBOX_OUTLINE),
        "alert-decagram-outline" => Some(icons::ALERT_DECAGRAM_OUTLINE),
        "microphone-message-off" => Some(icons::MICROPHONE_MESSAGE_OFF),
        "lock-check-outline" => Some(icons::LOCK_CHECK_OUTLINE),
        "at" => Some(icons::AT),
        "select" => Some(icons::SELECT),
        "flash-off-outline" => Some(icons::FLASH_OFF_OUTLINE),
        "chat-minus-outline" => Some(icons::CHAT_MINUS_OUTLINE),
        "alpha-q" => Some(icons::ALPHA_Q),
        "thermometer-chevron-down" => Some(icons::THERMOMETER_CHEVRON_DOWN),
        "phone-minus" => Some(icons::PHONE_MINUS),
        "bunk-bed-outline" => Some(icons::BUNK_BED_OUTLINE),
        "file-lock-outline" => Some(icons::FILE_LOCK_OUTLINE),
        "help-rhombus-outline" => Some(icons::HELP_RHOMBUS_OUTLINE),
        "scooter-electric" => Some(icons::SCOOTER_ELECTRIC),
        "hard-hat" => Some(icons::HARD_HAT),
        "truck-fast-outline" => Some(icons::TRUCK_FAST_OUTLINE),
        "consolidate" => Some(icons::CONSOLIDATE),
        "magnify-scan" => Some(icons::MAGNIFY_SCAN),
        "monitor-share" => Some(icons::MONITOR_SHARE),
        "beekeeper" => Some(icons::BEEKEEPER),
        "bell-minus-outline" => Some(icons::BELL_MINUS_OUTLINE),
        "select-multiple" => Some(icons::SELECT_MULTIPLE),
        "chart-histogram" => Some(icons::CHART_HISTOGRAM),
        "watermark" => Some(icons::WATERMARK),
        "alien-outline" => Some(icons::ALIEN_OUTLINE),
        "silverware-clean" => Some(icons::SILVERWARE_CLEAN),
        "movie-open-remove" => Some(icons::MOVIE_OPEN_REMOVE),
        "chat-processing-outline" => Some(icons::CHAT_PROCESSING_OUTLINE),
        "radio-off" => Some(icons::RADIO_OFF),
        "format-pilcrow" => Some(icons::FORMAT_PILCROW),
        "play-circle-outline" => Some(icons::PLAY_CIRCLE_OUTLINE),
        "thermometer-check" => Some(icons::THERMOMETER_CHECK),
        "blender" => Some(icons::BLENDER),
        "battery-30-bluetooth" => Some(icons::BATTERY_30_BLUETOOTH),
        "database-lock-outline" => Some(icons::DATABASE_LOCK_OUTLINE),
        "lock-open-alert-outline" => Some(icons::LOCK_OPEN_ALERT_OUTLINE),
        "glass-stange" => Some(icons::GLASS_STANGE),
        "phone-message-outline" => Some(icons::PHONE_MESSAGE_OUTLINE),
        "archive-arrow-down" => Some(icons::ARCHIVE_ARROW_DOWN),
        "printer-settings" => Some(icons::PRINTER_SETTINGS),
        "battery-lock" => Some(icons::BATTERY_LOCK),
        "folder-arrow-down-outline" => Some(icons::FOLDER_ARROW_DOWN_OUTLINE),
        "play-box-lock" => Some(icons::PLAY_BOX_LOCK),
        "alpha-j-circle" => Some(icons::ALPHA_J_CIRCLE),
        "dots-vertical-circle-outline" => Some(icons::DOTS_VERTICAL_CIRCLE_OUTLINE),
        "printer-pos-minus-outline" => Some(icons::PRINTER_POS_MINUS_OUTLINE),
        "cake-layered" => Some(icons::CAKE_LAYERED),
        "door-sliding-lock" => Some(icons::DOOR_SLIDING_LOCK),
        "card-bulleted-outline" => Some(icons::CARD_BULLETED_OUTLINE),
        "folder-arrow-right-outline" => Some(icons::FOLDER_ARROW_RIGHT_OUTLINE),
        "alphabet-aurebesh" => Some(icons::ALPHABET_AUREBESH),
        "fire-hydrant" => Some(icons::FIRE_HYDRANT),
        "email-search" => Some(icons::EMAIL_SEARCH),
        "ceiling-light-multiple" => Some(icons::CEILING_LIGHT_MULTIPLE),
        "reorder-vertical" => Some(icons::REORDER_VERTICAL),
        "security" => Some(icons::SECURITY),
        "card-plus" => Some(icons::CARD_PLUS),
        "dots-vertical-circle" => Some(icons::DOTS_VERTICAL_CIRCLE),
        "hospital-box-outline" => Some(icons::HOSPITAL_BOX_OUTLINE),
        "badge-account" => Some(icons::BADGE_ACCOUNT),
        "bag-carry-on-off" => Some(icons::BAG_CARRY_ON_OFF),
        "music-accidental-flat" => Some(icons::MUSIC_ACCIDENTAL_FLAT),
        "calendar-start" => Some(icons::CALENDAR_START),
        "octagram" => Some(icons::OCTAGRAM),
        "fridge" => Some(icons::FRIDGE),
        #[allow(deprecated)]
        "google-my-business" => {
            #[cfg(feature = "pyo3")]
            {
                PyDeprecationWarning::new_err("The icon 'google-my-business' is deprecated.")
                    .print(py);
            }
            Some(icons::GOOGLE_MY_BUSINESS)
        }
        "invoice-clock" => Some(icons::INVOICE_CLOCK),
        "cloud-check" => Some(icons::CLOUD_CHECK),
        "sledding" => Some(icons::SLEDDING),
        "select-group" => Some(icons::SELECT_GROUP),
        "file-music-outline" => Some(icons::FILE_MUSIC_OUTLINE),
        "book-arrow-left-outline" => Some(icons::BOOK_ARROW_LEFT_OUTLINE),
        "lightbulb-auto-outline" => Some(icons::LIGHTBULB_AUTO_OUTLINE),
        "receipt-text-arrow-left-outline" => Some(icons::RECEIPT_TEXT_ARROW_LEFT_OUTLINE),
        "om" => Some(icons::OM),
        "amplifier" => Some(icons::AMPLIFIER),
        "tumble-dryer-alert" => Some(icons::TUMBLE_DRYER_ALERT),
        "music-note-bluetooth" => Some(icons::MUSIC_NOTE_BLUETOOTH),
        "progress-clock" => Some(icons::PROGRESS_CLOCK),
        "axe-battle" => Some(icons::AXE_BATTLE),
        "human-female-dance" => Some(icons::HUMAN_FEMALE_DANCE),
        "cellphone-basic" => Some(icons::CELLPHONE_BASIC),
        "timer-stop" => Some(icons::TIMER_STOP),
        "image-filter-hdr-outline" => Some(icons::IMAGE_FILTER_HDR_OUTLINE),
        "align-vertical-bottom" => Some(icons::ALIGN_VERTICAL_BOTTOM),
        "battery-heart-variant" => Some(icons::BATTERY_HEART_VARIANT),
        "card-account-details-star" => Some(icons::CARD_ACCOUNT_DETAILS_STAR),
        "chart-scatter-plot-hexbin" => Some(icons::CHART_SCATTER_PLOT_HEXBIN),
        "satellite-variant" => Some(icons::SATELLITE_VARIANT),
        "home-circle-outline" => Some(icons::HOME_CIRCLE_OUTLINE),
        "border-style" => Some(icons::BORDER_STYLE),
        "pool" => Some(icons::POOL),
        "emoticon-remove" => Some(icons::EMOTICON_REMOVE),
        "comment-alert-outline" => Some(icons::COMMENT_ALERT_OUTLINE),
        "rewind-15" => Some(icons::REWIND_15),
        "beaker-minus" => Some(icons::BEAKER_MINUS),
        "domain" => Some(icons::DOMAIN),
        "map-marker-alert-outline" => Some(icons::MAP_MARKER_ALERT_OUTLINE),
        "page-layout-sidebar-left" => Some(icons::PAGE_LAYOUT_SIDEBAR_LEFT),
        "printer-outline" => Some(icons::PRINTER_OUTLINE),
        "file-word-outline" => Some(icons::FILE_WORD_OUTLINE),
        "folder-arrow-up-down-outline" => Some(icons::FOLDER_ARROW_UP_DOWN_OUTLINE),
        "battery-minus-variant" => Some(icons::BATTERY_MINUS_VARIANT),
        "store" => Some(icons::STORE),
        "alpha-q-box-outline" => Some(icons::ALPHA_Q_BOX_OUTLINE),
        "format-text-wrapping-overflow" => Some(icons::FORMAT_TEXT_WRAPPING_OVERFLOW),
        "numeric-0-box-outline" => Some(icons::NUMERIC_0_BOX_OUTLINE),
        "format-text-rotation-angle-down" => Some(icons::FORMAT_TEXT_ROTATION_ANGLE_DOWN),
        "pot-outline" => Some(icons::POT_OUTLINE),
        "call-split" => Some(icons::CALL_SPLIT),
        "notebook-outline" => Some(icons::NOTEBOOK_OUTLINE),
        "coffee-maker" => Some(icons::COFFEE_MAKER),
        "minus" => Some(icons::MINUS),
        "microphone" => Some(icons::MICROPHONE),
        "iron-board" => Some(icons::IRON_BOARD),
        "cookie-settings" => Some(icons::COOKIE_SETTINGS),
        "cookie-clock" => Some(icons::COOKIE_CLOCK),
        "factory" => Some(icons::FACTORY),
        "timeline" => Some(icons::TIMELINE),
        _ => None,
    }
}
