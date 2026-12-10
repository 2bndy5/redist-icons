// This file was generated. DO NOT EDIT.
use crate::{Icon, icons};

#[cfg(feature = "pyo3")]
use pyo3::exceptions::PyDeprecationWarning;

#[cfg(feature = "pyo3")]
use pyo3::prelude::*;

pub(super) fn find_part_33(#[cfg(feature = "pyo3")] py: Python, slug: &str) -> Option<Icon> {
    match slug {
        "progress-tag" => Some(icons::PROGRESS_TAG),
        "tag-check-outline" => Some(icons::TAG_CHECK_OUTLINE),
        "chevron-double-down" => Some(icons::CHEVRON_DOUBLE_DOWN),
        "strategy" => Some(icons::STRATEGY),
        "relation-one-to-only-one" => Some(icons::RELATION_ONE_TO_ONLY_ONE),
        "card-account-mail-outline" => Some(icons::CARD_ACCOUNT_MAIL_OUTLINE),
        "stop" => Some(icons::STOP),
        "shopping-search" => Some(icons::SHOPPING_SEARCH),
        "account-tag" => Some(icons::ACCOUNT_TAG),
        "filter-variant-remove" => Some(icons::FILTER_VARIANT_REMOVE),
        "invoice-arrow-right" => Some(icons::INVOICE_ARROW_RIGHT),
        "emoticon-sad-outline" => Some(icons::EMOTICON_SAD_OUTLINE),
        "lock-remove" => Some(icons::LOCK_REMOVE),
        "fridge-variant-off" => Some(icons::FRIDGE_VARIANT_OFF),
        "calendar-expand-horizontal" => Some(icons::CALENDAR_EXPAND_HORIZONTAL),
        "mailbox-open-up-outline" => Some(icons::MAILBOX_OPEN_UP_OUTLINE),
        "shape-plus" => Some(icons::SHAPE_PLUS),
        "lightbulb-group-off-outline" => Some(icons::LIGHTBULB_GROUP_OFF_OUTLINE),
        "border-vertical" => Some(icons::BORDER_VERTICAL),
        "checkbox-blank-off" => Some(icons::CHECKBOX_BLANK_OFF),
        "tent" => Some(icons::TENT),
        "bell-ring" => Some(icons::BELL_RING),
        "taco" => Some(icons::TACO),
        "shopping-search-outline" => Some(icons::SHOPPING_SEARCH_OUTLINE),
        "receipt-text-check" => Some(icons::RECEIPT_TEXT_CHECK),
        "diving-scuba-tank" => Some(icons::DIVING_SCUBA_TANK),
        "shape" => Some(icons::SHAPE),
        "lightbulb-auto" => Some(icons::LIGHTBULB_AUTO),
        "plus-minus-box" => Some(icons::PLUS_MINUS_BOX),
        "passport-alert" => Some(icons::PASSPORT_ALERT),
        "sign-caution" => Some(icons::SIGN_CAUTION),
        "auto-upload" => Some(icons::AUTO_UPLOAD),
        "store-marker-outline" => Some(icons::STORE_MARKER_OUTLINE),
        "abjad-hebrew" => Some(icons::ABJAD_HEBREW),
        "map-marker-left-outline" => Some(icons::MAP_MARKER_LEFT_OUTLINE),
        "note" => Some(icons::NOTE),
        "cloud-sync" => Some(icons::CLOUD_SYNC),
        "airport" => Some(icons::AIRPORT),
        "table-border" => Some(icons::TABLE_BORDER),
        "ocr" => Some(icons::OCR),
        "comment-processing" => Some(icons::COMMENT_PROCESSING),
        "longitude" => Some(icons::LONGITUDE),
        "mouse-variant-off" => Some(icons::MOUSE_VARIANT_OFF),
        "file-music" => Some(icons::FILE_MUSIC),
        "checkbox-blank-off-outline" => Some(icons::CHECKBOX_BLANK_OFF_OUTLINE),
        "engine-off-outline" => Some(icons::ENGINE_OFF_OUTLINE),
        "bookmark-plus" => Some(icons::BOOKMARK_PLUS),
        "card-search-outline" => Some(icons::CARD_SEARCH_OUTLINE),
        "cross-celtic" => Some(icons::CROSS_CELTIC),
        "clover-outline" => Some(icons::CLOVER_OUTLINE),
        "heart-broken-outline" => Some(icons::HEART_BROKEN_OUTLINE),
        "arrow-left-box" => Some(icons::ARROW_LEFT_BOX),
        "hook-off" => Some(icons::HOOK_OFF),
        "account-group" => Some(icons::ACCOUNT_GROUP),
        "cloud-circle" => Some(icons::CLOUD_CIRCLE),
        "car-sports" => Some(icons::CAR_SPORTS),
        "weight-gram" => Some(icons::WEIGHT_GRAM),
        "wind-turbine-alert" => Some(icons::WIND_TURBINE_ALERT),
        "car-child-seat" => Some(icons::CAR_CHILD_SEAT),
        "multicast" => Some(icons::MULTICAST),
        "database-marker-outline" => Some(icons::DATABASE_MARKER_OUTLINE),
        "bank" => Some(icons::BANK),
        "chevron-double-right" => Some(icons::CHEVRON_DOUBLE_RIGHT),
        "cookie-alert" => Some(icons::COOKIE_ALERT),
        "sort-reverse-variant" => Some(icons::SORT_REVERSE_VARIANT),
        #[allow(deprecated)]
        "google-classroom" => {
            #[cfg(feature = "pyo3")]
            {
                PyDeprecationWarning::new_err("The icon 'google-classroom' is deprecated.")
                    .print(py);
            }
            Some(icons::GOOGLE_CLASSROOM)
        }
        "calendar-star-outline" => Some(icons::CALENDAR_STAR_OUTLINE),
        "train" => Some(icons::TRAIN),
        "printer-3d-nozzle-alert-outline" => Some(icons::PRINTER_3D_NOZZLE_ALERT_OUTLINE),
        "currency-ils" => Some(icons::CURRENCY_ILS),
        "account-box-plus-outline" => Some(icons::ACCOUNT_BOX_PLUS_OUTLINE),
        #[allow(deprecated)]
        "xamarin" => {
            #[cfg(feature = "pyo3")]
            {
                PyDeprecationWarning::new_err("The icon 'xamarin' is deprecated.").print(py);
            }
            Some(icons::XAMARIN)
        }
        "battery-off" => Some(icons::BATTERY_OFF),
        "card-off" => Some(icons::CARD_OFF),
        "archive-star" => Some(icons::ARCHIVE_STAR),
        "calendar-lock" => Some(icons::CALENDAR_LOCK),
        "alpha-o-box-outline" => Some(icons::ALPHA_O_BOX_OUTLINE),
        "paperclip-plus" => Some(icons::PAPERCLIP_PLUS),
        "timer-lock-outline" => Some(icons::TIMER_LOCK_OUTLINE),
        "menu" => Some(icons::MENU),
        "controller-classic-outline" => Some(icons::CONTROLLER_CLASSIC_OUTLINE),
        "hand-clap" => Some(icons::HAND_CLAP),
        "alpha-t-circle" => Some(icons::ALPHA_T_CIRCLE),
        "video-input-hdmi" => Some(icons::VIDEO_INPUT_HDMI),
        "music-box-outline" => Some(icons::MUSIC_BOX_OUTLINE),
        "timer-remove-outline" => Some(icons::TIMER_REMOVE_OUTLINE),
        "folder-hidden" => Some(icons::FOLDER_HIDDEN),
        "file-send" => Some(icons::FILE_SEND),
        #[allow(deprecated)]
        "language-php" => {
            #[cfg(feature = "pyo3")]
            {
                PyDeprecationWarning::new_err("The icon 'language-php' is deprecated.").print(py);
            }
            Some(icons::LANGUAGE_PHP)
        }
        "database-alert-outline" => Some(icons::DATABASE_ALERT_OUTLINE),
        "stop-circle" => Some(icons::STOP_CIRCLE),
        #[allow(deprecated)]
        "dot-net" => {
            #[cfg(feature = "pyo3")]
            {
                PyDeprecationWarning::new_err("The icon 'dot-net' is deprecated.").print(py);
            }
            Some(icons::DOT_NET)
        }
        "call-received" => Some(icons::CALL_RECEIVED),
        #[allow(deprecated)]
        "microsoft-xbox-controller-menu" => {
            #[cfg(feature = "pyo3")]
            {
                PyDeprecationWarning::new_err(
                    "The icon 'microsoft-xbox-controller-menu' is deprecated.",
                )
                .print(py);
            }
            Some(icons::MICROSOFT_XBOX_CONTROLLER_MENU)
        }
        "tag-arrow-left-outline" => Some(icons::TAG_ARROW_LEFT_OUTLINE),
        "microwave" => Some(icons::MICROWAVE),
        "lightbulb-off" => Some(icons::LIGHTBULB_OFF),
        "anchor" => Some(icons::ANCHOR),
        "diving-scuba" => Some(icons::DIVING_SCUBA),
        "wifi-plus" => Some(icons::WIFI_PLUS),
        "numeric-9-plus-circle" => Some(icons::NUMERIC_9_PLUS_CIRCLE),
        "ev-plug-chademo" => Some(icons::EV_PLUG_CHADEMO),
        "room-service-outline" => Some(icons::ROOM_SERVICE_OUTLINE),
        "scissors-cutting" => Some(icons::SCISSORS_CUTTING),
        "virus-outline" => Some(icons::VIRUS_OUTLINE),
        "lock-percent-open-outline" => Some(icons::LOCK_PERCENT_OPEN_OUTLINE),
        "bus-double-decker" => Some(icons::BUS_DOUBLE_DECKER),
        "database-cog" => Some(icons::DATABASE_COG),
        #[allow(deprecated)]
        "google-glass" => {
            #[cfg(feature = "pyo3")]
            {
                PyDeprecationWarning::new_err("The icon 'google-glass' is deprecated.").print(py);
            }
            Some(icons::GOOGLE_GLASS)
        }
        "diving" => Some(icons::DIVING),
        "bookmark-music" => Some(icons::BOOKMARK_MUSIC),
        "swap-horizontal-bold" => Some(icons::SWAP_HORIZONTAL_BOLD),
        "camera-wireless" => Some(icons::CAMERA_WIRELESS),
        "printer-alert" => Some(icons::PRINTER_ALERT),
        "text" => Some(icons::TEXT),
        "file-remove-outline" => Some(icons::FILE_REMOVE_OUTLINE),
        "atv" => Some(icons::ATV),
        "cog-sync" => Some(icons::COG_SYNC),
        "text-long" => Some(icons::TEXT_LONG),
        "nfc-search-variant" => Some(icons::NFC_SEARCH_VARIANT),
        #[allow(deprecated)]
        "emby" => {
            #[cfg(feature = "pyo3")]
            {
                PyDeprecationWarning::new_err("The icon 'emby' is deprecated.").print(py);
            }
            Some(icons::EMBY)
        }
        "subway-alert-variant" => Some(icons::SUBWAY_ALERT_VARIANT),
        "beaker-question" => Some(icons::BEAKER_QUESTION),
        "home-plus-outline" => Some(icons::HOME_PLUS_OUTLINE),
        "calendar-clock-outline" => Some(icons::CALENDAR_CLOCK_OUTLINE),
        "pizza" => Some(icons::PIZZA),
        "sigma-lower" => Some(icons::SIGMA_LOWER),
        "book" => Some(icons::BOOK),
        "kite-outline" => Some(icons::KITE_OUTLINE),
        "speaker-multiple" => Some(icons::SPEAKER_MULTIPLE),
        "coach-lamp-variant" => Some(icons::COACH_LAMP_VARIANT),
        "phone-bluetooth-outline" => Some(icons::PHONE_BLUETOOTH_OUTLINE),
        "gamepad-circle-left" => Some(icons::GAMEPAD_CIRCLE_LEFT),
        "wifi-lock-open" => Some(icons::WIFI_LOCK_OPEN),
        "human-male-child" => Some(icons::HUMAN_MALE_CHILD),
        "flash-outline" => Some(icons::FLASH_OUTLINE),
        "atom-variant" => Some(icons::ATOM_VARIANT),
        "image-edit" => Some(icons::IMAGE_EDIT),
        "home-alert" => Some(icons::HOME_ALERT),
        "application-edit" => Some(icons::APPLICATION_EDIT),
        #[allow(deprecated)]
        "cryengine" => {
            #[cfg(feature = "pyo3")]
            {
                PyDeprecationWarning::new_err("The icon 'cryengine' is deprecated.").print(py);
            }
            Some(icons::CRYENGINE)
        }
        "chess-knight" => Some(icons::CHESS_KNIGHT),
        "arrow-left-right-bold" => Some(icons::ARROW_LEFT_RIGHT_BOLD),
        "emoticon" => Some(icons::EMOTICON),
        "car-light-dimmed" => Some(icons::CAR_LIGHT_DIMMED),
        "account-tag-outline" => Some(icons::ACCOUNT_TAG_OUTLINE),
        "contain-start" => Some(icons::CONTAIN_START),
        "format-list-checkbox" => Some(icons::FORMAT_LIST_CHECKBOX),
        "heart-multiple" => Some(icons::HEART_MULTIPLE),
        "light-switch" => Some(icons::LIGHT_SWITCH),
        "routes-clock" => Some(icons::ROUTES_CLOCK),
        "credit-card-check" => Some(icons::CREDIT_CARD_CHECK),
        "close-box-multiple" => Some(icons::CLOSE_BOX_MULTIPLE),
        #[allow(deprecated)]
        "oci" => {
            #[cfg(feature = "pyo3")]
            {
                PyDeprecationWarning::new_err("The icon 'oci' is deprecated.").print(py);
            }
            Some(icons::OCI)
        }
        #[allow(deprecated)]
        "microsoft-xbox-controller-battery-full" => {
            #[cfg(feature = "pyo3")]
            {
                PyDeprecationWarning::new_err(
                    "The icon 'microsoft-xbox-controller-battery-full' is deprecated.",
                )
                .print(py);
            }
            Some(icons::MICROSOFT_XBOX_CONTROLLER_BATTERY_FULL)
        }
        "seat-recline-extra" => Some(icons::SEAT_RECLINE_EXTRA),
        "volcano-outline" => Some(icons::VOLCANO_OUTLINE),
        "timeline-text-outline" => Some(icons::TIMELINE_TEXT_OUTLINE),
        "account-music-outline" => Some(icons::ACCOUNT_MUSIC_OUTLINE),
        #[allow(deprecated)]
        "microsoft-powerpoint" => {
            #[cfg(feature = "pyo3")]
            {
                PyDeprecationWarning::new_err("The icon 'microsoft-powerpoint' is deprecated.")
                    .print(py);
            }
            Some(icons::MICROSOFT_POWERPOINT)
        }
        "pasta" => Some(icons::PASTA),
        "content-copy" => Some(icons::CONTENT_COPY),
        "account-filter-outline" => Some(icons::ACCOUNT_FILTER_OUTLINE),
        "folder-off" => Some(icons::FOLDER_OFF),
        "relation-zero-or-one-to-zero-or-one" => Some(icons::RELATION_ZERO_OR_ONE_TO_ZERO_OR_ONE),
        "account-supervisor-circle" => Some(icons::ACCOUNT_SUPERVISOR_CIRCLE),
        "credit-card-lock-outline" => Some(icons::CREDIT_CARD_LOCK_OUTLINE),
        "note-minus-outline" => Some(icons::NOTE_MINUS_OUTLINE),
        "send-check" => Some(icons::SEND_CHECK),
        "football-australian" => Some(icons::FOOTBALL_AUSTRALIAN),
        "circle-small" => Some(icons::CIRCLE_SMALL),
        "file-table-box-multiple-outline" => Some(icons::FILE_TABLE_BOX_MULTIPLE_OUTLINE),
        "chart-timeline-variant-shimmer" => Some(icons::CHART_TIMELINE_VARIANT_SHIMMER),
        "repeat-variant" => Some(icons::REPEAT_VARIANT),
        "cloud-percent-outline" => Some(icons::CLOUD_PERCENT_OUTLINE),
        "diversify" => Some(icons::DIVERSIFY),
        "data-matrix-plus" => Some(icons::DATA_MATRIX_PLUS),
        "cup-off-outline" => Some(icons::CUP_OFF_OUTLINE),
        "heart-plus" => Some(icons::HEART_PLUS),
        "alarm-multiple" => Some(icons::ALARM_MULTIPLE),
        "folder-information" => Some(icons::FOLDER_INFORMATION),
        "bed-queen" => Some(icons::BED_QUEEN),
        #[allow(deprecated)]
        "origin" => {
            #[cfg(feature = "pyo3")]
            {
                PyDeprecationWarning::new_err("The icon 'origin' is deprecated.").print(py);
            }
            Some(icons::ORIGIN)
        }
        "forum-remove" => Some(icons::FORUM_REMOVE),
        "clipboard-text-clock" => Some(icons::CLIPBOARD_TEXT_CLOCK),
        "skew-less" => Some(icons::SKEW_LESS),
        "wifi-strength-2" => Some(icons::WIFI_STRENGTH_2),
        "radio-am" => Some(icons::RADIO_AM),
        "timetable" => Some(icons::TIMETABLE),
        "eye-circle" => Some(icons::EYE_CIRCLE),
        "book-cog" => Some(icons::BOOK_COG),
        "format-list-bulleted" => Some(icons::FORMAT_LIST_BULLETED),
        "library-outline" => Some(icons::LIBRARY_OUTLINE),
        "train-car-passenger-door" => Some(icons::TRAIN_CAR_PASSENGER_DOOR),
        "axis-z-rotate-clockwise" => Some(icons::AXIS_Z_ROTATE_CLOCKWISE),
        "subtitles" => Some(icons::SUBTITLES),
        "water-thermometer" => Some(icons::WATER_THERMOMETER),
        "clock-time-seven-outline" => Some(icons::CLOCK_TIME_SEVEN_OUTLINE),
        "mouse-bluetooth" => Some(icons::MOUSE_BLUETOOTH),
        "chat-remove" => Some(icons::CHAT_REMOVE),
        _ => None,
    }
}
