
pub const ATTDEF_SELECTOR: &str = "ATTDEF";
pub const DASH_ATTDEF_SELECTOR: &str = "-ATTDEF";
pub const ATTEDIT_SELECTOR: &str = "ATTEDIT";
pub const DASH_ATTEDIT_SELECTOR: &str = "-ATTEDIT";
pub const EATTEDIT_SELECTOR: &str = "EATTEDIT";
pub const ATTIPEDIT_SELECTOR: &str = "ATTIPEDIT";
pub const GATTE_SELECTOR: &str = "GATTE";
pub const ATTSYNC_SELECTOR: &str = "ATTSYNC";
pub const ATTREDEF_SELECTOR: &str = "ATTREDEF";
pub const BATTORDER_SELECTOR: &str = "BATTORDER";
/// `BATTMAN EDIT|REMOVE|APPLY|SETTINGS ...`: the typed manager writes and the
/// session switch. A bare `BATTMAN` stays the read-only report and the chrome's
/// manager dialog.
pub const BATTMAN_SELECTOR: &str = "BATTMAN";
pub const ATTDISP_SELECTOR: &str = "ATTDISP";
/// `ATTOUT <path.csv>`: export the selected `INSERT`s' attribute values.
pub const ATTOUT_SELECTOR: &str = "ATTOUT";
/// `ATTIN <path.csv>`: import attribute values from one CSV file.
pub const ATTIN_SELECTOR: &str = "ATTIN";
