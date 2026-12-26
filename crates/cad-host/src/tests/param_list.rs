//! Document-level parameter list host reads (ADR-0043 P1).
//!
//! The host projects the base table plus the active configuration's status; these
//! contracts pin the row order, each status word, the suppressed-row base value,
//! the active name, and the no-document empty answer.

use super::*;

use cad_db::{DbEntity, DbObject, DrawingDatabase, DrawingDatabaseBuilder, Layer};
use cad_domain::param::{
    Expr, ParamBindings, ParamConfig, ParamConfigTable, ParamKind, ParamRow, ParamSeq, ParamTable,
};
use cad_domain::{
    DatabaseId, EntityId, LayerId, ObjectId, Revision, SemanticGeometry, SpaceId, TransactionId,
};

fn circle(id: u128, radius: f64) -> DbEntity {
    DbEntity {
        object: DbObject {
            id: ObjectId(id),
            type_key: "AcDbCircle".to_string(),
            revision: Revision(0),
            source_handle: None,
        },
        id: EntityId(id),
        layer: LayerId(0),
        space: SpaceId::Model,
        geometry: SemanticGeometry::Circle {
            center: p(0.0, 0.0),
            normal: cad_domain::Point3 {
                x: 0.0,
                y: 0.0,
                z: 1.0,
            },
            radius,
        },
        draw_order: 0,
    }
}

/// Base rows `r=20`, `q=10`, `s=7`; a circle bound to `r`; the given
/// configuration table and optional active configuration.
fn param_database_with_configs(configs: ParamConfigTable, active: Option<&str>) -> DrawingDatabase {
    let mut builder = DrawingDatabaseBuilder::new(DatabaseId(11));
    builder
        .insert_layer(Layer {
            id: LayerId(0),
            name: "0".to_string(),
            visible: true,
        })
        .expect("layer");
    builder.insert_entity(circle(1, 20.0)).expect("circle");
    let table = ParamTable::from_rows([
        ParamRow::new(ParamSeq(1), "r", ParamKind::Length, Expr::Num(20.0)).expect("r"),
        ParamRow::new(ParamSeq(2), "q", ParamKind::Length, Expr::Num(10.0)).expect("q"),
        ParamRow::new(ParamSeq(3), "s", ParamKind::Length, Expr::Num(7.0)).expect("s"),
    ])
    .expect("table");
    builder.set_parameters(table).expect("parameters");
    builder.set_param_configs(configs).expect("configs");
    builder
        .set_param_bindings(
            EntityId(1),
            ParamBindings::from_entries([("radius".to_string(), Expr::Ref(ParamSeq(1)))])
                .expect("bindings"),
        )
        .expect("bindings");
    let mut database = builder.finish().expect("param database");
    if let Some(name) = active {
        database
            .set_active_configuration(Some(name.to_string()), "test", TransactionId(1))
            .expect("active config");
    }
    database
}

/// `mix` overrides `r=5` and suppresses `s`.
fn mix_configs() -> ParamConfigTable {
    let mut configs = ParamConfigTable::new();
    let mut mix = ParamConfig::new("mix").expect("name");
    mix.set_description("Thin variant").expect("description");
    mix.set_override(ParamSeq(1), Expr::Num(5.0))
        .expect("override");
    mix.suppress(ParamSeq(3));
    configs.insert(mix).expect("config");
    configs
}

/// A single `small` configuration overriding `r=12`.
fn small_configs() -> ParamConfigTable {
    let mut configs = ParamConfigTable::new();
    let mut small = ParamConfig::new("small").expect("name");
    small
        .set_override(ParamSeq(1), Expr::Num(12.0))
        .expect("override");
    configs.insert(small).expect("config");
    configs
}

/// `Base` overrides `r=12`; `Child` extends `Base` and overrides `q=30`.
fn base_child_configs() -> ParamConfigTable {
    let mut configs = ParamConfigTable::new();
    let mut base = ParamConfig::new("Base").expect("name");
    base.set_override(ParamSeq(1), Expr::Num(12.0))
        .expect("override");
    configs.insert(base).expect("config");
    let mut child = ParamConfig::new("Child")
        .expect("name")
        .with_parent("Base")
        .expect("parent");
    child
        .set_override(ParamSeq(2), Expr::Num(30.0))
        .expect("override");
    configs.insert(child).expect("config");
    configs
}

/// `large` overrides `r=30`; `small` overrides `r=12`.
fn large_small_configs() -> ParamConfigTable {
    let mut configs = ParamConfigTable::new();
    let mut large = ParamConfig::new("large").expect("name");
    large
        .set_override(ParamSeq(1), Expr::Num(30.0))
        .expect("override");
    configs.insert(large).expect("config");
    let mut small = ParamConfig::new("small").expect("name");
    small
        .set_override(ParamSeq(1), Expr::Num(12.0))
        .expect("override");
    configs.insert(small).expect("config");
    configs
}

/// `small` overrides `r=12`; `child` extends `small` with no override of its own.
fn child_of_small_configs() -> ParamConfigTable {
    let mut configs = ParamConfigTable::new();
    let mut small = ParamConfig::new("small").expect("name");
    small
        .set_override(ParamSeq(1), Expr::Num(12.0))
        .expect("override");
    configs.insert(small).expect("config");
    let child = ParamConfig::new("child")
        .expect("name")
        .with_parent("small")
        .expect("parent");
    configs.insert(child).expect("config");
    configs
}

/// Base rows `r=20`, `q=10`, `s=7`; `mix` overrides `r=5` and suppresses `s`.
fn param_database(activate_mix: bool) -> DrawingDatabase {
    param_database_with_configs(mix_configs(), activate_mix.then_some("mix"))
}

fn core_for_database(database: DrawingDatabase) -> HostCore {
    let core = core();
    {
        let mut controller = core.controller.borrow_mut();
        let document = controller.document_id;
        controller
            .application
            .workspace
            .documents
            .get_mut(&document)
            .expect("the host always has a document")
            .drawing = Arc::new(database);
    }
    core
}

fn param_core(activate_mix: bool) -> HostCore {
    core_for_database(param_database(activate_mix))
}

/// A production-shaped core with no document at startup.
fn no_document_core() -> HostCore {
    let platform = HostPlatform {
        files: Rc::new(FakeFiles::default()),
        config_store: Rc::new(FakeConfig),
        surface: Rc::new(FakeSurface),
        resources: Rc::new(UnsupportedResources),
        capabilities: capabilities(false),
    };
    let mut options = options();
    options.document_at_start = StartDocument::Empty;
    HostCore::new(options, platform, RenderSessionHandle::default()).expect("empty host core")
}

#[test]
fn the_base_table_lists_every_row_as_inherited() {
    let list = param_core(false).param_list().expect("the host answers");
    assert_eq!(list.active, None);
    assert_eq!(list.total, 3, "total counts the base rows");
    let rows: Vec<(&str, &str, f64)> = list
        .rows
        .iter()
        .map(|row| (row.name.as_str(), row.status.as_str(), row.value))
        .collect();
    assert_eq!(
        rows,
        vec![
            ("r", "inherited", 20.0),
            ("q", "inherited", 10.0),
            ("s", "inherited", 7.0)
        ],
        "ascending sequence order, base values"
    );
    assert!(list.rows.iter().all(|row| row.kind == "length"));
    assert!(list
        .rows
        .iter()
        .all(|row| row.unit.as_deref() == Some("mm")));
    assert_eq!(list.configurations.len(), 1);
    assert_eq!(list.configurations[0].name, "mix");
    assert!(!list.configurations[0].active);
    assert_eq!(list.configurations[0].overrides, 1);
    assert_eq!(list.configurations[0].suppressed, 1);
    assert_eq!(list.configurations[0].description, "Thin variant");
    let cells: Vec<Vec<(&str, &str, f64)>> = list
        .rows
        .iter()
        .map(|row| {
            row.configs
                .iter()
                .map(|cell| (cell.name.as_str(), cell.status.as_str(), cell.value))
                .collect()
        })
        .collect();
    assert_eq!(
        cells,
        vec![
            vec![("mix", "overridden", 5.0)],
            vec![("mix", "inherited", 10.0)],
            vec![("mix", "suppressed", 7.0)],
        ],
        "cells are computed from the configuration's own chain, even when it is not active"
    );
}

#[test]
fn the_active_configuration_marks_overridden_inherited_and_suppressed_rows() {
    let list = param_core(true).param_list().expect("the host answers");
    assert_eq!(list.active.as_deref(), Some("mix"));
    assert!(list.configurations[0].active);
    assert_eq!(list.total, 3);
    let rows: Vec<(&str, &str, f64)> = list
        .rows
        .iter()
        .map(|row| (row.name.as_str(), row.status.as_str(), row.value))
        .collect();
    assert_eq!(
        rows,
        vec![
            // The override is the effective value.
            ("r", "overridden", 5.0),
            // `q` is referenced by no binding and no config: inherited.
            ("q", "inherited", 10.0),
            // `s` is removed from the effective table but still listed at its
            // base value.
            ("s", "suppressed", 7.0),
        ]
    );
    assert_eq!(
        list.rows[0].seq, 1,
        "the wire row carries the table sequence"
    );
    for row in &list.rows {
        let cell = &row.configs[0];
        assert_eq!(cell.name, "mix");
        assert_eq!(
            (row.value, row.status.as_str()),
            (cell.value, cell.status.as_str()),
            "the active row agrees with its configuration cell"
        );
    }
}

#[test]
fn no_document_answers_an_empty_list() {
    let core = no_document_core();
    assert!(core.controller.borrow().drawing().is_none());
    let list = core.param_list().expect("no document is not an error");
    assert_eq!(list.active, None);
    assert!(list.rows.is_empty());
    assert_eq!(list.total, 0);
}

#[test]
fn no_configurations_list_empty_config_cells() {
    let core = core_for_database(param_database_with_configs(ParamConfigTable::new(), None));
    let list = core.param_list().expect("the base table lists");
    assert!(list.configurations.is_empty());
    assert_eq!(list.total, 3);
    assert!(
        list.rows.iter().all(|row| row.configs.is_empty()),
        "a document without configurations has no config cells"
    );
}

#[test]
fn one_configuration_cells_project_override_and_inherited_values() {
    let core = core_for_database(param_database_with_configs(small_configs(), None));
    let list = core.param_list().expect("the host answers");
    assert_eq!(list.active, None);
    assert_eq!(list.configurations.len(), 1);
    let cells: Vec<Vec<(&str, &str, f64)>> = list
        .rows
        .iter()
        .map(|row| {
            row.configs
                .iter()
                .map(|cell| (cell.name.as_str(), cell.status.as_str(), cell.value))
                .collect()
        })
        .collect();
    assert_eq!(
        cells,
        vec![
            vec![("small", "overridden", 12.0)],
            vec![("small", "inherited", 10.0)],
            vec![("small", "inherited", 7.0)],
        ]
    );
}

#[test]
fn a_child_cell_inherits_the_parent_override_with_overridden_status() {
    let core = core_for_database(param_database_with_configs(base_child_configs(), None));
    let list = core.param_list().expect("the host answers");
    let names: Vec<&str> = list
        .configurations
        .iter()
        .map(|config| config.name.as_str())
        .collect();
    assert_eq!(names, vec!["Base", "Child"], "cells follow name order");
    let cell = |row: usize, column: usize| {
        let cell = &list.rows[row].configs[column];
        (cell.name.as_str(), cell.status.as_str(), cell.value)
    };
    assert_eq!(cell(0, 0), ("Base", "overridden", 12.0));
    assert_eq!(
        cell(0, 1),
        ("Child", "overridden", 12.0),
        "resolve_active marks a sequence overridden when any ancestor replaces it"
    );
    assert_eq!(cell(1, 0), ("Base", "inherited", 10.0));
    assert_eq!(cell(1, 1), ("Child", "overridden", 30.0));
    assert_eq!(cell(2, 0), ("Base", "inherited", 7.0));
    assert_eq!(cell(2, 1), ("Child", "inherited", 7.0));
}

#[test]
fn activating_a_configuration_matches_its_cell_and_leaves_cells_unchanged() {
    let inactive = core_for_database(param_database_with_configs(base_child_configs(), None))
        .param_list()
        .expect("base list");
    let inactive_cells: Vec<Vec<crate::param::ParamConfigCell>> = inactive
        .rows
        .iter()
        .map(|row| row.configs.clone())
        .collect();
    for name in ["Base", "Child"] {
        let list = core_for_database(param_database_with_configs(
            base_child_configs(),
            Some(name),
        ))
        .param_list()
        .expect("active list");
        assert_eq!(list.active.as_deref(), Some(name));
        let column = list
            .configurations
            .iter()
            .position(|config| config.name == name)
            .expect("the active configuration is listed");
        for row in &list.rows {
            let cell = &row.configs[column];
            assert_eq!(
                (row.value, row.status.as_str()),
                (cell.value, cell.status.as_str()),
                "the active row agrees with its configuration cell"
            );
        }
        let cells: Vec<Vec<crate::param::ParamConfigCell>> =
            list.rows.iter().map(|row| row.configs.clone()).collect();
        assert_eq!(
            cells, inactive_cells,
            "activation never moves the per-configuration columns"
        );
    }
}

#[test]
fn configuration_cells_follow_the_table_after_rename_and_delete() {
    let mut configs = base_child_configs();
    configs.rename("Base", "Alpha").expect("rename");
    let list = core_for_database(param_database_with_configs(configs, None))
        .param_list()
        .expect("renamed list");
    let names: Vec<&str> = list
        .configurations
        .iter()
        .map(|config| config.name.as_str())
        .collect();
    assert_eq!(names, vec!["Alpha", "Child"]);
    let r_cells: Vec<(&str, &str, f64)> = list.rows[0]
        .configs
        .iter()
        .map(|cell| (cell.name.as_str(), cell.status.as_str(), cell.value))
        .collect();
    assert_eq!(
        r_cells,
        vec![("Alpha", "overridden", 12.0), ("Child", "overridden", 12.0)]
    );

    let mut configs = base_child_configs();
    configs.remove("Child").expect("child config");
    let list = core_for_database(param_database_with_configs(configs, None))
        .param_list()
        .expect("deleted list");
    assert_eq!(list.configurations.len(), 1);
    assert_eq!(list.configurations[0].name, "Base");
    assert!(list
        .rows
        .iter()
        .all(|row| row.configs.len() == 1 && row.configs[0].name == "Base"));
}

#[test]
fn every_row_reports_the_base_value_independently_of_the_active_configuration() {
    let small = core_for_database(param_database_with_configs(
        large_small_configs(),
        Some("small"),
    ))
    .param_list()
    .expect("active small list");
    assert_eq!(small.active.as_deref(), Some("small"));
    let r = &small.rows[0];
    assert_eq!(r.name, "r");
    assert_eq!(
        r.base, 20.0,
        "base stays the base table value under an override"
    );
    assert_eq!(
        r.value, 12.0,
        "value is the active configuration's effective value"
    );
    assert_eq!(r.status, "overridden");
    let cells: Vec<(&str, f64)> = r
        .configs
        .iter()
        .map(|cell| (cell.name.as_str(), cell.value))
        .collect();
    assert_eq!(
        cells,
        vec![("large", 30.0), ("small", 12.0)],
        "configuration cells keep their own effective values in name order"
    );
    assert_eq!(small.rows[1].name, "q");
    assert_eq!(
        (small.rows[1].base, small.rows[1].value),
        (10.0, 10.0),
        "a row with no override reports the same value and base"
    );

    let large = core_for_database(param_database_with_configs(
        large_small_configs(),
        Some("large"),
    ))
    .param_list()
    .expect("active large list");
    assert_eq!(
        (large.rows[0].base, large.rows[0].value),
        (20.0, 30.0),
        "switching the active configuration moves value but never base"
    );
    assert_eq!(large.rows[0].status, "overridden");

    let base = core_for_database(param_database_with_configs(large_small_configs(), None))
        .param_list()
        .expect("base list");
    assert_eq!(base.active, None);
    for row in &base.rows {
        assert_eq!(
            row.value, row.base,
            "without an active configuration the effective value is the base value"
        );
    }
    assert_eq!(base.rows[0].base, 20.0);
    assert_eq!(base.rows[0].value, 20.0);
}

#[test]
fn a_suppressed_row_keeps_the_base_value_in_both_columns() {
    let list = param_core(true).param_list().expect("active mix list");
    // `mix` overrides r=5 and suppresses s; the base rows are r=20, s=7.
    let r = &list.rows[0];
    assert_eq!((r.base, r.value), (20.0, 5.0));
    let s = &list.rows[2];
    assert_eq!(s.status, "suppressed");
    assert_eq!(
        (s.base, s.value),
        (7.0, 7.0),
        "a suppressed row falls back to the base value in value and keeps it in base"
    );
    let cell = &s.configs[0];
    assert_eq!(
        (cell.value, cell.status.as_str()),
        (7.0, "suppressed"),
        "the suppressed configuration cell also reports the base fallback"
    );
}

#[test]
fn a_child_configuration_without_its_own_override_still_reports_the_base_value() {
    let list = core_for_database(param_database_with_configs(
        child_of_small_configs(),
        Some("child"),
    ))
    .param_list()
    .expect("child active list");
    assert_eq!(list.active.as_deref(), Some("child"));
    let r = &list.rows[0];
    assert_eq!(
        r.base, 20.0,
        "inheriting an override does not move the base value"
    );
    assert_eq!(
        r.value, 12.0,
        "the child inherits the parent's r=12 override"
    );
    assert_eq!(r.status, "overridden");
    let child_cell = r
        .configs
        .iter()
        .find(|cell| cell.name == "child")
        .expect("child cell");
    assert_eq!(
        (child_cell.value, child_cell.status.as_str()),
        (12.0, "overridden"),
        "the inherited cell reports the parent's effective value"
    );
}
