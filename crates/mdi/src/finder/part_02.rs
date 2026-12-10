// This file was generated. DO NOT EDIT.
use crate::{Icon, icons};

#[cfg(feature = "pyo3")]
use pyo3::exceptions::PyDeprecationWarning;

#[cfg(feature = "pyo3")]
use pyo3::prelude::*;

pub(super) fn find_part_2(#[cfg(feature = "pyo3")] py: Python, slug: &str) -> Option<Icon> {
    match slug {
        #[allow(deprecated)]
        "microsoft-windows-classic" => {
            #[cfg(feature = "pyo3")]
            {
                PyDeprecationWarning::new_err(
                    "The icon 'microsoft-windows-classic' is deprecated.",
                )
                .print(py);
            }
            Some(icons::MICROSOFT_WINDOWS_CLASSIC)
        }
        "bike-fast" => Some(icons::BIKE_FAST),
        "folder-heart-outline" => Some(icons::FOLDER_HEART_OUTLINE),
        "map-marker-path" => Some(icons::MAP_MARKER_PATH),
        "ssh" => Some(icons::SSH),
        "slide" => Some(icons::SLIDE),
        "book-plus-outline" => Some(icons::BOOK_PLUS_OUTLINE),
        "flower" => Some(icons::FLOWER),
        "music-accidental-double-sharp" => Some(icons::MUSIC_ACCIDENTAL_DOUBLE_SHARP),
        "file-rotate-right-outline" => Some(icons::FILE_ROTATE_RIGHT_OUTLINE),
        "comment-arrow-right-outline" => Some(icons::COMMENT_ARROW_RIGHT_OUTLINE),
        "database-import" => Some(icons::DATABASE_IMPORT),
        "application-outline" => Some(icons::APPLICATION_OUTLINE),
        "head-remove" => Some(icons::HEAD_REMOVE),
        "upload-multiple" => Some(icons::UPLOAD_MULTIPLE),
        "relation-one-or-many-to-zero-or-many" => Some(icons::RELATION_ONE_OR_MANY_TO_ZERO_OR_MANY),
        "hexagon-multiple-outline" => Some(icons::HEXAGON_MULTIPLE_OUTLINE),
        "view-gallery-outline" => Some(icons::VIEW_GALLERY_OUTLINE),
        "movie-off" => Some(icons::MOVIE_OFF),
        "alpha-b-circle-outline" => Some(icons::ALPHA_B_CIRCLE_OUTLINE),
        "comment-multiple" => Some(icons::COMMENT_MULTIPLE),
        "mine" => Some(icons::MINE),
        "file-powerpoint-box" => Some(icons::FILE_POWERPOINT_BOX),
        "desktop-tower" => Some(icons::DESKTOP_TOWER),
        "kangaroo" => Some(icons::KANGAROO),
        "doorbell-video" => Some(icons::DOORBELL_VIDEO),
        "alpha-x-circle-outline" => Some(icons::ALPHA_X_CIRCLE_OUTLINE),
        "sphere-off" => Some(icons::SPHERE_OFF),
        "clipboard-plus-outline" => Some(icons::CLIPBOARD_PLUS_OUTLINE),
        "file-image-minus" => Some(icons::FILE_IMAGE_MINUS),
        "credit-card-refresh" => Some(icons::CREDIT_CARD_REFRESH),
        "magnify-close" => Some(icons::MAGNIFY_CLOSE),
        "emoticon-devil-outline" => Some(icons::EMOTICON_DEVIL_OUTLINE),
        "numeric-9-box" => Some(icons::NUMERIC_9_BOX),
        "temperature-celsius" => Some(icons::TEMPERATURE_CELSIUS),
        "invoice-check-outline" => Some(icons::INVOICE_CHECK_OUTLINE),
        "screw-lag" => Some(icons::SCREW_LAG),
        "star-minus" => Some(icons::STAR_MINUS),
        "file-image-marker-outline" => Some(icons::FILE_IMAGE_MARKER_OUTLINE),
        "select-multiple-marker" => Some(icons::SELECT_MULTIPLE_MARKER),
        "pause-box" => Some(icons::PAUSE_BOX),
        "square-off" => Some(icons::SQUARE_OFF),
        "usb-flash-drive" => Some(icons::USB_FLASH_DRIVE),
        "ipod" => Some(icons::IPOD),
        "hand-extended" => Some(icons::HAND_EXTENDED),
        "star-off" => Some(icons::STAR_OFF),
        "invoice-edit-outline" => Some(icons::INVOICE_EDIT_OUTLINE),
        "cloud-plus" => Some(icons::CLOUD_PLUS),
        "download-circle-outline" => Some(icons::DOWNLOAD_CIRCLE_OUTLINE),
        "arrow-bottom-left" => Some(icons::ARROW_BOTTOM_LEFT),
        "fit-to-screen-outline" => Some(icons::FIT_TO_SCREEN_OUTLINE),
        "border-right-variant" => Some(icons::BORDER_RIGHT_VARIANT),
        "cloud-braces" => Some(icons::CLOUD_BRACES),
        "prescription" => Some(icons::PRESCRIPTION),
        "key-arrow-right" => Some(icons::KEY_ARROW_RIGHT),
        "format-text-rotation-down" => Some(icons::FORMAT_TEXT_ROTATION_DOWN),
        "headset-dock" => Some(icons::HEADSET_DOCK),
        "video-input-scart" => Some(icons::VIDEO_INPUT_SCART),
        "water-check-outline" => Some(icons::WATER_CHECK_OUTLINE),
        "thermometer-low" => Some(icons::THERMOMETER_LOW),
        "align-horizontal-distribute" => Some(icons::ALIGN_HORIZONTAL_DISTRIBUTE),
        "select-off" => Some(icons::SELECT_OFF),
        "view-parallel-outline" => Some(icons::VIEW_PARALLEL_OUTLINE),
        "headset-off" => Some(icons::HEADSET_OFF),
        "filter-minus" => Some(icons::FILTER_MINUS),
        "keyboard-tab" => Some(icons::KEYBOARD_TAB),
        "table-heart" => Some(icons::TABLE_HEART),
        "music-note-quarter" => Some(icons::MUSIC_NOTE_QUARTER),
        "podcast" => Some(icons::PODCAST),
        "fraction-one-half" => Some(icons::FRACTION_ONE_HALF),
        "alpha-q-box" => Some(icons::ALPHA_Q_BOX),
        "cellphone-screenshot" => Some(icons::CELLPHONE_SCREENSHOT),
        "sort-numeric-descending-variant" => Some(icons::SORT_NUMERIC_DESCENDING_VARIANT),
        "image-filter-hdr" => Some(icons::IMAGE_FILTER_HDR),
        "knob" => Some(icons::KNOB),
        "radiology-box" => Some(icons::RADIOLOGY_BOX),
        "axe" => Some(icons::AXE),
        "currency-rial" => Some(icons::CURRENCY_RIAL),
        #[allow(deprecated)]
        "odnoklassniki" => {
            #[cfg(feature = "pyo3")]
            {
                PyDeprecationWarning::new_err("The icon 'odnoklassniki' is deprecated.").print(py);
            }
            Some(icons::ODNOKLASSNIKI)
        }
        "coffee-off-outline" => Some(icons::COFFEE_OFF_OUTLINE),
        "select-color" => Some(icons::SELECT_COLOR),
        "battery-30" => Some(icons::BATTERY_30),
        "plus-outline" => Some(icons::PLUS_OUTLINE),
        "send-variant-clock-outline" => Some(icons::SEND_VARIANT_CLOCK_OUTLINE),
        "zodiac-gemini" => Some(icons::ZODIAC_GEMINI),
        "information-slab-box" => Some(icons::INFORMATION_SLAB_BOX),
        "thermometer-bluetooth" => Some(icons::THERMOMETER_BLUETOOTH),
        "mower-bag-on" => Some(icons::MOWER_BAG_ON),
        "keyboard-outline" => Some(icons::KEYBOARD_OUTLINE),
        "train-car-box" => Some(icons::TRAIN_CAR_BOX),
        "television-off" => Some(icons::TELEVISION_OFF),
        "forum-outline" => Some(icons::FORUM_OUTLINE),
        "electric-switch-closed" => Some(icons::ELECTRIC_SWITCH_CLOSED),
        "table-column" => Some(icons::TABLE_COLUMN),
        "cup" => Some(icons::CUP),
        "truck-off-road" => Some(icons::TRUCK_OFF_ROAD),
        "credit-card-settings" => Some(icons::CREDIT_CARD_SETTINGS),
        "invoice-text-edit" => Some(icons::INVOICE_TEXT_EDIT),
        "tray-arrow-down" => Some(icons::TRAY_ARROW_DOWN),
        "message-text-lock-outline" => Some(icons::MESSAGE_TEXT_LOCK_OUTLINE),
        "dns" => Some(icons::DNS),
        "peanut-outline" => Some(icons::PEANUT_OUTLINE),
        "cloud-alert" => Some(icons::CLOUD_ALERT),
        "format-list-numbered" => Some(icons::FORMAT_LIST_NUMBERED),
        "waterfall" => Some(icons::WATERFALL),
        "rotate-orbit" => Some(icons::ROTATE_ORBIT),
        "ev-plug-ccs1" => Some(icons::EV_PLUG_CCS1),
        "square-circle" => Some(icons::SQUARE_CIRCLE),
        "cheese" => Some(icons::CHEESE),
        "bookmark-remove" => Some(icons::BOOKMARK_REMOVE),
        "view-dashboard-edit" => Some(icons::VIEW_DASHBOARD_EDIT),
        "timeline-check" => Some(icons::TIMELINE_CHECK),
        "arrow-collapse-vertical" => Some(icons::ARROW_COLLAPSE_VERTICAL),
        "coffee-maker-check-outline" => Some(icons::COFFEE_MAKER_CHECK_OUTLINE),
        "battery-positive" => Some(icons::BATTERY_POSITIVE),
        "mailbox-up-outline" => Some(icons::MAILBOX_UP_OUTLINE),
        "database-remove-outline" => Some(icons::DATABASE_REMOVE_OUTLINE),
        "file-cancel-outline" => Some(icons::FILE_CANCEL_OUTLINE),
        "home-export-outline" => Some(icons::HOME_EXPORT_OUTLINE),
        "inbox-arrow-up-outline" => Some(icons::INBOX_ARROW_UP_OUTLINE),
        "baby" => Some(icons::BABY),
        "tooltip-minus-outline" => Some(icons::TOOLTIP_MINUS_OUTLINE),
        "receipt-text" => Some(icons::RECEIPT_TEXT),
        "format-quote-open-outline" => Some(icons::FORMAT_QUOTE_OPEN_OUTLINE),
        "harddisk-plus" => Some(icons::HARDDISK_PLUS),
        "credit-card-off" => Some(icons::CREDIT_CARD_OFF),
        "table-remove" => Some(icons::TABLE_REMOVE),
        "circle-slice-2" => Some(icons::CIRCLE_SLICE_2),
        "drag-variant" => Some(icons::DRAG_VARIANT),
        "dots-grid" => Some(icons::DOTS_GRID),
        "alpha-d" => Some(icons::ALPHA_D),
        "keyboard-tab-reverse" => Some(icons::KEYBOARD_TAB_REVERSE),
        "movie-open-play" => Some(icons::MOVIE_OPEN_PLAY),
        #[allow(deprecated)]
        "slack" => {
            #[cfg(feature = "pyo3")]
            {
                PyDeprecationWarning::new_err("The icon 'slack' is deprecated.").print(py);
            }
            Some(icons::SLACK)
        }
        "keyboard-f10" => Some(icons::KEYBOARD_F10),
        "pill-off" => Some(icons::PILL_OFF),
        "expand-all" => Some(icons::EXPAND_ALL),
        "numeric-3-box" => Some(icons::NUMERIC_3_BOX),
        "numeric-0-box-multiple" => Some(icons::NUMERIC_0_BOX_MULTIPLE),
        "window-restore" => Some(icons::WINDOW_RESTORE),
        "guitar-pick-outline" => Some(icons::GUITAR_PICK_OUTLINE),
        "email-seal" => Some(icons::EMAIL_SEAL),
        "filter-multiple-outline" => Some(icons::FILTER_MULTIPLE_OUTLINE),
        "lamp" => Some(icons::LAMP),
        "currency-ngn" => Some(icons::CURRENCY_NGN),
        "seal-variant" => Some(icons::SEAL_VARIANT),
        "bed-queen-outline" => Some(icons::BED_QUEEN_OUTLINE),
        "wifi-strength-4-lock-open" => Some(icons::WIFI_STRENGTH_4_LOCK_OPEN),
        "clock-out" => Some(icons::CLOCK_OUT),
        "lock-percent-open-variant-outline" => Some(icons::LOCK_PERCENT_OPEN_VARIANT_OUTLINE),
        "head-snowflake-outline" => Some(icons::HEAD_SNOWFLAKE_OUTLINE),
        "crosshairs-off" => Some(icons::CROSSHAIRS_OFF),
        "battery-10" => Some(icons::BATTERY_10),
        "crown" => Some(icons::CROWN),
        "square-root" => Some(icons::SQUARE_ROOT),
        "camera-iris" => Some(icons::CAMERA_IRIS),
        "format-clear" => Some(icons::FORMAT_CLEAR),
        "ghost-off" => Some(icons::GHOST_OFF),
        "message-text-lock" => Some(icons::MESSAGE_TEXT_LOCK),
        "sort-variant-off" => Some(icons::SORT_VARIANT_OFF),
        #[allow(deprecated)]
        "stack-exchange" => {
            #[cfg(feature = "pyo3")]
            {
                PyDeprecationWarning::new_err("The icon 'stack-exchange' is deprecated.").print(py);
            }
            Some(icons::STACK_EXCHANGE)
        }
        "not-equal" => Some(icons::NOT_EQUAL),
        "seat-legroom-extra" => Some(icons::SEAT_LEGROOM_EXTRA),
        "gradient-horizontal" => Some(icons::GRADIENT_HORIZONTAL),
        "nintendo-game-boy" => Some(icons::NINTENDO_GAME_BOY),
        "kettle-pour-over" => Some(icons::KETTLE_POUR_OVER),
        #[allow(deprecated)]
        "apple-finder" => {
            #[cfg(feature = "pyo3")]
            {
                PyDeprecationWarning::new_err("The icon 'apple-finder' is deprecated.").print(py);
            }
            Some(icons::APPLE_FINDER)
        }
        "chat-alert" => Some(icons::CHAT_ALERT),
        "basket-remove" => Some(icons::BASKET_REMOVE),
        "text-short" => Some(icons::TEXT_SHORT),
        "battery-charging-60" => Some(icons::BATTERY_CHARGING_60),
        "map-marker-multiple-outline" => Some(icons::MAP_MARKER_MULTIPLE_OUTLINE),
        "image-search-outline" => Some(icons::IMAGE_SEARCH_OUTLINE),
        "hubspot" => Some(icons::HUBSPOT),
        "car-light-fog" => Some(icons::CAR_LIGHT_FOG),
        "speedometer-medium" => Some(icons::SPEEDOMETER_MEDIUM),
        "led-strip-variant" => Some(icons::LED_STRIP_VARIANT),
        "message-bookmark-outline" => Some(icons::MESSAGE_BOOKMARK_OUTLINE),
        "mouse-move-vertical" => Some(icons::MOUSE_MOVE_VERTICAL),
        "timer-cancel" => Some(icons::TIMER_CANCEL),
        "timer-outline" => Some(icons::TIMER_OUTLINE),
        "magnify-remove-outline" => Some(icons::MAGNIFY_REMOVE_OUTLINE),
        "map-marker-plus" => Some(icons::MAP_MARKER_PLUS),
        "palette-swatch-variant" => Some(icons::PALETTE_SWATCH_VARIANT),
        "account-box" => Some(icons::ACCOUNT_BOX),
        "car-3-plus" => Some(icons::CAR_3_PLUS),
        "hexagon-slice-5" => Some(icons::HEXAGON_SLICE_5),
        "weather-partly-snowy" => Some(icons::WEATHER_PARTLY_SNOWY),
        "file-eye-outline" => Some(icons::FILE_EYE_OUTLINE),
        "file-gif-box" => Some(icons::FILE_GIF_BOX),
        "percent" => Some(icons::PERCENT),
        "clock-plus-outline" => Some(icons::CLOCK_PLUS_OUTLINE),
        "folder-home" => Some(icons::FOLDER_HOME),
        "folder-text-outline" => Some(icons::FOLDER_TEXT_OUTLINE),
        "checkbox-blank-circle-outline" => Some(icons::CHECKBOX_BLANK_CIRCLE_OUTLINE),
        "home-analytics" => Some(icons::HOME_ANALYTICS),
        "wall-sconce-flat-variant-outline" => Some(icons::WALL_SCONCE_FLAT_VARIANT_OUTLINE),
        "alarm-note-off" => Some(icons::ALARM_NOTE_OFF),
        "bug-play-outline" => Some(icons::BUG_PLAY_OUTLINE),
        "close-thick" => Some(icons::CLOSE_THICK),
        _ => None,
    }
}
