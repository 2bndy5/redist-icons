// This file was generated. DO NOT EDIT.
use crate::{Icon, icons};

#[cfg(feature = "pyo3")]
use pyo3::exceptions::PyDeprecationWarning;

#[cfg(feature = "pyo3")]
use pyo3::prelude::*;

pub(super) fn find_part_9(#[cfg(feature = "pyo3")] py: Python, slug: &str) -> Option<Icon> {
    match slug {
        "dice-d12-outline" => Some(icons::DICE_D12_OUTLINE),
        "sign-direction-remove" => Some(icons::SIGN_DIRECTION_REMOVE),
        "power-socket-uk" => Some(icons::POWER_SOCKET_UK),
        "clipboard-arrow-left" => Some(icons::CLIPBOARD_ARROW_LEFT),
        "account-child-outline" => Some(icons::ACCOUNT_CHILD_OUTLINE),
        "step-forward-2" => Some(icons::STEP_FORWARD_2),
        "invoice-text-fast" => Some(icons::INVOICE_TEXT_FAST),
        "bottle-tonic-plus-outline" => Some(icons::BOTTLE_TONIC_PLUS_OUTLINE),
        "tag-plus-outline" => Some(icons::TAG_PLUS_OUTLINE),
        "star-three-points" => Some(icons::STAR_THREE_POINTS),
        "fountain" => Some(icons::FOUNTAIN),
        "timer-10" => Some(icons::TIMER_10),
        "shield-off" => Some(icons::SHIELD_OFF),
        "account-off-outline" => Some(icons::ACCOUNT_OFF_OUTLINE),
        "file-document-edit" => Some(icons::FILE_DOCUMENT_EDIT),
        "hydrogen-station" => Some(icons::HYDROGEN_STATION),
        "chart-waterfall" => Some(icons::CHART_WATERFALL),
        "form-textarea" => Some(icons::FORM_TEXTAREA),
        #[allow(deprecated)]
        "react" => {
            #[cfg(feature = "pyo3")]
            {
                PyDeprecationWarning::new_err("The icon 'react' is deprecated.").print(py);
            }
            Some(icons::REACT)
        }
        "arrow-down" => Some(icons::ARROW_DOWN),
        "briefcase-plus" => Some(icons::BRIEFCASE_PLUS),
        "axis-lock" => Some(icons::AXIS_LOCK),
        "alpha-p-box" => Some(icons::ALPHA_P_BOX),
        "table-split-cell" => Some(icons::TABLE_SPLIT_CELL),
        "square-rounded-badge" => Some(icons::SQUARE_ROUNDED_BADGE),
        #[allow(deprecated)]
        "codepen" => {
            #[cfg(feature = "pyo3")]
            {
                PyDeprecationWarning::new_err("The icon 'codepen' is deprecated.").print(py);
            }
            Some(icons::CODEPEN)
        }
        "earth-box-minus" => Some(icons::EARTH_BOX_MINUS),
        "car-2-plus" => Some(icons::CAR_2_PLUS),
        "progress-star-four-points" => Some(icons::PROGRESS_STAR_FOUR_POINTS),
        "pentagon-outline" => Some(icons::PENTAGON_OUTLINE),
        "alpha-a-circle-outline" => Some(icons::ALPHA_A_CIRCLE_OUTLINE),
        "view-dashboard-variant-outline" => Some(icons::VIEW_DASHBOARD_VARIANT_OUTLINE),
        "numeric-10-circle" => Some(icons::NUMERIC_10_CIRCLE),
        "currency-usd-off" => Some(icons::CURRENCY_USD_OFF),
        "format-letter-matches" => Some(icons::FORMAT_LETTER_MATCHES),
        "monitor" => Some(icons::MONITOR),
        "braille" => Some(icons::BRAILLE),
        "train-car-tank" => Some(icons::TRAIN_CAR_TANK),
        "arrange-send-backward" => Some(icons::ARRANGE_SEND_BACKWARD),
        "fan-remove" => Some(icons::FAN_REMOVE),
        "water-percent-alert" => Some(icons::WATER_PERCENT_ALERT),
        "map-marker-down" => Some(icons::MAP_MARKER_DOWN),
        "chili-medium" => Some(icons::CHILI_MEDIUM),
        "receipt" => Some(icons::RECEIPT),
        "account-details-outline" => Some(icons::ACCOUNT_DETAILS_OUTLINE),
        "format-align-right" => Some(icons::FORMAT_ALIGN_RIGHT),
        "bag-suitcase-outline" => Some(icons::BAG_SUITCASE_OUTLINE),
        "emoticon-dead" => Some(icons::EMOTICON_DEAD),
        "server-minus" => Some(icons::SERVER_MINUS),
        "note-check-outline" => Some(icons::NOTE_CHECK_OUTLINE),
        "file-document-arrow-right" => Some(icons::FILE_DOCUMENT_ARROW_RIGHT),
        "face-agent" => Some(icons::FACE_AGENT),
        "movie-star" => Some(icons::MOVIE_STAR),
        "book-minus-multiple-outline" => Some(icons::BOOK_MINUS_MULTIPLE_OUTLINE),
        "download-network" => Some(icons::DOWNLOAD_NETWORK),
        "xml" => Some(icons::XML),
        "unfold-less-horizontal" => Some(icons::UNFOLD_LESS_HORIZONTAL),
        "arrow-down-bold-box-outline" => Some(icons::ARROW_DOWN_BOLD_BOX_OUTLINE),
        "chevron-double-up" => Some(icons::CHEVRON_DOUBLE_UP),
        "invoice-text-remove" => Some(icons::INVOICE_TEXT_REMOVE),
        "page-first" => Some(icons::PAGE_FIRST),
        "hexagon-slice-6" => Some(icons::HEXAGON_SLICE_6),
        "receipt-text-remove-outline" => Some(icons::RECEIPT_TEXT_REMOVE_OUTLINE),
        "timer-settings" => Some(icons::TIMER_SETTINGS),
        "reminder" => Some(icons::REMINDER),
        "folder-plus" => Some(icons::FOLDER_PLUS),
        "arrow-top-right-bottom-left" => Some(icons::ARROW_TOP_RIGHT_BOTTOM_LEFT),
        "printer-3d-nozzle-heat" => Some(icons::PRINTER_3D_NOZZLE_HEAT),
        "cloud-remove-outline" => Some(icons::CLOUD_REMOVE_OUTLINE),
        "fruit-grapes" => Some(icons::FRUIT_GRAPES),
        "car-seat" => Some(icons::CAR_SEAT),
        "math-compass" => Some(icons::MATH_COMPASS),
        "vector-polyline-plus" => Some(icons::VECTOR_POLYLINE_PLUS),
        "folder-cog" => Some(icons::FOLDER_COG),
        "wall-sconce-flat" => Some(icons::WALL_SCONCE_FLAT),
        "cash-marker" => Some(icons::CASH_MARKER),
        "gold" => Some(icons::GOLD),
        "truck-alert-outline" => Some(icons::TRUCK_ALERT_OUTLINE),
        "arrow-bottom-right-bold-box-outline" => Some(icons::ARROW_BOTTOM_RIGHT_BOLD_BOX_OUTLINE),
        "receipt-text-plus-outline" => Some(icons::RECEIPT_TEXT_PLUS_OUTLINE),
        "play-box" => Some(icons::PLAY_BOX),
        #[allow(deprecated)]
        "pokemon-go" => {
            #[cfg(feature = "pyo3")]
            {
                PyDeprecationWarning::new_err("The icon 'pokemon-go' is deprecated.").print(py);
            }
            Some(icons::POKEMON_GO)
        }
        "cat" => Some(icons::CAT),
        "account-heart" => Some(icons::ACCOUNT_HEART),
        "thumbs-up-down" => Some(icons::THUMBS_UP_DOWN),
        "format-text-rotation-vertical" => Some(icons::FORMAT_TEXT_ROTATION_VERTICAL),
        "roman-numeral-2" => Some(icons::ROMAN_NUMERAL_2),
        "set-left-center" => Some(icons::SET_LEFT_CENTER),
        "arrow-down-drop-circle-outline" => Some(icons::ARROW_DOWN_DROP_CIRCLE_OUTLINE),
        "dialpad" => Some(icons::DIALPAD),
        "volume-low" => Some(icons::VOLUME_LOW),
        "lightbulb-on-90" => Some(icons::LIGHTBULB_ON_90),
        "arrow-oscillating-off" => Some(icons::ARROW_OSCILLATING_OFF),
        "phone-sync" => Some(icons::PHONE_SYNC),
        "timeline-plus-outline" => Some(icons::TIMELINE_PLUS_OUTLINE),
        "transition" => Some(icons::TRANSITION),
        "chart-gantt" => Some(icons::CHART_GANTT),
        "account-remove" => Some(icons::ACCOUNT_REMOVE),
        "star-four-points-outline" => Some(icons::STAR_FOUR_POINTS_OUTLINE),
        "shield-edit-outline" => Some(icons::SHIELD_EDIT_OUTLINE),
        "alpha-h-circle-outline" => Some(icons::ALPHA_H_CIRCLE_OUTLINE),
        "head-minus" => Some(icons::HEAD_MINUS),
        "not-equal-variant" => Some(icons::NOT_EQUAL_VARIANT),
        "wifi-strength-4" => Some(icons::WIFI_STRENGTH_4),
        "soy-sauce-off" => Some(icons::SOY_SAUCE_OFF),
        "wiper-wash-alert" => Some(icons::WIPER_WASH_ALERT),
        "cookie-off" => Some(icons::COOKIE_OFF),
        "feature-search" => Some(icons::FEATURE_SEARCH),
        #[allow(deprecated)]
        "teamviewer" => {
            #[cfg(feature = "pyo3")]
            {
                PyDeprecationWarning::new_err("The icon 'teamviewer' is deprecated.").print(py);
            }
            Some(icons::TEAMVIEWER)
        }
        "home-percent" => Some(icons::HOME_PERCENT),
        "order-numeric-descending" => Some(icons::ORDER_NUMERIC_DESCENDING),
        "shield-link-variant-outline" => Some(icons::SHIELD_LINK_VARIANT_OUTLINE),
        "account-reactivate-outline" => Some(icons::ACCOUNT_REACTIVATE_OUTLINE),
        "star-crescent" => Some(icons::STAR_CRESCENT),
        "dog-side-off" => Some(icons::DOG_SIDE_OFF),
        "wifi-arrow-up-down" => Some(icons::WIFI_ARROW_UP_DOWN),
        "shield-refresh-outline" => Some(icons::SHIELD_REFRESH_OUTLINE),
        "book-alert-outline" => Some(icons::BOOK_ALERT_OUTLINE),
        "comment-multiple-outline" => Some(icons::COMMENT_MULTIPLE_OUTLINE),
        "book-alphabet" => Some(icons::BOOK_ALPHABET),
        "book-outline" => Some(icons::BOOK_OUTLINE),
        "pencil-outline" => Some(icons::PENCIL_OUTLINE),
        "translate-variant" => Some(icons::TRANSLATE_VARIANT),
        "database-arrow-up-outline" => Some(icons::DATABASE_ARROW_UP_OUTLINE),
        "dance-pole" => Some(icons::DANCE_POLE),
        "timer-off" => Some(icons::TIMER_OFF),
        "division-box" => Some(icons::DIVISION_BOX),
        "wifi-strength-outline" => Some(icons::WIFI_STRENGTH_OUTLINE),
        "seat-flat-angled" => Some(icons::SEAT_FLAT_ANGLED),
        "folder-move-outline" => Some(icons::FOLDER_MOVE_OUTLINE),
        "home-modern" => Some(icons::HOME_MODERN),
        "numeric-2-circle" => Some(icons::NUMERIC_2_CIRCLE),
        "vanish" => Some(icons::VANISH),
        "lambda" => Some(icons::LAMBDA),
        "microwave-off" => Some(icons::MICROWAVE_OFF),
        "dock-right" => Some(icons::DOCK_RIGHT),
        "cookie-plus" => Some(icons::COOKIE_PLUS),
        "play-box-multiple-outline" => Some(icons::PLAY_BOX_MULTIPLE_OUTLINE),
        "car-traction-control" => Some(icons::CAR_TRACTION_CONTROL),
        "shield-half-full" => Some(icons::SHIELD_HALF_FULL),
        "skip-backward-outline" => Some(icons::SKIP_BACKWARD_OUTLINE),
        "alpha-u-box" => Some(icons::ALPHA_U_BOX),
        "numeric-0-box-multiple-outline" => Some(icons::NUMERIC_0_BOX_MULTIPLE_OUTLINE),
        "whistle-outline" => Some(icons::WHISTLE_OUTLINE),
        "delete-circle-outline" => Some(icons::DELETE_CIRCLE_OUTLINE),
        "shield-key-outline" => Some(icons::SHIELD_KEY_OUTLINE),
        "trophy-variant" => Some(icons::TROPHY_VARIANT),
        "account-hard-hat" => Some(icons::ACCOUNT_HARD_HAT),
        "head-check-outline" => Some(icons::HEAD_CHECK_OUTLINE),
        "radio" => Some(icons::RADIO),
        "tag-plus" => Some(icons::TAG_PLUS),
        "bag-personal-tag-outline" => Some(icons::BAG_PERSONAL_TAG_OUTLINE),
        "menu-down" => Some(icons::MENU_DOWN),
        "window-open" => Some(icons::WINDOW_OPEN),
        "cpu-64-bit" => Some(icons::CPU_64_BIT),
        "movie-remove" => Some(icons::MOVIE_REMOVE),
        "smoke" => Some(icons::SMOKE),
        "file-word" => Some(icons::FILE_WORD),
        "bank-off" => Some(icons::BANK_OFF),
        "mouse" => Some(icons::MOUSE),
        "domain-remove" => Some(icons::DOMAIN_REMOVE),
        "numeric-10-box-multiple-outline" => Some(icons::NUMERIC_10_BOX_MULTIPLE_OUTLINE),
        "television-pause" => Some(icons::TELEVISION_PAUSE),
        "transfer-down" => Some(icons::TRANSFER_DOWN),
        "plane-train" => Some(icons::PLANE_TRAIN),
        "moon-waning-gibbous" => Some(icons::MOON_WANING_GIBBOUS),
        "rewind-outline" => Some(icons::REWIND_OUTLINE),
        "truck-check-outline" => Some(icons::TRUCK_CHECK_OUTLINE),
        "menu-up-outline" => Some(icons::MENU_UP_OUTLINE),
        "comment-check-outline" => Some(icons::COMMENT_CHECK_OUTLINE),
        "foot-print" => Some(icons::FOOT_PRINT),
        "file-rotate-left" => Some(icons::FILE_ROTATE_LEFT),
        "cellphone-marker" => Some(icons::CELLPHONE_MARKER),
        "map-marker-minus-outline" => Some(icons::MAP_MARKER_MINUS_OUTLINE),
        "alpha-k-circle" => Some(icons::ALPHA_K_CIRCLE),
        "moped-electric" => Some(icons::MOPED_ELECTRIC),
        "coffee-outline" => Some(icons::COFFEE_OUTLINE),
        "math-norm-box" => Some(icons::MATH_NORM_BOX),
        "star-box" => Some(icons::STAR_BOX),
        "brightness-4" => Some(icons::BRIGHTNESS_4),
        "kettle-off-outline" => Some(icons::KETTLE_OFF_OUTLINE),
        "sun-clock" => Some(icons::SUN_CLOCK),
        "cached" => Some(icons::CACHED),
        "robot-love" => Some(icons::ROBOT_LOVE),
        "wind-power" => Some(icons::WIND_POWER),
        "molecule-co2" => Some(icons::MOLECULE_CO2),
        "window-closed-variant" => Some(icons::WINDOW_CLOSED_VARIANT),
        "bag-suitcase-off-outline" => Some(icons::BAG_SUITCASE_OFF_OUTLINE),
        #[allow(deprecated)]
        "microsoft-excel" => {
            #[cfg(feature = "pyo3")]
            {
                PyDeprecationWarning::new_err("The icon 'microsoft-excel' is deprecated.")
                    .print(py);
            }
            Some(icons::MICROSOFT_EXCEL)
        }
        "download-box-outline" => Some(icons::DOWNLOAD_BOX_OUTLINE),
        "application-array" => Some(icons::APPLICATION_ARRAY),
        "sun-angle-outline" => Some(icons::SUN_ANGLE_OUTLINE),
        "calendar-badge" => Some(icons::CALENDAR_BADGE),
        "format-annotation-plus" => Some(icons::FORMAT_ANNOTATION_PLUS),
        "volleyball" => Some(icons::VOLLEYBALL),
        "cloud-lock-outline" => Some(icons::CLOUD_LOCK_OUTLINE),
        "seed" => Some(icons::SEED),
        "grass" => Some(icons::GRASS),
        "account-school-outline" => Some(icons::ACCOUNT_SCHOOL_OUTLINE),
        "delete-alert-outline" => Some(icons::DELETE_ALERT_OUTLINE),
        _ => None,
    }
}
