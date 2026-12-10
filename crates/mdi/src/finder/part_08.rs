// This file was generated. DO NOT EDIT.
use crate::{Icon, icons};

#[cfg(feature = "pyo3")]
use pyo3::exceptions::PyDeprecationWarning;

#[cfg(feature = "pyo3")]
use pyo3::prelude::*;

pub(super) fn find_part_8(#[cfg(feature = "pyo3")] py: Python, slug: &str) -> Option<Icon> {
    match slug {
        "zodiac-pisces" => Some(icons::ZODIAC_PISCES),
        "wallet-outline" => Some(icons::WALLET_OUTLINE),
        "hand-back-right-off" => Some(icons::HAND_BACK_RIGHT_OFF),
        "chevron-up" => Some(icons::CHEVRON_UP),
        "star-david" => Some(icons::STAR_DAVID),
        "washing-machine-alert" => Some(icons::WASHING_MACHINE_ALERT),
        #[allow(deprecated)]
        "openid" => {
            #[cfg(feature = "pyo3")]
            {
                PyDeprecationWarning::new_err("The icon 'openid' is deprecated.").print(py);
            }
            Some(icons::OPENID)
        }
        "alpha-i" => Some(icons::ALPHA_I),
        "key-outline" => Some(icons::KEY_OUTLINE),
        "chair-school" => Some(icons::CHAIR_SCHOOL),
        "image-marker" => Some(icons::IMAGE_MARKER),
        "arrow-left-drop-circle" => Some(icons::ARROW_LEFT_DROP_CIRCLE),
        "weather-hazy" => Some(icons::WEATHER_HAZY),
        "book-cross" => Some(icons::BOOK_CROSS),
        "clock-time-five" => Some(icons::CLOCK_TIME_FIVE),
        "rollerblade" => Some(icons::ROLLERBLADE),
        "bench" => Some(icons::BENCH),
        "warehouse" => Some(icons::WAREHOUSE),
        "link-box-outline" => Some(icons::LINK_BOX_OUTLINE),
        "printer-off-outline" => Some(icons::PRINTER_OFF_OUTLINE),
        "calendar-week-outline" => Some(icons::CALENDAR_WEEK_OUTLINE),
        "movie-open-edit" => Some(icons::MOVIE_OPEN_EDIT),
        "page-layout-header-footer" => Some(icons::PAGE_LAYOUT_HEADER_FOOTER),
        #[allow(deprecated)]
        "wechat" => {
            #[cfg(feature = "pyo3")]
            {
                PyDeprecationWarning::new_err("The icon 'wechat' is deprecated.").print(py);
            }
            Some(icons::WECHAT)
        }
        "elevator" => Some(icons::ELEVATOR),
        "phone-outgoing-outline" => Some(icons::PHONE_OUTGOING_OUTLINE),
        "gamepad-circle-down" => Some(icons::GAMEPAD_CIRCLE_DOWN),
        "account-cowboy-hat-outline" => Some(icons::ACCOUNT_COWBOY_HAT_OUTLINE),
        "quadcopter" => Some(icons::QUADCOPTER),
        #[allow(deprecated)]
        "babel" => {
            #[cfg(feature = "pyo3")]
            {
                PyDeprecationWarning::new_err("The icon 'babel' is deprecated.").print(py);
            }
            Some(icons::BABEL)
        }
        "folder-key" => Some(icons::FOLDER_KEY),
        "table-arrow-left" => Some(icons::TABLE_ARROW_LEFT),
        "format-text" => Some(icons::FORMAT_TEXT),
        "table-edit" => Some(icons::TABLE_EDIT),
        "emoticon-neutral-outline" => Some(icons::EMOTICON_NEUTRAL_OUTLINE),
        "airplane-plus" => Some(icons::AIRPLANE_PLUS),
        "equalizer" => Some(icons::EQUALIZER),
        "numeric-1-box-multiple-outline" => Some(icons::NUMERIC_1_BOX_MULTIPLE_OUTLINE),
        "chevron-left-box-outline" => Some(icons::CHEVRON_LEFT_BOX_OUTLINE),
        "water-remove-outline" => Some(icons::WATER_REMOVE_OUTLINE),
        "star-shooting" => Some(icons::STAR_SHOOTING),
        "folder-network-outline" => Some(icons::FOLDER_NETWORK_OUTLINE),
        "timer-lock-open-outline" => Some(icons::TIMER_LOCK_OPEN_OUTLINE),
        "earth-box-plus" => Some(icons::EARTH_BOX_PLUS),
        "eye-arrow-right-outline" => Some(icons::EYE_ARROW_RIGHT_OUTLINE),
        "message-text-clock" => Some(icons::MESSAGE_TEXT_CLOCK),
        "tag-minus-outline" => Some(icons::TAG_MINUS_OUTLINE),
        "menorah" => Some(icons::MENORAH),
        "archive-music-outline" => Some(icons::ARCHIVE_MUSIC_OUTLINE),
        "spa" => Some(icons::SPA),
        "engine" => Some(icons::ENGINE),
        "movie-cog" => Some(icons::MOVIE_COG),
        #[allow(deprecated)]
        "language-cpp" => {
            #[cfg(feature = "pyo3")]
            {
                PyDeprecationWarning::new_err("The icon 'language-cpp' is deprecated.").print(py);
            }
            Some(icons::LANGUAGE_CPP)
        }
        "truck" => Some(icons::TRUCK),
        "cloud-search" => Some(icons::CLOUD_SEARCH),
        "tennis" => Some(icons::TENNIS),
        "blood-bag" => Some(icons::BLOOD_BAG),
        "home-edit-outline" => Some(icons::HOME_EDIT_OUTLINE),
        "numeric-9-plus" => Some(icons::NUMERIC_9_PLUS),
        "dice-4" => Some(icons::DICE_4),
        "stairs-down" => Some(icons::STAIRS_DOWN),
        #[allow(deprecated)]
        "hulu" => {
            #[cfg(feature = "pyo3")]
            {
                PyDeprecationWarning::new_err("The icon 'hulu' is deprecated.").print(py);
            }
            Some(icons::HULU)
        }
        "account-arrow-right" => Some(icons::ACCOUNT_ARROW_RIGHT),
        "timer-star-outline" => Some(icons::TIMER_STAR_OUTLINE),
        "database-arrow-up" => Some(icons::DATABASE_ARROW_UP),
        "vector-radius" => Some(icons::VECTOR_RADIUS),
        "arrow-up-left-bold" => Some(icons::ARROW_UP_LEFT_BOLD),
        "alphabet-greek" => Some(icons::ALPHABET_GREEK),
        "server-plus-outline" => Some(icons::SERVER_PLUS_OUTLINE),
        "vector-union" => Some(icons::VECTOR_UNION),
        #[allow(deprecated)]
        "dolby" => {
            #[cfg(feature = "pyo3")]
            {
                PyDeprecationWarning::new_err("The icon 'dolby' is deprecated.").print(py);
            }
            Some(icons::DOLBY)
        }
        "table-plus" => Some(icons::TABLE_PLUS),
        "trending-neutral" => Some(icons::TRENDING_NEUTRAL),
        "movie-plus" => Some(icons::MOVIE_PLUS),
        "trophy-variant-outline" => Some(icons::TROPHY_VARIANT_OUTLINE),
        "cookie-refresh-outline" => Some(icons::COOKIE_REFRESH_OUTLINE),
        "microphone-question-outline" => Some(icons::MICROPHONE_QUESTION_OUTLINE),
        "archive-remove-outline" => Some(icons::ARCHIVE_REMOVE_OUTLINE),
        "expand-all-outline" => Some(icons::EXPAND_ALL_OUTLINE),
        "monitor-lock" => Some(icons::MONITOR_LOCK),
        "account-circle-outline" => Some(icons::ACCOUNT_CIRCLE_OUTLINE),
        "office-building-cog" => Some(icons::OFFICE_BUILDING_COG),
        "comment-eye-outline" => Some(icons::COMMENT_EYE_OUTLINE),
        "numeric-7-box-outline" => Some(icons::NUMERIC_7_BOX_OUTLINE),
        "sickle" => Some(icons::SICKLE),
        "layers-outline" => Some(icons::LAYERS_OUTLINE),
        "network-strength-3-alert" => Some(icons::NETWORK_STRENGTH_3_ALERT),
        "transit-connection-variant" => Some(icons::TRANSIT_CONNECTION_VARIANT),
        "toy-brick-remove" => Some(icons::TOY_BRICK_REMOVE),
        "transition-masked" => Some(icons::TRANSITION_MASKED),
        "pencil-plus-outline" => Some(icons::PENCIL_PLUS_OUTLINE),
        "glass-mug-variant-off" => Some(icons::GLASS_MUG_VARIANT_OFF),
        "order-bool-descending" => Some(icons::ORDER_BOOL_DESCENDING),
        "sail-boat-sink" => Some(icons::SAIL_BOAT_SINK),
        "comma-box-outline" => Some(icons::COMMA_BOX_OUTLINE),
        "bee" => Some(icons::BEE),
        "archive-off-outline" => Some(icons::ARCHIVE_OFF_OUTLINE),
        "vector-selection" => Some(icons::VECTOR_SELECTION),
        "set-left" => Some(icons::SET_LEFT),
        "lightbulb-off-outline" => Some(icons::LIGHTBULB_OFF_OUTLINE),
        "furigana-vertical" => Some(icons::FURIGANA_VERTICAL),
        "sort-alphabetical-variant" => Some(icons::SORT_ALPHABETICAL_VARIANT),
        "seat-flat" => Some(icons::SEAT_FLAT),
        "forest-outline" => Some(icons::FOREST_OUTLINE),
        "bus-clock" => Some(icons::BUS_CLOCK),
        "cigar" => Some(icons::CIGAR),
        "looks" => Some(icons::LOOKS),
        "comment-remove" => Some(icons::COMMENT_REMOVE),
        "shield-star-outline" => Some(icons::SHIELD_STAR_OUTLINE),
        "file-image-plus" => Some(icons::FILE_IMAGE_PLUS),
        "thermometer-alert" => Some(icons::THERMOMETER_ALERT),
        "train-car-gondola-full" => Some(icons::TRAIN_CAR_GONDOLA_FULL),
        "tortoise" => Some(icons::TORTOISE),
        "email-box" => Some(icons::EMAIL_BOX),
        "cast-off" => Some(icons::CAST_OFF),
        "calendar-range" => Some(icons::CALENDAR_RANGE),
        "shield-lock-outline" => Some(icons::SHIELD_LOCK_OUTLINE),
        "note-text" => Some(icons::NOTE_TEXT),
        "page-previous-outline" => Some(icons::PAGE_PREVIOUS_OUTLINE),
        "vote" => Some(icons::VOTE),
        "comment-bookmark" => Some(icons::COMMENT_BOOKMARK),
        "shaker" => Some(icons::SHAKER),
        "moon-new" => Some(icons::MOON_NEW),
        #[allow(deprecated)]
        "mapbox" => {
            #[cfg(feature = "pyo3")]
            {
                PyDeprecationWarning::new_err("The icon 'mapbox' is deprecated.").print(py);
            }
            Some(icons::MAPBOX)
        }
        "clock-time-nine-outline" => Some(icons::CLOCK_TIME_NINE_OUTLINE),
        "format-text-wrapping-clip" => Some(icons::FORMAT_TEXT_WRAPPING_CLIP),
        "arrow-up-bold-circle" => Some(icons::ARROW_UP_BOLD_CIRCLE),
        "music-rest-sixteenth" => Some(icons::MUSIC_REST_SIXTEENTH),
        "animation-play-outline" => Some(icons::ANIMATION_PLAY_OUTLINE),
        "step-backward-2" => Some(icons::STEP_BACKWARD_2),
        "fleur-de-lis" => Some(icons::FLEUR_DE_LIS),
        "fridge-variant-off-outline" => Some(icons::FRIDGE_VARIANT_OFF_OUTLINE),
        "earth" => Some(icons::EARTH),
        "hand-heart-outline" => Some(icons::HAND_HEART_OUTLINE),
        "alpha-d-circle" => Some(icons::ALPHA_D_CIRCLE),
        "chevron-left-circle-outline" => Some(icons::CHEVRON_LEFT_CIRCLE_OUTLINE),
        "grid-off" => Some(icons::GRID_OFF),
        "wifi-strength-1" => Some(icons::WIFI_STRENGTH_1),
        "tag-off-outline" => Some(icons::TAG_OFF_OUTLINE),
        "arrow-left-top" => Some(icons::ARROW_LEFT_TOP),
        "microsoft-xbox-controller-battery-unknown" => {
            Some(icons::MICROSOFT_XBOX_CONTROLLER_BATTERY_UNKNOWN)
        }
        "state-machine" => Some(icons::STATE_MACHINE),
        "book-heart" => Some(icons::BOOK_HEART),
        "hail" => Some(icons::HAIL),
        "food-steak" => Some(icons::FOOD_STEAK),
        "finance" => Some(icons::FINANCE),
        "rivet" => Some(icons::RIVET),
        "white-balance-sunny" => Some(icons::WHITE_BALANCE_SUNNY),
        "wifi-remove" => Some(icons::WIFI_REMOVE),
        "plus-box-multiple-outline" => Some(icons::PLUS_BOX_MULTIPLE_OUTLINE),
        "shield-key" => Some(icons::SHIELD_KEY),
        "rake" => Some(icons::RAKE),
        "puzzle-plus-outline" => Some(icons::PUZZLE_PLUS_OUTLINE),
        "file-tree" => Some(icons::FILE_TREE),
        "fan-speed-3" => Some(icons::FAN_SPEED_3),
        "camera-lock-open-outline" => Some(icons::CAMERA_LOCK_OPEN_OUTLINE),
        "headphones-bluetooth" => Some(icons::HEADPHONES_BLUETOOTH),
        "briefcase-eye-outline" => Some(icons::BRIEFCASE_EYE_OUTLINE),
        "emoticon-dead-outline" => Some(icons::EMOTICON_DEAD_OUTLINE),
        "image-broken" => Some(icons::IMAGE_BROKEN),
        "tag-heart-outline" => Some(icons::TAG_HEART_OUTLINE),
        "table-row-plus-after" => Some(icons::TABLE_ROW_PLUS_AFTER),
        "restart-alert" => Some(icons::RESTART_ALERT),
        "donkey" => Some(icons::DONKEY),
        "file-plus" => Some(icons::FILE_PLUS),
        "phone-dial-outline" => Some(icons::PHONE_DIAL_OUTLINE),
        "printer-off" => Some(icons::PRINTER_OFF),
        "fuse-blade" => Some(icons::FUSE_BLADE),
        "one-up" => Some(icons::ONE_UP),
        "storefront-edit-outline" => Some(icons::STOREFRONT_EDIT_OUTLINE),
        "hvac" => Some(icons::HVAC),
        "temple-buddhist-outline" => Some(icons::TEMPLE_BUDDHIST_OUTLINE),
        "pencil-ruler" => Some(icons::PENCIL_RULER),
        "blinds-vertical-closed" => Some(icons::BLINDS_VERTICAL_CLOSED),
        "battery-charging-wireless-outline" => Some(icons::BATTERY_CHARGING_WIRELESS_OUTLINE),
        "heart-circle-outline" => Some(icons::HEART_CIRCLE_OUTLINE),
        "video-high-definition" => Some(icons::VIDEO_HIGH_DEFINITION),
        "cellphone-dock" => Some(icons::CELLPHONE_DOCK),
        "ethernet-off" => Some(icons::ETHERNET_OFF),
        "movie-check" => Some(icons::MOVIE_CHECK),
        "razor-double-edge" => Some(icons::RAZOR_DOUBLE_EDGE),
        "skip-backward" => Some(icons::SKIP_BACKWARD),
        "folder-sync-outline" => Some(icons::FOLDER_SYNC_OUTLINE),
        "application-parentheses" => Some(icons::APPLICATION_PARENTHESES),
        "camera-flip-outline" => Some(icons::CAMERA_FLIP_OUTLINE),
        "arrow-up-drop-circle" => Some(icons::ARROW_UP_DROP_CIRCLE),
        "table-column-width" => Some(icons::TABLE_COLUMN_WIDTH),
        "power-cycle" => Some(icons::POWER_CYCLE),
        "hvac-off" => Some(icons::HVAC_OFF),
        "rename-box" => Some(icons::RENAME_BOX),
        "package-up" => Some(icons::PACKAGE_UP),
        "relation-many-to-zero-or-many" => Some(icons::RELATION_MANY_TO_ZERO_OR_MANY),
        "invoice-text-check" => Some(icons::INVOICE_TEXT_CHECK),
        "chart-sankey-variant" => Some(icons::CHART_SANKEY_VARIANT),
        "jump-rope" => Some(icons::JUMP_ROPE),
        "hexadecimal" => Some(icons::HEXADECIMAL),
        "boom-gate" => Some(icons::BOOM_GATE),
        "menu-down-outline" => Some(icons::MENU_DOWN_OUTLINE),
        "timeline-clock-outline" => Some(icons::TIMELINE_CLOCK_OUTLINE),
        "bomb-off" => Some(icons::BOMB_OFF),
        _ => None,
    }
}
