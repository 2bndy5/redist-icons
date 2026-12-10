// This file was generated. DO NOT EDIT.
use crate::{Icon, icons};

#[cfg(feature = "pyo3")]
use pyo3::exceptions::PyDeprecationWarning;

#[cfg(feature = "pyo3")]
use pyo3::prelude::*;

pub(super) fn find_part_28(#[cfg(feature = "pyo3")] py: Python, slug: &str) -> Option<Icon> {
    match slug {
        "format-italic" => Some(icons::FORMAT_ITALIC),
        "folder-multiple-outline" => Some(icons::FOLDER_MULTIPLE_OUTLINE),
        "map-marker-off" => Some(icons::MAP_MARKER_OFF),
        "near-me" => Some(icons::NEAR_ME),
        #[allow(deprecated)]
        "webpack" => {
            #[cfg(feature = "pyo3")]
            {
                PyDeprecationWarning::new_err("The icon 'webpack' is deprecated.").print(py);
            }
            Some(icons::WEBPACK)
        }
        "heart-broken" => Some(icons::HEART_BROKEN),
        "filmstrip-box-multiple" => Some(icons::FILMSTRIP_BOX_MULTIPLE),
        "skip-previous-circle" => Some(icons::SKIP_PREVIOUS_CIRCLE),
        "golf-tee" => Some(icons::GOLF_TEE),
        "beehive-off-outline" => Some(icons::BEEHIVE_OFF_OUTLINE),
        "cellphone-text" => Some(icons::CELLPHONE_TEXT),
        "send-outline" => Some(icons::SEND_OUTLINE),
        "chart-bar" => Some(icons::CHART_BAR),
        "notebook-plus-outline" => Some(icons::NOTEBOOK_PLUS_OUTLINE),
        "home-city-outline" => Some(icons::HOME_CITY_OUTLINE),
        "arrow-left-thick" => Some(icons::ARROW_LEFT_THICK),
        "account-supervisor-outline" => Some(icons::ACCOUNT_SUPERVISOR_OUTLINE),
        "notebook-minus-outline" => Some(icons::NOTEBOOK_MINUS_OUTLINE),
        "face-woman" => Some(icons::FACE_WOMAN),
        "invoice-text-multiple-outline" => Some(icons::INVOICE_TEXT_MULTIPLE_OUTLINE),
        "checkerboard-plus" => Some(icons::CHECKERBOARD_PLUS),
        "checkerboard" => Some(icons::CHECKERBOARD),
        "image-text" => Some(icons::IMAGE_TEXT),
        "scent-off" => Some(icons::SCENT_OFF),
        "arm-flex" => Some(icons::ARM_FLEX),
        "tram-side" => Some(icons::TRAM_SIDE),
        "flask-off-outline" => Some(icons::FLASK_OFF_OUTLINE),
        "shield-outline" => Some(icons::SHIELD_OUTLINE),
        "chevron-left" => Some(icons::CHEVRON_LEFT),
        "battery-70" => Some(icons::BATTERY_70),
        "keg" => Some(icons::KEG),
        "land-plots-circle-variant" => Some(icons::LAND_PLOTS_CIRCLE_VARIANT),
        "middleware" => Some(icons::MIDDLEWARE),
        "rewind-30" => Some(icons::REWIND_30),
        "alpha-z-box-outline" => Some(icons::ALPHA_Z_BOX_OUTLINE),
        "cassette" => Some(icons::CASSETTE),
        "store-clock-outline" => Some(icons::STORE_CLOCK_OUTLINE),
        "minus-box" => Some(icons::MINUS_BOX),
        "arrow-bottom-right-thin-circle-outline" => {
            Some(icons::ARROW_BOTTOM_RIGHT_THIN_CIRCLE_OUTLINE)
        }
        "door-closed-lock" => Some(icons::DOOR_CLOSED_LOCK),
        "filter-off" => Some(icons::FILTER_OFF),
        "eyedropper-off" => Some(icons::EYEDROPPER_OFF),
        "layers-triple" => Some(icons::LAYERS_TRIPLE),
        "home-thermometer-outline" => Some(icons::HOME_THERMOMETER_OUTLINE),
        #[allow(deprecated)]
        "box" => {
            #[cfg(feature = "pyo3")]
            {
                PyDeprecationWarning::new_err("The icon 'box' is deprecated.").print(py);
            }
            Some(icons::BOX)
        }
        "comment-search-outline" => Some(icons::COMMENT_SEARCH_OUTLINE),
        "badge-account-alert" => Some(icons::BADGE_ACCOUNT_ALERT),
        "receipt-text-clock-outline" => Some(icons::RECEIPT_TEXT_CLOCK_OUTLINE),
        "square-rounded" => Some(icons::SQUARE_ROUNDED),
        "chart-sankey" => Some(icons::CHART_SANKEY),
        "access-point-network" => Some(icons::ACCESS_POINT_NETWORK),
        "closed-caption" => Some(icons::CLOSED_CAPTION),
        "rabbit-variant" => Some(icons::RABBIT_VARIANT),
        "network-pos" => Some(icons::NETWORK_POS),
        "battery-arrow-up" => Some(icons::BATTERY_ARROW_UP),
        "view-comfy" => Some(icons::VIEW_COMFY),
        "pail-remove-outline" => Some(icons::PAIL_REMOVE_OUTLINE),
        "case-sensitive-alt" => Some(icons::CASE_SENSITIVE_ALT),
        #[allow(deprecated)]
        "language-css3" => {
            #[cfg(feature = "pyo3")]
            {
                PyDeprecationWarning::new_err("The icon 'language-css3' is deprecated.").print(py);
            }
            Some(icons::LANGUAGE_CSS3)
        }
        "shield-check-outline" => Some(icons::SHIELD_CHECK_OUTLINE),
        "bookmark-plus-outline" => Some(icons::BOOKMARK_PLUS_OUTLINE),
        "shield-remove-outline" => Some(icons::SHIELD_REMOVE_OUTLINE),
        "signature" => Some(icons::SIGNATURE),
        "cloud-key-outline" => Some(icons::CLOUD_KEY_OUTLINE),
        "chess-pawn" => Some(icons::CHESS_PAWN),
        "printer-pos-remove" => Some(icons::PRINTER_POS_REMOVE),
        "wall-sconce-round" => Some(icons::WALL_SCONCE_ROUND),
        "solar-power" => Some(icons::SOLAR_POWER),
        "decagram-outline" => Some(icons::DECAGRAM_OUTLINE),
        "ski-cross-country" => Some(icons::SKI_CROSS_COUNTRY),
        "script-text-key" => Some(icons::SCRIPT_TEXT_KEY),
        "clipboard-arrow-down-outline" => Some(icons::CLIPBOARD_ARROW_DOWN_OUTLINE),
        "horse-variant" => Some(icons::HORSE_VARIANT),
        "clippy" => Some(icons::CLIPPY),
        "chevron-up-box-outline" => Some(icons::CHEVRON_UP_BOX_OUTLINE),
        "pinwheel-outline" => Some(icons::PINWHEEL_OUTLINE),
        "sync-alert" => Some(icons::SYNC_ALERT),
        "bank-transfer-in" => Some(icons::BANK_TRANSFER_IN),
        "layers-edit" => Some(icons::LAYERS_EDIT),
        "set-all" => Some(icons::SET_ALL),
        "power-plug-outline" => Some(icons::POWER_PLUG_OUTLINE),
        "flask-empty-minus-outline" => Some(icons::FLASK_EMPTY_MINUS_OUTLINE),
        #[allow(deprecated)]
        "linux-mint" => {
            #[cfg(feature = "pyo3")]
            {
                PyDeprecationWarning::new_err("The icon 'linux-mint' is deprecated.").print(py);
            }
            Some(icons::LINUX_MINT)
        }
        "bottle-soda-classic" => Some(icons::BOTTLE_SODA_CLASSIC),
        "alpha-i-circle" => Some(icons::ALPHA_I_CIRCLE),
        "view-grid-plus-outline" => Some(icons::VIEW_GRID_PLUS_OUTLINE),
        "snowflake-melt" => Some(icons::SNOWFLAKE_MELT),
        "relation-many-to-one-or-many" => Some(icons::RELATION_MANY_TO_ONE_OR_MANY),
        "link-box-variant-outline" => Some(icons::LINK_BOX_VARIANT_OUTLINE),
        "alpha-z-circle-outline" => Some(icons::ALPHA_Z_CIRCLE_OUTLINE),
        "border-bottom" => Some(icons::BORDER_BOTTOM),
        "lock-smart" => Some(icons::LOCK_SMART),
        "head-flash-outline" => Some(icons::HEAD_FLASH_OUTLINE),
        "lightning-bolt-outline" => Some(icons::LIGHTNING_BOLT_OUTLINE),
        "movie-cog-outline" => Some(icons::MOVIE_COG_OUTLINE),
        "checkbook-arrow-left" => Some(icons::CHECKBOOK_ARROW_LEFT),
        "table-arrow-up" => Some(icons::TABLE_ARROW_UP),
        "archive-edit-outline" => Some(icons::ARCHIVE_EDIT_OUTLINE),
        #[allow(deprecated)]
        "qi" => {
            #[cfg(feature = "pyo3")]
            {
                PyDeprecationWarning::new_err("The icon 'qi' is deprecated.").print(py);
            }
            Some(icons::QI)
        }
        "television-box" => Some(icons::TELEVISION_BOX),
        "stove" => Some(icons::STOVE),
        "curling" => Some(icons::CURLING),
        "message-arrow-right-outline" => Some(icons::MESSAGE_ARROW_RIGHT_OUTLINE),
        "briefcase-check" => Some(icons::BRIEFCASE_CHECK),
        "ghost" => Some(icons::GHOST),
        "vector-polyline-remove" => Some(icons::VECTOR_POLYLINE_REMOVE),
        "relation-zero-or-many-to-only-one" => Some(icons::RELATION_ZERO_OR_MANY_TO_ONLY_ONE),
        "bug-check" => Some(icons::BUG_CHECK),
        "spotlight-beam" => Some(icons::SPOTLIGHT_BEAM),
        "currency-mnt" => Some(icons::CURRENCY_MNT),
        "cog-counterclockwise" => Some(icons::COG_COUNTERCLOCKWISE),
        "phone-outline" => Some(icons::PHONE_OUTLINE),
        "flash-red-eye" => Some(icons::FLASH_RED_EYE),
        "phone-classic-off" => Some(icons::PHONE_CLASSIC_OFF),
        "database-cog-outline" => Some(icons::DATABASE_COG_OUTLINE),
        "format-text-rotation-down-vertical" => Some(icons::FORMAT_TEXT_ROTATION_DOWN_VERTICAL),
        "alert-octagram-outline" => Some(icons::ALERT_OCTAGRAM_OUTLINE),
        "image-filter-vintage" => Some(icons::IMAGE_FILTER_VINTAGE),
        "sort-alphabetical-ascending" => Some(icons::SORT_ALPHABETICAL_ASCENDING),
        "account-minus" => Some(icons::ACCOUNT_MINUS),
        "book-clock" => Some(icons::BOOK_CLOCK),
        "circle-opacity" => Some(icons::CIRCLE_OPACITY),
        "refresh-circle" => Some(icons::REFRESH_CIRCLE),
        "forklift" => Some(icons::FORKLIFT),
        "comment-account-outline" => Some(icons::COMMENT_ACCOUNT_OUTLINE),
        "arrow-left-circle" => Some(icons::ARROW_LEFT_CIRCLE),
        "paperclip" => Some(icons::PAPERCLIP),
        "delete-off" => Some(icons::DELETE_OFF),
        #[allow(deprecated)]
        "z-wave" => {
            #[cfg(feature = "pyo3")]
            {
                PyDeprecationWarning::new_err("The icon 'z-wave' is deprecated.").print(py);
            }
            Some(icons::Z_WAVE)
        }
        "signal-hspa-plus" => Some(icons::SIGNAL_HSPA_PLUS),
        "file-link-outline" => Some(icons::FILE_LINK_OUTLINE),
        "relation-one-or-many-to-one" => Some(icons::RELATION_ONE_OR_MANY_TO_ONE),
        "star-off-outline" => Some(icons::STAR_OFF_OUTLINE),
        "floor-lamp" => Some(icons::FLOOR_LAMP),
        "shape-outline" => Some(icons::SHAPE_OUTLINE),
        "countertop" => Some(icons::COUNTERTOP),
        "account-arrow-down-outline" => Some(icons::ACCOUNT_ARROW_DOWN_OUTLINE),
        "transit-connection-horizontal" => Some(icons::TRANSIT_CONNECTION_HORIZONTAL),
        "file-restore-outline" => Some(icons::FILE_RESTORE_OUTLINE),
        "face-woman-shimmer-outline" => Some(icons::FACE_WOMAN_SHIMMER_OUTLINE),
        "widgets-outline" => Some(icons::WIDGETS_OUTLINE),
        "virus-off-outline" => Some(icons::VIRUS_OFF_OUTLINE),
        "air-humidifier-off" => Some(icons::AIR_HUMIDIFIER_OFF),
        "timer-music" => Some(icons::TIMER_MUSIC),
        "television-play" => Some(icons::TELEVISION_PLAY),
        "filmstrip-box" => Some(icons::FILMSTRIP_BOX),
        "quality-high" => Some(icons::QUALITY_HIGH),
        "cpu-32-bit" => Some(icons::CPU_32_BIT),
        "minus-network-outline" => Some(icons::MINUS_NETWORK_OUTLINE),
        "view-grid-plus" => Some(icons::VIEW_GRID_PLUS),
        "airplane" => Some(icons::AIRPLANE),
        "email-sync-outline" => Some(icons::EMAIL_SYNC_OUTLINE),
        "bat" => Some(icons::BAT),
        "dots-triangle" => Some(icons::DOTS_TRIANGLE),
        "instrument-triangle" => Some(icons::INSTRUMENT_TRIANGLE),
        "message-bookmark" => Some(icons::MESSAGE_BOOKMARK),
        "subtitles-outline" => Some(icons::SUBTITLES_OUTLINE),
        "map-marker" => Some(icons::MAP_MARKER),
        "safe-square-outline" => Some(icons::SAFE_SQUARE_OUTLINE),
        "clock-time-twelve-outline" => Some(icons::CLOCK_TIME_TWELVE_OUTLINE),
        "file-chart-check" => Some(icons::FILE_CHART_CHECK),
        "timer-star" => Some(icons::TIMER_STAR),
        "pencil-box" => Some(icons::PENCIL_BOX),
        "stretch-to-page-outline" => Some(icons::STRETCH_TO_PAGE_OUTLINE),
        "battery-arrow-down-outline" => Some(icons::BATTERY_ARROW_DOWN_OUTLINE),
        "bulldozer" => Some(icons::BULLDOZER),
        "gender-female" => Some(icons::GENDER_FEMALE),
        "car-windshield-outline" => Some(icons::CAR_WINDSHIELD_OUTLINE),
        "rotate-right" => Some(icons::ROTATE_RIGHT),
        "skull" => Some(icons::SKULL),
        "raw-off" => Some(icons::RAW_OFF),
        "rhombus-split-outline" => Some(icons::RHOMBUS_SPLIT_OUTLINE),
        "calendar-refresh-outline" => Some(icons::CALENDAR_REFRESH_OUTLINE),
        "chart-bubble" => Some(icons::CHART_BUBBLE),
        "truck-delivery-outline" => Some(icons::TRUCK_DELIVERY_OUTLINE),
        "island-variant" => Some(icons::ISLAND_VARIANT),
        "file-excel-box-outline" => Some(icons::FILE_EXCEL_BOX_OUTLINE),
        "alarm" => Some(icons::ALARM),
        "tractor-variant" => Some(icons::TRACTOR_VARIANT),
        "printer-3d-nozzle-off" => Some(icons::PRINTER_3D_NOZZLE_OFF),
        "format-wrap-inline" => Some(icons::FORMAT_WRAP_INLINE),
        "monitor-arrow-down" => Some(icons::MONITOR_ARROW_DOWN),
        "octagram-outline" => Some(icons::OCTAGRAM_OUTLINE),
        "shield-alert-outline" => Some(icons::SHIELD_ALERT_OUTLINE),
        "tooth-outline" => Some(icons::TOOTH_OUTLINE),
        "archive-arrow-up" => Some(icons::ARCHIVE_ARROW_UP),
        "server-network-outline" => Some(icons::SERVER_NETWORK_OUTLINE),
        "vote-outline" => Some(icons::VOTE_OUTLINE),
        "sun-snowflake-variant" => Some(icons::SUN_SNOWFLAKE_VARIANT),
        "chart-box-outline" => Some(icons::CHART_BOX_OUTLINE),
        "message-text" => Some(icons::MESSAGE_TEXT),
        "account-filter" => Some(icons::ACCOUNT_FILTER),
        "checkerboard-minus" => Some(icons::CHECKERBOARD_MINUS),
        "format-letter-spacing" => Some(icons::FORMAT_LETTER_SPACING),
        "tag-text-outline" => Some(icons::TAG_TEXT_OUTLINE),
        "panorama" => Some(icons::PANORAMA),
        "store-search" => Some(icons::STORE_SEARCH),
        "scatter-plot-outline" => Some(icons::SCATTER_PLOT_OUTLINE),
        "axis-x-arrow" => Some(icons::AXIS_X_ARROW),
        "image-size-select-large" => Some(icons::IMAGE_SIZE_SELECT_LARGE),
        _ => None,
    }
}
