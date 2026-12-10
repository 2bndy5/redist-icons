// This file was generated. DO NOT EDIT.
use crate::{Icon, icons};

#[cfg(feature = "pyo3")]
use pyo3::exceptions::PyDeprecationWarning;

#[cfg(feature = "pyo3")]
use pyo3::prelude::*;

pub(super) fn find_part_12(#[cfg(feature = "pyo3")] py: Python, slug: &str) -> Option<Icon> {
    match slug {
        "treasure-chest" => Some(icons::TREASURE_CHEST),
        "star-circle-outline" => Some(icons::STAR_CIRCLE_OUTLINE),
        "inbox-arrow-up" => Some(icons::INBOX_ARROW_UP),
        #[allow(deprecated)]
        "dropbox" => {
            #[cfg(feature = "pyo3")]
            {
                PyDeprecationWarning::new_err("The icon 'dropbox' is deprecated.").print(py);
            }
            Some(icons::DROPBOX)
        }
        "podium-gold" => Some(icons::PODIUM_GOLD),
        "file-cad-box" => Some(icons::FILE_CAD_BOX),
        "baseball" => Some(icons::BASEBALL),
        #[allow(deprecated)]
        "skype" => {
            #[cfg(feature = "pyo3")]
            {
                PyDeprecationWarning::new_err("The icon 'skype' is deprecated.").print(py);
            }
            Some(icons::SKYPE)
        }
        "arrow-u-down-left" => Some(icons::ARROW_U_DOWN_LEFT),
        #[allow(deprecated)]
        "google-analytics" => {
            #[cfg(feature = "pyo3")]
            {
                PyDeprecationWarning::new_err("The icon 'google-analytics' is deprecated.")
                    .print(py);
            }
            Some(icons::GOOGLE_ANALYTICS)
        }
        "weather-sunny" => Some(icons::WEATHER_SUNNY),
        "office-building-cog-outline" => Some(icons::OFFICE_BUILDING_COG_OUTLINE),
        "source-commit-end-local" => Some(icons::SOURCE_COMMIT_END_LOCAL),
        "keyboard-f12" => Some(icons::KEYBOARD_F12),
        "food-takeout-box" => Some(icons::FOOD_TAKEOUT_BOX),
        "washing-machine-off" => Some(icons::WASHING_MACHINE_OFF),
        "bicycle-basket" => Some(icons::BICYCLE_BASKET),
        "transfer-up" => Some(icons::TRANSFER_UP),
        "circle-half-full" => Some(icons::CIRCLE_HALF_FULL),
        "archive-off" => Some(icons::ARCHIVE_OFF),
        "led-strip-variant-off" => Some(icons::LED_STRIP_VARIANT_OFF),
        "currency-bdt" => Some(icons::CURRENCY_BDT),
        "wallet-plus-outline" => Some(icons::WALLET_PLUS_OUTLINE),
        "calendar-sync" => Some(icons::CALENDAR_SYNC),
        "format-font" => Some(icons::FORMAT_FONT),
        "folder-arrow-left-right" => Some(icons::FOLDER_ARROW_LEFT_RIGHT),
        "lock-open-outline" => Some(icons::LOCK_OPEN_OUTLINE),
        "rename-outline" => Some(icons::RENAME_OUTLINE),
        "comment-eye" => Some(icons::COMMENT_EYE),
        "lightbulb-fluorescent-tube" => Some(icons::LIGHTBULB_FLUORESCENT_TUBE),
        #[allow(deprecated)]
        "open-source-initiative" => {
            #[cfg(feature = "pyo3")]
            {
                PyDeprecationWarning::new_err("The icon 'open-source-initiative' is deprecated.")
                    .print(py);
            }
            Some(icons::OPEN_SOURCE_INITIATIVE)
        }
        "battery-charging-30" => Some(icons::BATTERY_CHARGING_30),
        "star-shooting-outline" => Some(icons::STAR_SHOOTING_OUTLINE),
        "file-image-plus-outline" => Some(icons::FILE_IMAGE_PLUS_OUTLINE),
        "tooltip-check" => Some(icons::TOOLTIP_CHECK),
        "office-building-outline" => Some(icons::OFFICE_BUILDING_OUTLINE),
        "gesture" => Some(icons::GESTURE),
        #[allow(deprecated)]
        "material-design" => {
            #[cfg(feature = "pyo3")]
            {
                PyDeprecationWarning::new_err("The icon 'material-design' is deprecated.")
                    .print(py);
            }
            Some(icons::MATERIAL_DESIGN)
        }
        "pen-remove" => Some(icons::PEN_REMOVE),
        "passport-remove" => Some(icons::PASSPORT_REMOVE),
        "tag-arrow-right" => Some(icons::TAG_ARROW_RIGHT),
        "alpha-p" => Some(icons::ALPHA_P),
        "face-man-profile" => Some(icons::FACE_MAN_PROFILE),
        "transmission-tower-off" => Some(icons::TRANSMISSION_TOWER_OFF),
        "lightning-bolt-circle" => Some(icons::LIGHTNING_BOLT_CIRCLE),
        "cigar-off" => Some(icons::CIGAR_OFF),
        "map-legend" => Some(icons::MAP_LEGEND),
        "function-variant" => Some(icons::FUNCTION_VARIANT),
        #[allow(deprecated)]
        "kodi" => {
            #[cfg(feature = "pyo3")]
            {
                PyDeprecationWarning::new_err("The icon 'kodi' is deprecated.").print(py);
            }
            Some(icons::KODI)
        }
        "relation-one-to-zero-or-many" => Some(icons::RELATION_ONE_TO_ZERO_OR_MANY),
        "note-remove-outline" => Some(icons::NOTE_REMOVE_OUTLINE),
        "medical-cotton-swab" => Some(icons::MEDICAL_COTTON_SWAB),
        "archive-star-outline" => Some(icons::ARCHIVE_STAR_OUTLINE),
        "loading" => Some(icons::LOADING),
        "store-cog-outline" => Some(icons::STORE_COG_OUTLINE),
        "lock-percent-open" => Some(icons::LOCK_PERCENT_OPEN),
        "torch" => Some(icons::TORCH),
        "book-clock-outline" => Some(icons::BOOK_CLOCK_OUTLINE),
        "numeric-9-circle" => Some(icons::NUMERIC_9_CIRCLE),
        "television-shimmer" => Some(icons::TELEVISION_SHIMMER),
        "wifi-star" => Some(icons::WIFI_STAR),
        "phone-dial" => Some(icons::PHONE_DIAL),
        "flask-off" => Some(icons::FLASK_OFF),
        "cloud-circle-outline" => Some(icons::CLOUD_CIRCLE_OUTLINE),
        "shield-sync" => Some(icons::SHIELD_SYNC),
        "fridge-industrial" => Some(icons::FRIDGE_INDUSTRIAL),
        "wifi-refresh" => Some(icons::WIFI_REFRESH),
        #[allow(deprecated)]
        "sass" => {
            #[cfg(feature = "pyo3")]
            {
                PyDeprecationWarning::new_err("The icon 'sass' is deprecated.").print(py);
            }
            Some(icons::SASS)
        }
        "food-steak-off" => Some(icons::FOOD_STEAK_OFF),
        "shredder" => Some(icons::SHREDDER),
        "keyboard-f8" => Some(icons::KEYBOARD_F8),
        "van-utility" => Some(icons::VAN_UTILITY),
        "invoice-text-plus-outline" => Some(icons::INVOICE_TEXT_PLUS_OUTLINE),
        "bookmark-multiple-outline" => Some(icons::BOOKMARK_MULTIPLE_OUTLINE),
        "battery-negative" => Some(icons::BATTERY_NEGATIVE),
        "eject-circle-outline" => Some(icons::EJECT_CIRCLE_OUTLINE),
        "usb-flash-drive-outline" => Some(icons::USB_FLASH_DRIVE_OUTLINE),
        "weather-sunset-up" => Some(icons::WEATHER_SUNSET_UP),
        "alphabet-latin" => Some(icons::ALPHABET_LATIN),
        "locker-multiple" => Some(icons::LOCKER_MULTIPLE),
        "movie-plus-outline" => Some(icons::MOVIE_PLUS_OUTLINE),
        "bug-outline" => Some(icons::BUG_OUTLINE),
        "camera-retake-outline" => Some(icons::CAMERA_RETAKE_OUTLINE),
        "message-text-fast-outline" => Some(icons::MESSAGE_TEXT_FAST_OUTLINE),
        #[allow(deprecated)]
        "pi-hole" => {
            #[cfg(feature = "pyo3")]
            {
                PyDeprecationWarning::new_err("The icon 'pi-hole' is deprecated.").print(py);
            }
            Some(icons::PI_HOLE)
        }
        "bulletin-board" => Some(icons::BULLETIN_BOARD),
        "smog" => Some(icons::SMOG),
        "dice-d6" => Some(icons::DICE_D6),
        "flask-round-bottom" => Some(icons::FLASK_ROUND_BOTTOM),
        "credit-card-edit-outline" => Some(icons::CREDIT_CARD_EDIT_OUTLINE),
        "minus-box-outline" => Some(icons::MINUS_BOX_OUTLINE),
        "wifi-strength-4-alert" => Some(icons::WIFI_STRENGTH_4_ALERT),
        "ornament" => Some(icons::ORNAMENT),
        "format-align-bottom" => Some(icons::FORMAT_ALIGN_BOTTOM),
        "clouds" => Some(icons::CLOUDS),
        "passport-plus" => Some(icons::PASSPORT_PLUS),
        "card-remove" => Some(icons::CARD_REMOVE),
        "network-strength-outline" => Some(icons::NETWORK_STRENGTH_OUTLINE),
        "diving-flippers" => Some(icons::DIVING_FLIPPERS),
        "mouse-left-click-outline" => Some(icons::MOUSE_LEFT_CLICK_OUTLINE),
        "alert-circle-check" => Some(icons::ALERT_CIRCLE_CHECK),
        "window-open-variant" => Some(icons::WINDOW_OPEN_VARIANT),
        "cast-audio-variant" => Some(icons::CAST_AUDIO_VARIANT),
        "chart-multiline" => Some(icons::CHART_MULTILINE),
        "skip-previous-outline" => Some(icons::SKIP_PREVIOUS_OUTLINE),
        "message-alert-outline" => Some(icons::MESSAGE_ALERT_OUTLINE),
        "plus-circle-multiple" => Some(icons::PLUS_CIRCLE_MULTIPLE),
        "fuel" => Some(icons::FUEL),
        "download-multiple" => Some(icons::DOWNLOAD_MULTIPLE),
        "calendar-export-outline" => Some(icons::CALENDAR_EXPORT_OUTLINE),
        "numeric-3-circle-outline" => Some(icons::NUMERIC_3_CIRCLE_OUTLINE),
        "invoice-arrow-left" => Some(icons::INVOICE_ARROW_LEFT),
        "dance-ballroom" => Some(icons::DANCE_BALLROOM),
        "message-flash" => Some(icons::MESSAGE_FLASH),
        "oil" => Some(icons::OIL),
        "truck-plus-outline" => Some(icons::TRUCK_PLUS_OUTLINE),
        "account-file-outline" => Some(icons::ACCOUNT_FILE_OUTLINE),
        "format-quote-close" => Some(icons::FORMAT_QUOTE_CLOSE),
        "gate-or" => Some(icons::GATE_OR),
        "glass-mug-variant" => Some(icons::GLASS_MUG_VARIANT),
        "hand-peace" => Some(icons::HAND_PEACE),
        "kettle-off" => Some(icons::KETTLE_OFF),
        "temperature-kelvin" => Some(icons::TEMPERATURE_KELVIN),
        "boombox" => Some(icons::BOOMBOX),
        "incognito-circle" => Some(icons::INCOGNITO_CIRCLE),
        "movie-filter" => Some(icons::MOVIE_FILTER),
        "battery-charging-wireless-70" => Some(icons::BATTERY_CHARGING_WIRELESS_70),
        "gas-burner" => Some(icons::GAS_BURNER),
        "battery-charging-wireless-40" => Some(icons::BATTERY_CHARGING_WIRELESS_40),
        "gauge" => Some(icons::GAUGE),
        "book-refresh-outline" => Some(icons::BOOK_REFRESH_OUTLINE),
        "chevron-right" => Some(icons::CHEVRON_RIGHT),
        "content-save-plus" => Some(icons::CONTENT_SAVE_PLUS),
        "alphabetical-variant" => Some(icons::ALPHABETICAL_VARIANT),
        "bread-slice-outline" => Some(icons::BREAD_SLICE_OUTLINE),
        "noodles" => Some(icons::NOODLES),
        "alarm-light-off" => Some(icons::ALARM_LIGHT_OFF),
        "invoice-plus-outline" => Some(icons::INVOICE_PLUS_OUTLINE),
        "phone" => Some(icons::PHONE),
        "transit-transfer" => Some(icons::TRANSIT_TRANSFER),
        #[allow(deprecated)]
        "language-haskell" => {
            #[cfg(feature = "pyo3")]
            {
                PyDeprecationWarning::new_err("The icon 'language-haskell' is deprecated.")
                    .print(py);
            }
            Some(icons::LANGUAGE_HASKELL)
        }
        "table-cancel" => Some(icons::TABLE_CANCEL),
        "table-key" => Some(icons::TABLE_KEY),
        "table-question" => Some(icons::TABLE_QUESTION),
        "movie-open-edit-outline" => Some(icons::MOVIE_OPEN_EDIT_OUTLINE),
        "water-check" => Some(icons::WATER_CHECK),
        "alpha-m-box" => Some(icons::ALPHA_M_BOX),
        "roman-numeral-4" => Some(icons::ROMAN_NUMERAL_4),
        #[allow(deprecated)]
        "linkedin" => {
            #[cfg(feature = "pyo3")]
            {
                PyDeprecationWarning::new_err("The icon 'linkedin' is deprecated.").print(py);
            }
            Some(icons::LINKEDIN)
        }
        "cloud-clock-outline" => Some(icons::CLOUD_CLOCK_OUTLINE),
        "home-minus-outline" => Some(icons::HOME_MINUS_OUTLINE),
        "link-box" => Some(icons::LINK_BOX),
        "alpha-p-circle-outline" => Some(icons::ALPHA_P_CIRCLE_OUTLINE),
        "head-remove-outline" => Some(icons::HEAD_REMOVE_OUTLINE),
        "image-multiple" => Some(icons::IMAGE_MULTIPLE),
        "printer-pos-pause" => Some(icons::PRINTER_POS_PAUSE),
        "tag-search-outline" => Some(icons::TAG_SEARCH_OUTLINE),
        "kettlebell" => Some(icons::KETTLEBELL),
        "table-cog" => Some(icons::TABLE_COG),
        "panorama-horizontal-outline" => Some(icons::PANORAMA_HORIZONTAL_OUTLINE),
        "speaker-wireless" => Some(icons::SPEAKER_WIRELESS),
        "dice-d4" => Some(icons::DICE_D4),
        "invoice-text-minus-outline" => Some(icons::INVOICE_TEXT_MINUS_OUTLINE),
        #[allow(deprecated)]
        "vlc" => {
            #[cfg(feature = "pyo3")]
            {
                PyDeprecationWarning::new_err("The icon 'vlc' is deprecated.").print(py);
            }
            Some(icons::VLC)
        }
        "eye-settings-outline" => Some(icons::EYE_SETTINGS_OUTLINE),
        "floor-lamp-outline" => Some(icons::FLOOR_LAMP_OUTLINE),
        "flag-variant-off" => Some(icons::FLAG_VARIANT_OFF),
        "hand-cycle" => Some(icons::HAND_CYCLE),
        "information-outline" => Some(icons::INFORMATION_OUTLINE),
        "theme-light-dark" => Some(icons::THEME_LIGHT_DARK),
        "axis-y-arrow-lock" => Some(icons::AXIS_Y_ARROW_LOCK),
        "shield-search" => Some(icons::SHIELD_SEARCH),
        "map-marker-radius-outline" => Some(icons::MAP_MARKER_RADIUS_OUTLINE),
        "file-settings-outline" => Some(icons::FILE_SETTINGS_OUTLINE),
        #[allow(deprecated)]
        "netflix" => {
            #[cfg(feature = "pyo3")]
            {
                PyDeprecationWarning::new_err("The icon 'netflix' is deprecated.").print(py);
            }
            Some(icons::NETFLIX)
        }
        "head-cog-outline" => Some(icons::HEAD_COG_OUTLINE),
        "kettle-outline" => Some(icons::KETTLE_OUTLINE),
        "car-seat-cooler" => Some(icons::CAR_SEAT_COOLER),
        "monitor-shimmer" => Some(icons::MONITOR_SHIMMER),
        "help-box-multiple" => Some(icons::HELP_BOX_MULTIPLE),
        "gesture-tap-button" => Some(icons::GESTURE_TAP_BUTTON),
        "note-outline" => Some(icons::NOTE_OUTLINE),
        "rotate-left" => Some(icons::ROTATE_LEFT),
        "calendar-export" => Some(icons::CALENDAR_EXPORT),
        "candelabra" => Some(icons::CANDELABRA),
        "record-rec" => Some(icons::RECORD_REC),
        "mother-heart" => Some(icons::MOTHER_HEART),
        "numeric-9-plus-box-multiple-outline" => Some(icons::NUMERIC_9_PLUS_BOX_MULTIPLE_OUTLINE),
        "book-remove-outline" => Some(icons::BOOK_REMOVE_OUTLINE),
        "cup-off" => Some(icons::CUP_OFF),
        "checkbox-multiple-marked-circle-outline" => {
            Some(icons::CHECKBOX_MULTIPLE_MARKED_CIRCLE_OUTLINE)
        }
        "lotion-plus-outline" => Some(icons::LOTION_PLUS_OUTLINE),
        "puzzle-outline" => Some(icons::PUZZLE_OUTLINE),
        "arrow-bottom-right-thick" => Some(icons::ARROW_BOTTOM_RIGHT_THICK),
        "generator-mobile" => Some(icons::GENERATOR_MOBILE),
        "sort-descending" => Some(icons::SORT_DESCENDING),
        "camera-rear-variant" => Some(icons::CAMERA_REAR_VARIANT),
        "weather-sunny-off" => Some(icons::WEATHER_SUNNY_OFF),
        #[allow(deprecated)]
        "sony-playstation" => {
            #[cfg(feature = "pyo3")]
            {
                PyDeprecationWarning::new_err("The icon 'sony-playstation' is deprecated.")
                    .print(py);
            }
            Some(icons::SONY_PLAYSTATION)
        }
        "bolt" => Some(icons::BOLT),
        _ => None,
    }
}
