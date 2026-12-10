// This file was generated. DO NOT EDIT.
use crate::{Icon, icons};

#[cfg(feature = "pyo3")]
use pyo3::exceptions::PyDeprecationWarning;

#[cfg(feature = "pyo3")]
use pyo3::prelude::*;

pub(super) fn find_part_37(#[cfg(feature = "pyo3")] py: Python, slug: &str) -> Option<Icon> {
    match slug {
        "marker" => Some(icons::MARKER),
        "airplane-edit" => Some(icons::AIRPLANE_EDIT),
        "folder-arrow-left-right-outline" => Some(icons::FOLDER_ARROW_LEFT_RIGHT_OUTLINE),
        #[allow(deprecated)]
        "youtube-tv" => {
            #[cfg(feature = "pyo3")]
            {
                PyDeprecationWarning::new_err("The icon 'youtube-tv' is deprecated.").print(py);
            }
            Some(icons::YOUTUBE_TV)
        }
        "image-filter-center-focus-weak" => Some(icons::IMAGE_FILTER_CENTER_FOCUS_WEAK),
        "video-plus-outline" => Some(icons::VIDEO_PLUS_OUTLINE),
        "movie-search-outline" => Some(icons::MOVIE_SEARCH_OUTLINE),
        "chili-hot" => Some(icons::CHILI_HOT),
        "human-queue" => Some(icons::HUMAN_QUEUE),
        "tooltip-account" => Some(icons::TOOLTIP_ACCOUNT),
        "printer-pos" => Some(icons::PRINTER_POS),
        "arrow-u-up-right-bold" => Some(icons::ARROW_U_UP_RIGHT_BOLD),
        "headphones-settings" => Some(icons::HEADPHONES_SETTINGS),
        "briefcase-clock" => Some(icons::BRIEFCASE_CLOCK),
        "network-strength-4" => Some(icons::NETWORK_STRENGTH_4),
        "flare" => Some(icons::FLARE),
        "arrow-bottom-right-bold-box" => Some(icons::ARROW_BOTTOM_RIGHT_BOLD_BOX),
        "firework" => Some(icons::FIREWORK),
        "receipt-text-outline" => Some(icons::RECEIPT_TEXT_OUTLINE),
        "key-variant" => Some(icons::KEY_VARIANT),
        "fridge-off" => Some(icons::FRIDGE_OFF),
        "integrated-circuit-chip" => Some(icons::INTEGRATED_CIRCUIT_CHIP),
        "hiking" => Some(icons::HIKING),
        "file-document-minus-outline" => Some(icons::FILE_DOCUMENT_MINUS_OUTLINE),
        "notebook-check" => Some(icons::NOTEBOOK_CHECK),
        "package-variant-closed-minus" => Some(icons::PACKAGE_VARIANT_CLOSED_MINUS),
        "car-brake-abs" => Some(icons::CAR_BRAKE_ABS),
        "attachment" => Some(icons::ATTACHMENT),
        "bluetooth-connect" => Some(icons::BLUETOOTH_CONNECT),
        "bank-off-outline" => Some(icons::BANK_OFF_OUTLINE),
        "bag-personal-outline" => Some(icons::BAG_PERSONAL_OUTLINE),
        "format-list-checks" => Some(icons::FORMAT_LIST_CHECKS),
        "tag-faces" => Some(icons::TAG_FACES),
        #[allow(deprecated)]
        "dev-to" => {
            #[cfg(feature = "pyo3")]
            {
                PyDeprecationWarning::new_err("The icon 'dev-to' is deprecated.").print(py);
            }
            Some(icons::DEV_TO)
        }
        "book-open-outline" => Some(icons::BOOK_OPEN_OUTLINE),
        "calendar-start-outline" => Some(icons::CALENDAR_START_OUTLINE),
        "rhombus" => Some(icons::RHOMBUS),
        "clock-remove" => Some(icons::CLOCK_REMOVE),
        "play-protected-content" => Some(icons::PLAY_PROTECTED_CONTENT),
        "set-none" => Some(icons::SET_NONE),
        "printer" => Some(icons::PRINTER),
        "robot-vacuum-variant-off" => Some(icons::ROBOT_VACUUM_VARIANT_OFF),
        "heart-plus-outline" => Some(icons::HEART_PLUS_OUTLINE),
        "map-marker-radius" => Some(icons::MAP_MARKER_RADIUS),
        "bell-plus" => Some(icons::BELL_PLUS),
        "ip-network" => Some(icons::IP_NETWORK),
        "format-text-rotation-up" => Some(icons::FORMAT_TEXT_ROTATION_UP),
        _ => None,
    }
}
