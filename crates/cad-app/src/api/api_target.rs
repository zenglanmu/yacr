#![allow(unused_imports, unused_macros)]
use super::*;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ApiTarget {
    pub document: DocumentId,
    pub database: DatabaseId,
    pub viewport: ViewportId,
}
#[derive(Debug, Clone, PartialEq)]
pub enum ApiRequest {
    Commit {
        expected_revision: Revision,
        edits: Vec<EntityEdit>,
    },
    SelectByRefs {
        refs: Vec<SelectionRef>,
        mode: SelectionMode,
    },
    SelectByObjectIds {
        ids: Vec<ObjectId>,
        mode: SelectionMode,
    },
}
#[derive(Debug, Clone, PartialEq)]
pub enum EntityEdit {
    Insert {
        layer: LayerId,
        space: SpaceId,
        entity: NewEntity,
    },
    Translate {
        reference: SelectionRef,
        delta: Point3,
    },
    Delete {
        reference: SelectionRef,
    },
}
#[derive(Debug, Clone, PartialEq)]
pub enum NewEntity {
    Line {
        start: Point3,
        end: Point3,
    },
    Circle {
        center: Point3,
        radius: f64,
    },
    Arc {
        center: Point3,
        radius: f64,
        start_angle: f64,
        end_angle: f64,
    },
    /// A straight-segment polyline. `closed` joins the last point to the first;
    /// bulges and a stroke width are not part of the plugin creation set.
    Polyline {
        points: Vec<Point3>,
        closed: bool,
    },
    /// A single-line text run in the `Standard` style (`StyleId(0)`).
    Text {
        value: String,
        origin: Point3,
        height: f64,
        /// Rotation in radians (the database's own unit).
        rotation: f64,
    },
}
#[derive(Debug, Clone, PartialEq)]
pub struct ApiOutcome {
    pub created: Vec<ObjectId>,
    pub changes: Option<Arc<ChangeSet>>,
}
#[derive(Debug, Clone)]
pub struct RawCommandTrace {
    pub command: CommandId,
    pub result: Result<Arc<CommandOutcome>, CadError>,
}
#[derive(Debug, Clone)]
pub struct TracedCommandOutcome {
    pub result: Result<Arc<CommandOutcome>, CadError>,
    pub commands: Vec<RawCommandTrace>,
}
pub(crate) fn traced_command(
    command: CommandId,
    result: Result<Arc<CommandOutcome>, CadError>,
) -> TracedCommandOutcome {
    TracedCommandOutcome {
        result: result.clone(),
        commands: vec![RawCommandTrace { command, result }],
    }
}
