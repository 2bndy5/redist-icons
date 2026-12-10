// This file was generated. DO NOT EDIT.
use crate::{Icon, icons};

#[cfg(feature = "pyo3")]
use pyo3::exceptions::PyDeprecationWarning;

#[cfg(feature = "pyo3")]
use pyo3::prelude::*;

pub(super) fn find_part_10(#[cfg(feature = "pyo3")] py: Python, slug: &str) -> Option<Icon> {
    match slug {
        "shark-fin-outline" => Some(icons::SHARK_FIN_OUTLINE),
        "invoice-text-arrow-left" => Some(icons::INVOICE_TEXT_ARROW_LEFT),
        "baby-bottle" => Some(icons::BABY_BOTTLE),
        "ellipse" => Some(icons::ELLIPSE),
        #[allow(deprecated)]
        "microsoft-xbox-controller-battery-low" => {
            #[cfg(feature = "pyo3")]
            {
                PyDeprecationWarning::new_err(
                    "The icon 'microsoft-xbox-controller-battery-low' is deprecated.",
                )
                .print(py);
            }
            Some(icons::MICROSOFT_XBOX_CONTROLLER_BATTERY_LOW)
        }
        "track-light-off" => Some(icons::TRACK_LIGHT_OFF),
        "checkbox-multiple-outline" => Some(icons::CHECKBOX_MULTIPLE_OUTLINE),
        "cookie-check-outline" => Some(icons::COOKIE_CHECK_OUTLINE),
        "awning-outline" => Some(icons::AWNING_OUTLINE),
        "home-circle" => Some(icons::HOME_CIRCLE),
        "search-web" => Some(icons::SEARCH_WEB),
        "exit-run" => Some(icons::EXIT_RUN),
        "upload-lock" => Some(icons::UPLOAD_LOCK),
        "lightbulb-cfl-spiral-off" => Some(icons::LIGHTBULB_CFL_SPIRAL_OFF),
        "toslink" => Some(icons::TOSLINK),
        "redo" => Some(icons::REDO),
        "octagram-edit" => Some(icons::OCTAGRAM_EDIT),
        "unicycle" => Some(icons::UNICYCLE),
        "briefcase-edit-outline" => Some(icons::BRIEFCASE_EDIT_OUTLINE),
        "file-excel-box" => Some(icons::FILE_EXCEL_BOX),
        "trending-down" => Some(icons::TRENDING_DOWN),
        "gamepad-right" => Some(icons::GAMEPAD_RIGHT),
        "microphone-message" => Some(icons::MICROPHONE_MESSAGE),
        "store-minus-outline" => Some(icons::STORE_MINUS_OUTLINE),
        "alpha-a-box-outline" => Some(icons::ALPHA_A_BOX_OUTLINE),
        "undo" => Some(icons::UNDO),
        "play-box-multiple" => Some(icons::PLAY_BOX_MULTIPLE),
        "folder-move" => Some(icons::FOLDER_MOVE),
        "webcam" => Some(icons::WEBCAM),
        "keyboard-f6" => Some(icons::KEYBOARD_F6),
        "chart-line-variant" => Some(icons::CHART_LINE_VARIANT),
        "delta" => Some(icons::DELTA),
        "store-check-outline" => Some(icons::STORE_CHECK_OUTLINE),
        "fan-speed-1" => Some(icons::FAN_SPEED_1),
        "format-text-rotation-angle-up" => Some(icons::FORMAT_TEXT_ROTATION_ANGLE_UP),
        "vector-square" => Some(icons::VECTOR_SQUARE),
        "head-alert" => Some(icons::HEAD_ALERT),
        "chart-box" => Some(icons::CHART_BOX),
        "timer-marker-outline" => Some(icons::TIMER_MARKER_OUTLINE),
        "tray-alert" => Some(icons::TRAY_ALERT),
        "baby-carriage" => Some(icons::BABY_CARRIAGE),
        "wifi-strength-alert-outline" => Some(icons::WIFI_STRENGTH_ALERT_OUTLINE),
        "curtains" => Some(icons::CURTAINS),
        "card-bulleted-settings-outline" => Some(icons::CARD_BULLETED_SETTINGS_OUTLINE),
        "vector-square-close" => Some(icons::VECTOR_SQUARE_CLOSE),
        "hand-saw" => Some(icons::HAND_SAW),
        "panorama-vertical" => Some(icons::PANORAMA_VERTICAL),
        "chevron-right-circle" => Some(icons::CHEVRON_RIGHT_CIRCLE),
        "gamepad-round-down" => Some(icons::GAMEPAD_ROUND_DOWN),
        "checkbox-marked" => Some(icons::CHECKBOX_MARKED),
        "account-tie-voice" => Some(icons::ACCOUNT_TIE_VOICE),
        "eye-refresh" => Some(icons::EYE_REFRESH),
        "file-delimited-outline" => Some(icons::FILE_DELIMITED_OUTLINE),
        "file-clock" => Some(icons::FILE_CLOCK),
        "video-marker" => Some(icons::VIDEO_MARKER),
        "car-arrow-right" => Some(icons::CAR_ARROW_RIGHT),
        "beer" => Some(icons::BEER),
        "file-remove" => Some(icons::FILE_REMOVE),
        "gate-arrow-right" => Some(icons::GATE_ARROW_RIGHT),
        #[allow(deprecated)]
        "iobroker" => {
            #[cfg(feature = "pyo3")]
            {
                PyDeprecationWarning::new_err("The icon 'iobroker' is deprecated.").print(py);
            }
            Some(icons::IOBROKER)
        }
        "checkbox-marked-circle-outline" => Some(icons::CHECKBOX_MARKED_CIRCLE_OUTLINE),
        "cloud-arrow-down-outline" => Some(icons::CLOUD_ARROW_DOWN_OUTLINE),
        "folder-refresh-outline" => Some(icons::FOLDER_REFRESH_OUTLINE),
        "credit-card-scan-outline" => Some(icons::CREDIT_CARD_SCAN_OUTLINE),
        #[allow(deprecated)]
        "deviantart" => {
            #[cfg(feature = "pyo3")]
            {
                PyDeprecationWarning::new_err("The icon 'deviantart' is deprecated.").print(py);
            }
            Some(icons::DEVIANTART)
        }
        "table-eye-off" => Some(icons::TABLE_EYE_OFF),
        "clipboard-alert" => Some(icons::CLIPBOARD_ALERT),
        "border-color" => Some(icons::BORDER_COLOR),
        "format-horizontal-align-right" => Some(icons::FORMAT_HORIZONTAL_ALIGN_RIGHT),
        "cursor-default" => Some(icons::CURSOR_DEFAULT),
        "folder-key-network" => Some(icons::FOLDER_KEY_NETWORK),
        "filter-plus" => Some(icons::FILTER_PLUS),
        "alpha-n-box" => Some(icons::ALPHA_N_BOX),
        "bed-empty" => Some(icons::BED_EMPTY),
        "sprinkler-variant" => Some(icons::SPRINKLER_VARIANT),
        "piano" => Some(icons::PIANO),
        "hammer-wrench" => Some(icons::HAMMER_WRENCH),
        "printer-pos-wrench" => Some(icons::PRINTER_POS_WRENCH),
        "skip-previous" => Some(icons::SKIP_PREVIOUS),
        "store-off" => Some(icons::STORE_OFF),
        "star" => Some(icons::STAR),
        "roman-numeral-3" => Some(icons::ROMAN_NUMERAL_3),
        #[allow(deprecated)]
        "android-studio" => {
            #[cfg(feature = "pyo3")]
            {
                PyDeprecationWarning::new_err("The icon 'android-studio' is deprecated.").print(py);
            }
            Some(icons::ANDROID_STUDIO)
        }
        #[allow(deprecated)]
        "artstation" => {
            #[cfg(feature = "pyo3")]
            {
                PyDeprecationWarning::new_err("The icon 'artstation' is deprecated.").print(py);
            }
            Some(icons::ARTSTATION)
        }
        "chart-scatter-plot" => Some(icons::CHART_SCATTER_PLOT),
        "car-info" => Some(icons::CAR_INFO),
        "gift-off-outline" => Some(icons::GIFT_OFF_OUTLINE),
        "alpha-j-circle-outline" => Some(icons::ALPHA_J_CIRCLE_OUTLINE),
        "calendar" => Some(icons::CALENDAR),
        "file-xml-box" => Some(icons::FILE_XML_BOX),
        "home-floor-1" => Some(icons::HOME_FLOOR_1),
        "toy-brick-marker" => Some(icons::TOY_BRICK_MARKER),
        "meter-electric-outline" => Some(icons::METER_ELECTRIC_OUTLINE),
        "television" => Some(icons::TELEVISION),
        "gate-and" => Some(icons::GATE_AND),
        "update" => Some(icons::UPDATE),
        "video-image" => Some(icons::VIDEO_IMAGE),
        "cookie-lock" => Some(icons::COOKIE_LOCK),
        "arrow-down-bold-circle" => Some(icons::ARROW_DOWN_BOLD_CIRCLE),
        "view-column" => Some(icons::VIEW_COLUMN),
        "view-quilt" => Some(icons::VIEW_QUILT),
        "phone-clock" => Some(icons::PHONE_CLOCK),
        #[allow(deprecated)]
        "disqus" => {
            #[cfg(feature = "pyo3")]
            {
                PyDeprecationWarning::new_err("The icon 'disqus' is deprecated.").print(py);
            }
            Some(icons::DISQUS)
        }
        "rotate-3d-variant" => Some(icons::ROTATE_3D_VARIANT),
        "equal" => Some(icons::EQUAL),
        "folder-key-network-outline" => Some(icons::FOLDER_KEY_NETWORK_OUTLINE),
        "size-s" => Some(icons::SIZE_S),
        "axis-x-y-arrow-lock" => Some(icons::AXIS_X_Y_ARROW_LOCK),
        "format-align-center" => Some(icons::FORMAT_ALIGN_CENTER),
        "play-pause" => Some(icons::PLAY_PAUSE),
        "email-mark-as-unread" => Some(icons::EMAIL_MARK_AS_UNREAD),
        "vector-point" => Some(icons::VECTOR_POINT),
        "pencil-off" => Some(icons::PENCIL_OFF),
        "alert-circle-outline" => Some(icons::ALERT_CIRCLE_OUTLINE),
        "merge" => Some(icons::MERGE),
        "seat-legroom-normal" => Some(icons::SEAT_LEGROOM_NORMAL),
        "battery-remove-outline" => Some(icons::BATTERY_REMOVE_OUTLINE),
        "soundbar" => Some(icons::SOUNDBAR),
        "battery-plus-variant" => Some(icons::BATTERY_PLUS_VARIANT),
        "redo-variant" => Some(icons::REDO_VARIANT),
        "comment-arrow-left-outline" => Some(icons::COMMENT_ARROW_LEFT_OUTLINE),
        "star-four-points" => Some(icons::STAR_FOUR_POINTS),
        "comment-edit-outline" => Some(icons::COMMENT_EDIT_OUTLINE),
        "tablet-dashboard" => Some(icons::TABLET_DASHBOARD),
        "mailbox-open" => Some(icons::MAILBOX_OPEN),
        "star-four-points-small" => Some(icons::STAR_FOUR_POINTS_SMALL),
        "oil-lamp" => Some(icons::OIL_LAMP),
        "percent-box" => Some(icons::PERCENT_BOX),
        "heat-pump" => Some(icons::HEAT_PUMP),
        "scale-off" => Some(icons::SCALE_OFF),
        #[allow(deprecated)]
        "blender-software" => {
            #[cfg(feature = "pyo3")]
            {
                PyDeprecationWarning::new_err("The icon 'blender-software' is deprecated.")
                    .print(py);
            }
            Some(icons::BLENDER_SOFTWARE)
        }
        "currency-usd" => Some(icons::CURRENCY_USD),
        "rodent" => Some(icons::RODENT),
        "cellphone-link" => Some(icons::CELLPHONE_LINK),
        "message-settings-outline" => Some(icons::MESSAGE_SETTINGS_OUTLINE),
        "dumbbell" => Some(icons::DUMBBELL),
        "alpha-n-box-outline" => Some(icons::ALPHA_N_BOX_OUTLINE),
        "ballot-outline" => Some(icons::BALLOT_OUTLINE),
        "ear-hearing" => Some(icons::EAR_HEARING),
        "heart-off-outline" => Some(icons::HEART_OFF_OUTLINE),
        "folder-upload" => Some(icons::FOLDER_UPLOAD),
        "phone-alert" => Some(icons::PHONE_ALERT),
        "table-refresh" => Some(icons::TABLE_REFRESH),
        "sun-snowflake" => Some(icons::SUN_SNOWFLAKE),
        "link-box-variant" => Some(icons::LINK_BOX_VARIANT),
        "contactless-payment-circle" => Some(icons::CONTACTLESS_PAYMENT_CIRCLE),
        "keyboard-space" => Some(icons::KEYBOARD_SPACE),
        "checkbox-blank-badge-outline" => Some(icons::CHECKBOX_BLANK_BADGE_OUTLINE),
        "file-table-outline" => Some(icons::FILE_TABLE_OUTLINE),
        "cellphone-message-off" => Some(icons::CELLPHONE_MESSAGE_OFF),
        "cards-playing" => Some(icons::CARDS_PLAYING),
        "pumpkin" => Some(icons::PUMPKIN),
        "toy-brick-plus" => Some(icons::TOY_BRICK_PLUS),
        "cash-clock" => Some(icons::CASH_CLOCK),
        "selection-drag" => Some(icons::SELECTION_DRAG),
        "beaker-plus-outline" => Some(icons::BEAKER_PLUS_OUTLINE),
        "wave" => Some(icons::WAVE),
        "access-point-off" => Some(icons::ACCESS_POINT_OFF),
        "playlist-remove" => Some(icons::PLAYLIST_REMOVE),
        "billiards-rack" => Some(icons::BILLIARDS_RACK),
        "food-off-outline" => Some(icons::FOOD_OFF_OUTLINE),
        "shield-airplane" => Some(icons::SHIELD_AIRPLANE),
        "fan-speed-2" => Some(icons::FAN_SPEED_2),
        "credit-card-wireless-off-outline" => Some(icons::CREDIT_CARD_WIRELESS_OFF_OUTLINE),
        "cup-outline" => Some(icons::CUP_OUTLINE),
        "map-check-outline" => Some(icons::MAP_CHECK_OUTLINE),
        "book-variant" => Some(icons::BOOK_VARIANT),
        "shuriken" => Some(icons::SHURIKEN),
        "pan-left" => Some(icons::PAN_LEFT),
        "movie-open-star" => Some(icons::MOVIE_OPEN_STAR),
        "robot-industrial" => Some(icons::ROBOT_INDUSTRIAL),
        "crosshairs-question" => Some(icons::CROSSHAIRS_QUESTION),
        "sort-clock-ascending-outline" => Some(icons::SORT_CLOCK_ASCENDING_OUTLINE),
        "movie-outline" => Some(icons::MOVIE_OUTLINE),
        "percent-outline" => Some(icons::PERCENT_OUTLINE),
        "folder-multiple" => Some(icons::FOLDER_MULTIPLE),
        "timer-check-outline" => Some(icons::TIMER_CHECK_OUTLINE),
        "toolbox" => Some(icons::TOOLBOX),
        "relation-zero-or-one-to-only-one" => Some(icons::RELATION_ZERO_OR_ONE_TO_ONLY_ONE),
        "ghost-off-outline" => Some(icons::GHOST_OFF_OUTLINE),
        "link-variant-plus" => Some(icons::LINK_VARIANT_PLUS),
        "dots-horizontal" => Some(icons::DOTS_HORIZONTAL),
        "calendar-import" => Some(icons::CALENDAR_IMPORT),
        "link-variant-remove" => Some(icons::LINK_VARIANT_REMOVE),
        "angle-right" => Some(icons::ANGLE_RIGHT),
        "cards-playing-spade" => Some(icons::CARDS_PLAYING_SPADE),
        "email-fast-outline" => Some(icons::EMAIL_FAST_OUTLINE),
        "lock-plus-outline" => Some(icons::LOCK_PLUS_OUTLINE),
        "format-list-group-plus" => Some(icons::FORMAT_LIST_GROUP_PLUS),
        "cellphone-charging" => Some(icons::CELLPHONE_CHARGING),
        "archive-search-outline" => Some(icons::ARCHIVE_SEARCH_OUTLINE),
        "battery-high" => Some(icons::BATTERY_HIGH),
        "order-bool-ascending" => Some(icons::ORDER_BOOL_ASCENDING),
        "alpha-r" => Some(icons::ALPHA_R),
        "door" => Some(icons::DOOR),
        "alpha-n" => Some(icons::ALPHA_N),
        "phone-rotate-portrait" => Some(icons::PHONE_ROTATE_PORTRAIT),
        "ladybug" => Some(icons::LADYBUG),
        "store-remove-outline" => Some(icons::STORE_REMOVE_OUTLINE),
        "list-status" => Some(icons::LIST_STATUS),
        _ => None,
    }
}
