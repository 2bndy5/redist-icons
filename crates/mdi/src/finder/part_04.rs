// This file was generated. DO NOT EDIT.
use crate::{Icon, icons};

#[cfg(feature = "pyo3")]
use pyo3::exceptions::PyDeprecationWarning;

#[cfg(feature = "pyo3")]
use pyo3::prelude::*;

pub(super) fn find_part_4(#[cfg(feature = "pyo3")] py: Python, slug: &str) -> Option<Icon> {
    match slug {
        "podium-silver" => Some(icons::PODIUM_SILVER),
        "robot-vacuum-variant-alert" => Some(icons::ROBOT_VACUUM_VARIANT_ALERT),
        "file-document-check-outline" => Some(icons::FILE_DOCUMENT_CHECK_OUTLINE),
        "sticker-check-outline" => Some(icons::STICKER_CHECK_OUTLINE),
        "file-replace-outline" => Some(icons::FILE_REPLACE_OUTLINE),
        "chart-areaspline-variant" => Some(icons::CHART_AREASPLINE_VARIANT),
        "muffin" => Some(icons::MUFFIN),
        "movie-open-minus" => Some(icons::MOVIE_OPEN_MINUS),
        "hands-pray" => Some(icons::HANDS_PRAY),
        #[allow(deprecated)]
        "onepassword" => {
            #[cfg(feature = "pyo3")]
            {
                PyDeprecationWarning::new_err("The icon 'onepassword' is deprecated.").print(py);
            }
            Some(icons::ONEPASSWORD)
        }
        "head" => Some(icons::HEAD),
        "format-float-right" => Some(icons::FORMAT_FLOAT_RIGHT),
        "radiology-box-outline" => Some(icons::RADIOLOGY_BOX_OUTLINE),
        "view-dashboard-edit-outline" => Some(icons::VIEW_DASHBOARD_EDIT_OUTLINE),
        "close-box" => Some(icons::CLOSE_BOX),
        "numeric-9-circle-outline" => Some(icons::NUMERIC_9_CIRCLE_OUTLINE),
        "home-sound-out-outline" => Some(icons::HOME_SOUND_OUT_OUTLINE),
        "cloud-check-outline" => Some(icons::CLOUD_CHECK_OUTLINE),
        "alpha-r-circle-outline" => Some(icons::ALPHA_R_CIRCLE_OUTLINE),
        "archive-lock" => Some(icons::ARCHIVE_LOCK),
        "tune-vertical-variant" => Some(icons::TUNE_VERTICAL_VARIANT),
        "fruit-cherries" => Some(icons::FRUIT_CHERRIES),
        "hops" => Some(icons::HOPS),
        "source-commit-local" => Some(icons::SOURCE_COMMIT_LOCAL),
        "dock-top" => Some(icons::DOCK_TOP),
        "upload-box-outline" => Some(icons::UPLOAD_BOX_OUTLINE),
        "unfold-more-horizontal" => Some(icons::UNFOLD_MORE_HORIZONTAL),
        "play-speed" => Some(icons::PLAY_SPEED),
        "wrench-clock-outline" => Some(icons::WRENCH_CLOCK_OUTLINE),
        "message-plus" => Some(icons::MESSAGE_PLUS),
        "file-cancel" => Some(icons::FILE_CANCEL),
        "hand-wave" => Some(icons::HAND_WAVE),
        "arrow-collapse-left" => Some(icons::ARROW_COLLAPSE_LEFT),
        "ev-plug-tesla" => Some(icons::EV_PLUG_TESLA),
        "home-outline" => Some(icons::HOME_OUTLINE),
        "vector-line" => Some(icons::VECTOR_LINE),
        "panorama-vertical-outline" => Some(icons::PANORAMA_VERTICAL_OUTLINE),
        "cloud" => Some(icons::CLOUD),
        "web-box" => Some(icons::WEB_BOX),
        "attachment-minus" => Some(icons::ATTACHMENT_MINUS),
        "alpha-p-box-outline" => Some(icons::ALPHA_P_BOX_OUTLINE),
        "battery-outline" => Some(icons::BATTERY_OUTLINE),
        "cactus" => Some(icons::CACTUS),
        "face-man-shimmer" => Some(icons::FACE_MAN_SHIMMER),
        "archive-settings" => Some(icons::ARCHIVE_SETTINGS),
        "find-replace" => Some(icons::FIND_REPLACE),
        "pencil-plus" => Some(icons::PENCIL_PLUS),
        "database-check" => Some(icons::DATABASE_CHECK),
        "flag-plus" => Some(icons::FLAG_PLUS),
        "database-settings-outline" => Some(icons::DATABASE_SETTINGS_OUTLINE),
        "clock-star-four-points-outline" => Some(icons::CLOCK_STAR_FOUR_POINTS_OUTLINE),
        "cog-refresh" => Some(icons::COG_REFRESH),
        "flash-triangle-outline" => Some(icons::FLASH_TRIANGLE_OUTLINE),
        "thought-bubble-outline" => Some(icons::THOUGHT_BUBBLE_OUTLINE),
        "progress-check" => Some(icons::PROGRESS_CHECK),
        "numeric-7-box" => Some(icons::NUMERIC_7_BOX),
        "cloud-plus-outline" => Some(icons::CLOUD_PLUS_OUTLINE),
        #[allow(deprecated)]
        "digital-ocean" => {
            #[cfg(feature = "pyo3")]
            {
                PyDeprecationWarning::new_err("The icon 'digital-ocean' is deprecated.").print(py);
            }
            Some(icons::DIGITAL_OCEAN)
        }
        "view-grid" => Some(icons::VIEW_GRID),
        "key-minus" => Some(icons::KEY_MINUS),
        "selection-ellipse" => Some(icons::SELECTION_ELLIPSE),
        "robot-off-outline" => Some(icons::ROBOT_OFF_OUTLINE),
        "epsilon" => Some(icons::EPSILON),
        "comment-minus" => Some(icons::COMMENT_MINUS),
        "puzzle-minus-outline" => Some(icons::PUZZLE_MINUS_OUTLINE),
        "camera-front" => Some(icons::CAMERA_FRONT),
        "water-off" => Some(icons::WATER_OFF),
        "email-open-multiple-outline" => Some(icons::EMAIL_OPEN_MULTIPLE_OUTLINE),
        "responsive" => Some(icons::RESPONSIVE),
        "book-sync-outline" => Some(icons::BOOK_SYNC_OUTLINE),
        "shield-lock" => Some(icons::SHIELD_LOCK),
        "kettle-steam" => Some(icons::KETTLE_STEAM),
        "access-point" => Some(icons::ACCESS_POINT),
        "lan-check" => Some(icons::LAN_CHECK),
        "currency-php" => Some(icons::CURRENCY_PHP),
        "archive-lock-outline" => Some(icons::ARCHIVE_LOCK_OUTLINE),
        "swap-vertical-circle" => Some(icons::SWAP_VERTICAL_CIRCLE),
        "lasso" => Some(icons::LASSO),
        "checkbox-multiple-marked-outline" => Some(icons::CHECKBOX_MULTIPLE_MARKED_OUTLINE),
        "ideogram-cjk-variant" => Some(icons::IDEOGRAM_CJK_VARIANT),
        "cabin-a-frame" => Some(icons::CABIN_A_FRAME),
        "fast-forward-15" => Some(icons::FAST_FORWARD_15),
        "arrow-expand-horizontal" => Some(icons::ARROW_EXPAND_HORIZONTAL),
        "car-defrost-rear" => Some(icons::CAR_DEFROST_REAR),
        "pipe-leak" => Some(icons::PIPE_LEAK),
        "railroad-light" => Some(icons::RAILROAD_LIGHT),
        "monitor-cellphone" => Some(icons::MONITOR_CELLPHONE),
        "tumble-dryer-off" => Some(icons::TUMBLE_DRYER_OFF),
        "folder-lock-open-outline" => Some(icons::FOLDER_LOCK_OPEN_OUTLINE),
        "drawing-box" => Some(icons::DRAWING_BOX),
        "fruit-grapes-outline" => Some(icons::FRUIT_GRAPES_OUTLINE),
        "format-line-spacing" => Some(icons::FORMAT_LINE_SPACING),
        "triangle" => Some(icons::TRIANGLE),
        "star-minus-outline" => Some(icons::STAR_MINUS_OUTLINE),
        "lightbulb-on-40" => Some(icons::LIGHTBULB_ON_40),
        "file-tree-outline" => Some(icons::FILE_TREE_OUTLINE),
        "door-sliding-open" => Some(icons::DOOR_SLIDING_OPEN),
        "podium-bronze" => Some(icons::PODIUM_BRONZE),
        "storefront-minus-outline" => Some(icons::STOREFRONT_MINUS_OUTLINE),
        "diamond" => Some(icons::DIAMOND),
        "bug" => Some(icons::BUG),
        "console" => Some(icons::CONSOLE),
        "folder-home-outline" => Some(icons::FOLDER_HOME_OUTLINE),
        "tag-off" => Some(icons::TAG_OFF),
        "arrow-left-right-bold-outline" => Some(icons::ARROW_LEFT_RIGHT_BOLD_OUTLINE),
        "progress-download" => Some(icons::PROGRESS_DOWNLOAD),
        "floppy-variant" => Some(icons::FLOPPY_VARIANT),
        "bank-remove" => Some(icons::BANK_REMOVE),
        "arrow-expand-right" => Some(icons::ARROW_EXPAND_RIGHT),
        "alpha-i-box" => Some(icons::ALPHA_I_BOX),
        #[allow(deprecated)]
        "atlassian" => {
            #[cfg(feature = "pyo3")]
            {
                PyDeprecationWarning::new_err("The icon 'atlassian' is deprecated.").print(py);
            }
            Some(icons::ATLASSIAN)
        }
        "delete-empty" => Some(icons::DELETE_EMPTY),
        "account-tie-voice-outline" => Some(icons::ACCOUNT_TIE_VOICE_OUTLINE),
        "summit" => Some(icons::SUMMIT),
        "folder-marker-outline" => Some(icons::FOLDER_MARKER_OUTLINE),
        "menu-left-outline" => Some(icons::MENU_LEFT_OUTLINE),
        "email-minus" => Some(icons::EMAIL_MINUS),
        "note-check" => Some(icons::NOTE_CHECK),
        "gesture-swipe-left" => Some(icons::GESTURE_SWIPE_LEFT),
        "ticket-confirmation" => Some(icons::TICKET_CONFIRMATION),
        "information-symbol" => Some(icons::INFORMATION_SYMBOL),
        "dharmachakra" => Some(icons::DHARMACHAKRA),
        "credit-card-multiple" => Some(icons::CREDIT_CARD_MULTIPLE),
        "briefcase-arrow-left-right-outline" => Some(icons::BRIEFCASE_ARROW_LEFT_RIGHT_OUTLINE),
        "chart-pie-outline" => Some(icons::CHART_PIE_OUTLINE),
        "shield-half" => Some(icons::SHIELD_HALF),
        "account-tie-hat-outline" => Some(icons::ACCOUNT_TIE_HAT_OUTLINE),
        "train-car-box-open" => Some(icons::TRAIN_CAR_BOX_OPEN),
        #[allow(deprecated)]
        "google-cardboard" => {
            #[cfg(feature = "pyo3")]
            {
                PyDeprecationWarning::new_err("The icon 'google-cardboard' is deprecated.")
                    .print(py);
            }
            Some(icons::GOOGLE_CARDBOARD)
        }
        "pig-variant-outline" => Some(icons::PIG_VARIANT_OUTLINE),
        "dice-multiple" => Some(icons::DICE_MULTIPLE),
        "arrow-down-thick" => Some(icons::ARROW_DOWN_THICK),
        #[allow(deprecated)]
        "evernote" => {
            #[cfg(feature = "pyo3")]
            {
                PyDeprecationWarning::new_err("The icon 'evernote' is deprecated.").print(py);
            }
            Some(icons::EVERNOTE)
        }
        "data-matrix-edit" => Some(icons::DATA_MATRIX_EDIT),
        "message-video" => Some(icons::MESSAGE_VIDEO),
        "receipt-send" => Some(icons::RECEIPT_SEND),
        "home-switch-outline" => Some(icons::HOME_SWITCH_OUTLINE),
        "car-cruise-control" => Some(icons::CAR_CRUISE_CONTROL),
        "pencil-remove" => Some(icons::PENCIL_REMOVE),
        "robot-happy" => Some(icons::ROBOT_HAPPY),
        "fruit-citrus-off" => Some(icons::FRUIT_CITRUS_OFF),
        "video-standard-definition" => Some(icons::VIDEO_STANDARD_DEFINITION),
        "vpn" => Some(icons::VPN),
        "numeric-7-box-multiple" => Some(icons::NUMERIC_7_BOX_MULTIPLE),
        "message-cog-outline" => Some(icons::MESSAGE_COG_OUTLINE),
        "yurt" => Some(icons::YURT),
        "home-lightning-bolt" => Some(icons::HOME_LIGHTNING_BOLT),
        "information-slab-circle" => Some(icons::INFORMATION_SLAB_CIRCLE),
        "code-tags" => Some(icons::CODE_TAGS),
        "message-settings" => Some(icons::MESSAGE_SETTINGS),
        "briefcase-account-outline" => Some(icons::BRIEFCASE_ACCOUNT_OUTLINE),
        "arrow-collapse-all" => Some(icons::ARROW_COLLAPSE_ALL),
        "coffee-maker-check" => Some(icons::COFFEE_MAKER_CHECK),
        "hand-water" => Some(icons::HAND_WATER),
        "message" => Some(icons::MESSAGE),
        "arrow-down-left" => Some(icons::ARROW_DOWN_LEFT),
        "movie-open-remove-outline" => Some(icons::MOVIE_OPEN_REMOVE_OUTLINE),
        "file-image-marker" => Some(icons::FILE_IMAGE_MARKER),
        "form-select" => Some(icons::FORM_SELECT),
        "timer-sand-full" => Some(icons::TIMER_SAND_FULL),
        "valve-open" => Some(icons::VALVE_OPEN),
        "alpha-l-circle-outline" => Some(icons::ALPHA_L_CIRCLE_OUTLINE),
        "bag-personal-off" => Some(icons::BAG_PERSONAL_OFF),
        "clipboard-multiple" => Some(icons::CLIPBOARD_MULTIPLE),
        "timer-play-outline" => Some(icons::TIMER_PLAY_OUTLINE),
        "abacus" => Some(icons::ABACUS),
        "cog-off" => Some(icons::COG_OFF),
        "cards-playing-club" => Some(icons::CARDS_PLAYING_CLUB),
        "barn" => Some(icons::BARN),
        "brightness-3" => Some(icons::BRIGHTNESS_3),
        "skull-scan-outline" => Some(icons::SKULL_SCAN_OUTLINE),
        "history" => Some(icons::HISTORY),
        "timer-edit-outline" => Some(icons::TIMER_EDIT_OUTLINE),
        "phone-off" => Some(icons::PHONE_OFF),
        "cart-plus" => Some(icons::CART_PLUS),
        #[allow(deprecated)]
        "ember" => {
            #[cfg(feature = "pyo3")]
            {
                PyDeprecationWarning::new_err("The icon 'ember' is deprecated.").print(py);
            }
            Some(icons::EMBER)
        }
        "egg-off-outline" => Some(icons::EGG_OFF_OUTLINE),
        "timer-plus-outline" => Some(icons::TIMER_PLUS_OUTLINE),
        "molecule" => Some(icons::MOLECULE),
        "upload-multiple-outline" => Some(icons::UPLOAD_MULTIPLE_OUTLINE),
        "dice-d10-outline" => Some(icons::DICE_D10_OUTLINE),
        "bluetooth-off" => Some(icons::BLUETOOTH_OFF),
        "white-balance-auto" => Some(icons::WHITE_BALANCE_AUTO),
        "share-variant-outline" => Some(icons::SHARE_VARIANT_OUTLINE),
        "alpha-v-circle" => Some(icons::ALPHA_V_CIRCLE),
        "puzzle-plus" => Some(icons::PUZZLE_PLUS),
        "battery-charging-wireless-50" => Some(icons::BATTERY_CHARGING_WIRELESS_50),
        "human-female-female" => Some(icons::HUMAN_FEMALE_FEMALE),
        "export" => Some(icons::EXPORT),
        "account-hard-hat-outline" => Some(icons::ACCOUNT_HARD_HAT_OUTLINE),
        "account-badge-outline" => Some(icons::ACCOUNT_BADGE_OUTLINE),
        "folder-arrow-up-outline" => Some(icons::FOLDER_ARROW_UP_OUTLINE),
        "vhs" => Some(icons::VHS),
        "tray" => Some(icons::TRAY),
        "toy-brick-minus-outline" => Some(icons::TOY_BRICK_MINUS_OUTLINE),
        "box-cutter" => Some(icons::BOX_CUTTER),
        "sitemap-outline" => Some(icons::SITEMAP_OUTLINE),
        "et" => Some(icons::ET),
        "arrow-u-right-bottom" => Some(icons::ARROW_U_RIGHT_BOTTOM),
        "robot-love-outline" => Some(icons::ROBOT_LOVE_OUTLINE),
        _ => None,
    }
}
