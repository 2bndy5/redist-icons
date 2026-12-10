// This file was generated. DO NOT EDIT.
use crate::{Icon, icons};

#[cfg(feature = "pyo3")]
use pyo3::exceptions::PyDeprecationWarning;

#[cfg(feature = "pyo3")]
use pyo3::prelude::*;

pub(super) fn find_part_17(#[cfg(feature = "pyo3")] py: Python, slug: &str) -> Option<Icon> {
    match slug {
        "alert-rhombus" => Some(icons::ALERT_RHOMBUS),
        "clock-time-three-outline" => Some(icons::CLOCK_TIME_THREE_OUTLINE),
        "head-flash" => Some(icons::HEAD_FLASH),
        "clock-time-one-outline" => Some(icons::CLOCK_TIME_ONE_OUTLINE),
        "boom-gate-arrow-down-outline" => Some(icons::BOOM_GATE_ARROW_DOWN_OUTLINE),
        "rv-truck" => Some(icons::RV_TRUCK),
        "puzzle-star-outline" => Some(icons::PUZZLE_STAR_OUTLINE),
        "database-refresh-outline" => Some(icons::DATABASE_REFRESH_OUTLINE),
        "book-music" => Some(icons::BOOK_MUSIC),
        "skip-next-circle" => Some(icons::SKIP_NEXT_CIRCLE),
        "bike-pedal-clipless" => Some(icons::BIKE_PEDAL_CLIPLESS),
        "arrow-u-left-top-bold" => Some(icons::ARROW_U_LEFT_TOP_BOLD),
        "alpha-j-box" => Some(icons::ALPHA_J_BOX),
        "form-textbox-lock" => Some(icons::FORM_TEXTBOX_LOCK),
        #[allow(deprecated)]
        "nintendo-wii" => {
            #[cfg(feature = "pyo3")]
            {
                PyDeprecationWarning::new_err("The icon 'nintendo-wii' is deprecated.").print(py);
            }
            Some(icons::NINTENDO_WII)
        }
        "book-remove-multiple-outline" => Some(icons::BOOK_REMOVE_MULTIPLE_OUTLINE),
        "invoice-minus-outline" => Some(icons::INVOICE_MINUS_OUTLINE),
        "credit-card-off-outline" => Some(icons::CREDIT_CARD_OFF_OUTLINE),
        "truck-remove-outline" => Some(icons::TRUCK_REMOVE_OUTLINE),
        "sunglasses" => Some(icons::SUNGLASSES),
        "source-branch-sync" => Some(icons::SOURCE_BRANCH_SYNC),
        "shield-link-variant" => Some(icons::SHIELD_LINK_VARIANT),
        "tag-arrow-down" => Some(icons::TAG_ARROW_DOWN),
        "distribute-horizontal-center" => Some(icons::DISTRIBUTE_HORIZONTAL_CENTER),
        "pine-tree-box" => Some(icons::PINE_TREE_BOX),
        "invoice" => Some(icons::INVOICE),
        "tag-arrow-down-outline" => Some(icons::TAG_ARROW_DOWN_OUTLINE),
        "axis-x-rotate-counterclockwise" => Some(icons::AXIS_X_ROTATE_COUNTERCLOCKWISE),
        "border-none-variant" => Some(icons::BORDER_NONE_VARIANT),
        "vector-polyline" => Some(icons::VECTOR_POLYLINE),
        "certificate" => Some(icons::CERTIFICATE),
        "file-plus-outline" => Some(icons::FILE_PLUS_OUTLINE),
        "math-log" => Some(icons::MATH_LOG),
        "comma" => Some(icons::COMMA),
        "lightbulb-on-20" => Some(icons::LIGHTBULB_ON_20),
        "air-humidifier" => Some(icons::AIR_HUMIDIFIER),
        "sort-bool-ascending" => Some(icons::SORT_BOOL_ASCENDING),
        "cards-spade-outline" => Some(icons::CARDS_SPADE_OUTLINE),
        "star-circle" => Some(icons::STAR_CIRCLE),
        "bank-minus" => Some(icons::BANK_MINUS),
        "escalator-box" => Some(icons::ESCALATOR_BOX),
        "decagram" => Some(icons::DECAGRAM),
        "mother-nurse" => Some(icons::MOTHER_NURSE),
        "button-cursor" => Some(icons::BUTTON_CURSOR),
        "broom" => Some(icons::BROOM),
        "file-certificate" => Some(icons::FILE_CERTIFICATE),
        "lock-open-alert" => Some(icons::LOCK_OPEN_ALERT),
        "puzzle-heart-outline" => Some(icons::PUZZLE_HEART_OUTLINE),
        "expansion-card" => Some(icons::EXPANSION_CARD),
        "relation-zero-or-many-to-one" => Some(icons::RELATION_ZERO_OR_MANY_TO_ONE),
        "biohazard" => Some(icons::BIOHAZARD),
        "rss-off" => Some(icons::RSS_OFF),
        "chevron-triple-down" => Some(icons::CHEVRON_TRIPLE_DOWN),
        "hydraulic-oil-level" => Some(icons::HYDRAULIC_OIL_LEVEL),
        "email-seal-outline" => Some(icons::EMAIL_SEAL_OUTLINE),
        "wave-arrow-up" => Some(icons::WAVE_ARROW_UP),
        "arrow-down-bold-box" => Some(icons::ARROW_DOWN_BOLD_BOX),
        "earth-off" => Some(icons::EARTH_OFF),
        "table-of-contents" => Some(icons::TABLE_OF_CONTENTS),
        "induction" => Some(icons::INDUCTION),
        "archive-sync-outline" => Some(icons::ARCHIVE_SYNC_OUTLINE),
        "view-week-outline" => Some(icons::VIEW_WEEK_OUTLINE),
        "arrow-right-bold-circle" => Some(icons::ARROW_RIGHT_BOLD_CIRCLE),
        "music-clef-alto" => Some(icons::MUSIC_CLEF_ALTO),
        "link" => Some(icons::LINK),
        "arrow-right" => Some(icons::ARROW_RIGHT),
        "alpha-y-circle" => Some(icons::ALPHA_Y_CIRCLE),
        "cards-heart" => Some(icons::CARDS_HEART),
        "account-remove-outline" => Some(icons::ACCOUNT_REMOVE_OUTLINE),
        "cookie-edit-outline" => Some(icons::COOKIE_EDIT_OUTLINE),
        "network-strength-4-cog" => Some(icons::NETWORK_STRENGTH_4_COG),
        "basket-unfill" => Some(icons::BASKET_UNFILL),
        "server" => Some(icons::SERVER),
        "account-tie-hat" => Some(icons::ACCOUNT_TIE_HAT),
        "message-processing-outline" => Some(icons::MESSAGE_PROCESSING_OUTLINE),
        "emoticon-tongue-outline" => Some(icons::EMOTICON_TONGUE_OUTLINE),
        "dishwasher" => Some(icons::DISHWASHER),
        "thermometer" => Some(icons::THERMOMETER),
        "city-variant" => Some(icons::CITY_VARIANT),
        "color-helper" => Some(icons::COLOR_HELPER),
        "comment-question-outline" => Some(icons::COMMENT_QUESTION_OUTLINE),
        "arrow-bottom-right" => Some(icons::ARROW_BOTTOM_RIGHT),
        "menu-open" => Some(icons::MENU_OPEN),
        "eye-off" => Some(icons::EYE_OFF),
        "arrow-right-drop-circle" => Some(icons::ARROW_RIGHT_DROP_CIRCLE),
        "image-minus" => Some(icons::IMAGE_MINUS),
        "tag-check" => Some(icons::TAG_CHECK),
        "numeric-7-box-multiple-outline" => Some(icons::NUMERIC_7_BOX_MULTIPLE_OUTLINE),
        "shoe-ballet" => Some(icons::SHOE_BALLET),
        "file-lock-open" => Some(icons::FILE_LOCK_OPEN),
        "ice-cream" => Some(icons::ICE_CREAM),
        "bus-alert" => Some(icons::BUS_ALERT),
        "alert-box-outline" => Some(icons::ALERT_BOX_OUTLINE),
        "eye-closed" => Some(icons::EYE_CLOSED),
        "delete-circle" => Some(icons::DELETE_CIRCLE),
        "pound-box" => Some(icons::POUND_BOX),
        "candy-outline" => Some(icons::CANDY_OUTLINE),
        "map-marker-remove-variant" => Some(icons::MAP_MARKER_REMOVE_VARIANT),
        "storefront-edit" => Some(icons::STOREFRONT_EDIT),
        "select-inverse" => Some(icons::SELECT_INVERSE),
        "newspaper-variant-outline" => Some(icons::NEWSPAPER_VARIANT_OUTLINE),
        #[allow(deprecated)]
        "language-html5" => {
            #[cfg(feature = "pyo3")]
            {
                PyDeprecationWarning::new_err("The icon 'language-html5' is deprecated.").print(py);
            }
            Some(icons::LANGUAGE_HTML5)
        }
        "cog" => Some(icons::COG),
        "flask-round-bottom-empty-outline" => Some(icons::FLASK_ROUND_BOTTOM_EMPTY_OUTLINE),
        "set-center" => Some(icons::SET_CENTER),
        "calendar-cursor-outline" => Some(icons::CALENDAR_CURSOR_OUTLINE),
        "view-stream" => Some(icons::VIEW_STREAM),
        "timeline-outline" => Some(icons::TIMELINE_OUTLINE),
        "lock" => Some(icons::LOCK),
        "printer-pos-check-outline" => Some(icons::PRINTER_POS_CHECK_OUTLINE),
        "database-eye" => Some(icons::DATABASE_EYE),
        "egg-fried" => Some(icons::EGG_FRIED),
        "chevron-up-circle-outline" => Some(icons::CHEVRON_UP_CIRCLE_OUTLINE),
        "eyedropper-remove" => Some(icons::EYEDROPPER_REMOVE),
        "battery-charging-outline" => Some(icons::BATTERY_CHARGING_OUTLINE),
        "camera-marker" => Some(icons::CAMERA_MARKER),
        "view-module-outline" => Some(icons::VIEW_MODULE_OUTLINE),
        #[allow(deprecated)]
        "google-maps" => {
            #[cfg(feature = "pyo3")]
            {
                PyDeprecationWarning::new_err("The icon 'google-maps' is deprecated.").print(py);
            }
            Some(icons::GOOGLE_MAPS)
        }
        "folder-alert" => Some(icons::FOLDER_ALERT),
        "doorbell" => Some(icons::DOORBELL),
        "earth-plus" => Some(icons::EARTH_PLUS),
        "octahedron-off" => Some(icons::OCTAHEDRON_OFF),
        "tooltip-text" => Some(icons::TOOLTIP_TEXT),
        "bugle" => Some(icons::BUGLE),
        "home-account" => Some(icons::HOME_ACCOUNT),
        "screen-rotation" => Some(icons::SCREEN_ROTATION),
        "moon-waning-crescent" => Some(icons::MOON_WANING_CRESCENT),
        "calendar-outline" => Some(icons::CALENDAR_OUTLINE),
        "arrow-top-left-bottom-right-bold" => Some(icons::ARROW_TOP_LEFT_BOTTOM_RIGHT_BOLD),
        "flask-empty" => Some(icons::FLASK_EMPTY),
        "notebook-heart" => Some(icons::NOTEBOOK_HEART),
        "bug-play" => Some(icons::BUG_PLAY),
        "square-medium" => Some(icons::SQUARE_MEDIUM),
        "shape-circle-plus" => Some(icons::SHAPE_CIRCLE_PLUS),
        "cart-minus" => Some(icons::CART_MINUS),
        "hand-back-right-off-outline" => Some(icons::HAND_BACK_RIGHT_OFF_OUTLINE),
        #[allow(deprecated)]
        "aws" => {
            #[cfg(feature = "pyo3")]
            {
                PyDeprecationWarning::new_err("The icon 'aws' is deprecated.").print(py);
            }
            Some(icons::AWS)
        }
        "focus-field-vertical" => Some(icons::FOCUS_FIELD_VERTICAL),
        "border-right" => Some(icons::BORDER_RIGHT),
        "arrow-projectile-multiple" => Some(icons::ARROW_PROJECTILE_MULTIPLE),
        "keyboard-f2" => Some(icons::KEYBOARD_F2),
        "tooltip-text-outline" => Some(icons::TOOLTIP_TEXT_OUTLINE),
        "party-popper" => Some(icons::PARTY_POPPER),
        "movie-open-cog-outline" => Some(icons::MOVIE_OPEN_COG_OUTLINE),
        "minus-circle-multiple-outline" => Some(icons::MINUS_CIRCLE_MULTIPLE_OUTLINE),
        "close-circle-multiple" => Some(icons::CLOSE_CIRCLE_MULTIPLE),
        "shower" => Some(icons::SHOWER),
        "flag-variant" => Some(icons::FLAG_VARIANT),
        "alpha-c-box-outline" => Some(icons::ALPHA_C_BOX_OUTLINE),
        "invoice-text-multiple" => Some(icons::INVOICE_TEXT_MULTIPLE),
        "square-off-outline" => Some(icons::SQUARE_OFF_OUTLINE),
        "radius-outline" => Some(icons::RADIUS_OUTLINE),
        "selection-multiple" => Some(icons::SELECTION_MULTIPLE),
        "format-horizontal-align-center" => Some(icons::FORMAT_HORIZONTAL_ALIGN_CENTER),
        "numeric-3" => Some(icons::NUMERIC_3),
        "comment" => Some(icons::COMMENT),
        "division" => Some(icons::DIVISION),
        "alpha-w-circle" => Some(icons::ALPHA_W_CIRCLE),
        "download-lock" => Some(icons::DOWNLOAD_LOCK),
        "movie-remove-outline" => Some(icons::MOVIE_REMOVE_OUTLINE),
        #[allow(deprecated)]
        "bitcoin" => {
            #[cfg(feature = "pyo3")]
            {
                PyDeprecationWarning::new_err("The icon 'bitcoin' is deprecated.").print(py);
            }
            Some(icons::BITCOIN)
        }
        "apps" => Some(icons::APPS),
        "shuffle" => Some(icons::SHUFFLE),
        "passport" => Some(icons::PASSPORT),
        "receipt-send-outline" => Some(icons::RECEIPT_SEND_OUTLINE),
        "aurora" => Some(icons::AURORA),
        "flag-off" => Some(icons::FLAG_OFF),
        "battery-80" => Some(icons::BATTERY_80),
        "upload-off" => Some(icons::UPLOAD_OFF),
        "car-side" => Some(icons::CAR_SIDE),
        "audio-input-stereo-minijack" => Some(icons::AUDIO_INPUT_STEREO_MINIJACK),
        "zodiac-aries" => Some(icons::ZODIAC_ARIES),
        "information-off-outline" => Some(icons::INFORMATION_OFF_OUTLINE),
        "truck-flatbed" => Some(icons::TRUCK_FLATBED),
        "wifi-cancel" => Some(icons::WIFI_CANCEL),
        "cursor-pointer" => Some(icons::CURSOR_POINTER),
        "axis-arrow-lock" => Some(icons::AXIS_ARROW_LOCK),
        "led-variant-off" => Some(icons::LED_VARIANT_OFF),
        "briefcase-check-outline" => Some(icons::BRIEFCASE_CHECK_OUTLINE),
        "map-marker-remove" => Some(icons::MAP_MARKER_REMOVE),
        "peace" => Some(icons::PEACE),
        "meditation" => Some(icons::MEDITATION),
        "bottle-wine-outline" => Some(icons::BOTTLE_WINE_OUTLINE),
        "store-settings" => Some(icons::STORE_SETTINGS),
        #[allow(deprecated)]
        "language-c" => {
            #[cfg(feature = "pyo3")]
            {
                PyDeprecationWarning::new_err("The icon 'language-c' is deprecated.").print(py);
            }
            Some(icons::LANGUAGE_C)
        }
        "horse" => Some(icons::HORSE),
        "cash-off" => Some(icons::CASH_OFF),
        "water" => Some(icons::WATER),
        "receipt-text-plus" => Some(icons::RECEIPT_TEXT_PLUS),
        "bag-carry-on-check" => Some(icons::BAG_CARRY_ON_CHECK),
        "archive-settings-outline" => Some(icons::ARCHIVE_SETTINGS_OUTLINE),
        "checkbook-arrow-right" => Some(icons::CHECKBOOK_ARROW_RIGHT),
        "folder-play-outline" => Some(icons::FOLDER_PLAY_OUTLINE),
        "cloud-cog-outline" => Some(icons::CLOUD_COG_OUTLINE),
        "plus-circle-outline" => Some(icons::PLUS_CIRCLE_OUTLINE),
        "clock-end" => Some(icons::CLOCK_END),
        "video-check" => Some(icons::VIDEO_CHECK),
        "printer-pos-cancel" => Some(icons::PRINTER_POS_CANCEL),
        "fridge-variant-outline" => Some(icons::FRIDGE_VARIANT_OUTLINE),
        "seat-recline-normal" => Some(icons::SEAT_RECLINE_NORMAL),
        _ => None,
    }
}
