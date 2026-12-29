//! Per-document display settings: SketchUp's **Shadows** and **Fog**.
//!
//! The record is document state (`tables/display.json`, `.ymodel` minor 22): a
//! sun (for shading), and a distance-fog band. It is **not** session chrome: a
//! reopened document keeps its sun and fog, and every carrier renders the same
//! values.
//!
//! # What is really modelled
//!
//! * **Shadows** here means the sun used for **shading**: the direction the
//!   existing single directional light comes from, plus on/off. The document
//!   additionally persists a **cast** flag (a future shadow map). The flag and
//!   its direction are modelled here so a reopened document keeps the choice;
//!   the renderer consumes [`ShadowSettings::shadow_direction`] and owns the
//!   pass itself.
//! * **Fog** is distance fog: geometry blends toward the fog colour between
//!   `start` and `end` model units from the camera.
//!
//! # Conventions
//!
//! Azimuth is degrees clockwise from world `+Y` (north) seen from above;
//! elevation is degrees above the horizon (`0` = horizontal, `90` = zenith).
//! The unit vector toward the sun is `(cos(elev)·sin(az), cos(elev)·cos(az),
//! sin(elev))`. Fog distances are model units and `end > start`; the colour is
//! sRGB bytes.

use serde_json::{Map, Value};

use crate::CadError;
include!("sun_vector.rs");
