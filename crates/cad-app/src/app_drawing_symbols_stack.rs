//! `BALLOONSTACK`: stacked paper item-number balloons in one transaction.
//!
//! The first balloon is centred at `(x, y)`; each following balloon is moved
//! along the selected direction by the previous radius + its own radius +
//! `spacing`. Every balloon reuses [`write_balloon_shape`] and, with a leader
//! target, [`balloon_leader_rim`] + [`push_leader`], so the 14 shapes, `SIZE`
//! rules, layer 0 / Paper / z=0 / draw_order bands and leader rows stay exactly
//! those of `BALLOON`. All rows are committed through one
//! [`Application::commit_symbol_entities`] transaction/undo step.

use crate::app_drawing::next_transaction_id;
use crate::app_drawing_symbols::{BALLOON_ARROW_ORDER, BALLOON_LEADER_ORDER};
use crate::app_drawing_symbols_balloon::{balloon_leader_rim, balloon_radius, write_balloon_shape};
use crate::app_drawing_symbols_leader::push_leader;
use crate::*;

use cad_domain::SpaceId;

/// One stable, zero-write refusal with its `drawing.*` marker.
fn invalid(code: &str, detail: impl std::fmt::Display) -> CadError {
    CadError::InvalidInput(format!("{code}: {detail}"))
}

impl Application {
    /// `BALLOONSTACK <x> <y> <item> [<item> ...] [DIRECTION UP|DOWN|LEFT|RIGHT]`
    /// `[SPACING <mm>] [SHAPE ...] [SIZE TIGHT|<mm>] [LEADER <tx> <ty> ...]`:
    /// one to 64 stacked balloons on the active paper sheet, one transaction
    /// and one undo step.
    pub(crate) fn draw_balloon_stack(
        &mut self,
        session: &SessionState,
        command: &Command,
    ) -> CadResult<CommandOutcome> {
        let input = match &command.payload {
            CommandPayload::BalloonStack(input) => input.clone(),
            _ => {
                return Err(invalid(
                    "drawing.balloonstack_payload",
                    "BALLOONSTACK takes a BalloonStack { x, y, items, direction, spacing, shape, size, leaders } payload",
                ))
            }
        };
        let SpaceId::Paper(layout) = session.active_space else {
            return Err(invalid(
                "drawing.no_sheet",
                "BALLOONSTACK writes onto the active paper sheet; switch to a sheet first",
            ));
        };
        if !(input.x.is_finite() && input.y.is_finite()) {
            return Err(invalid(
                "drawing.symbol_position",
                "BALLOONSTACK needs finite paper coordinates",
            ));
        }
        if input.items.is_empty() || input.items.len() > BALLOON_STACK_MAX_ITEMS {
            return Err(invalid(
                "drawing.balloonstack_argument",
                "BALLOONSTACK takes 1 to 64 positive integer items",
            ));
        }
        if input.items.iter().any(|item| *item == 0) {
            return Err(invalid(
                "drawing.balloon_item",
                "the BOM item must be a positive integer",
            ));
        }
        if !(input.spacing.is_finite()
            && (0.0..=BALLOON_STACK_MAX_SPACING).contains(&input.spacing))
        {
            return Err(invalid(
                "drawing.balloonstack_spacing",
                "BALLOONSTACK SPACING must be a finite number from 0 to 1000",
            ));
        }
        if matches!(
            input.size,
            Some(BalloonSize::Fixed(diameter))
                if !(diameter.is_finite() && diameter > 0.0 && diameter <= 1000.0)
        ) {
            return Err(invalid(
                "drawing.balloon_size",
                "BALLOON SIZE must be TIGHT or a finite number greater than 0 and at most 1000",
            ));
        }
        if let Some(leaders) = &input.leaders {
            if leaders.len() != input.items.len()
                || leaders.iter().flatten().any(|coord| !coord.is_finite())
            {
                return Err(invalid(
                    "drawing.balloonstack_argument",
                    "BALLOONSTACK LEADER takes 2 finite targets per item",
                ));
            }
        }
        let document_id = command.document;
        let drawing = self.drawing(document_id)?.clone();
        if drawing.layout(layout).is_none() {
            return Err(invalid(
                "drawing.no_sheet",
                format!("layout {} does not exist", layout.0),
            ));
        }
        if drawing.layer(LayerId(0)).is_none() {
            return Err(invalid(
                "drawing.missing_layer",
                "BALLOONSTACK writes on layer 0, which this document does not have",
            ));
        }
        let (dx, dy) = input.direction.unit_vector();
        let mut centers: Vec<(f64, f64, f64)> = Vec::with_capacity(input.items.len());
        let mut previous_radius = 0.0;
        let mut cx = input.x;
        let mut cy = input.y;
        for (index, item) in input.items.iter().enumerate() {
            let radius = balloon_radius(input.size, *item);
            if index > 0 {
                let step = previous_radius + radius + input.spacing;
                cx += dx * step;
                cy += dy * step;
                if !(cx.is_finite() && cy.is_finite()) {
                    return Err(invalid(
                        "drawing.symbol_position",
                        "BALLOONSTACK positions must be finite",
                    ));
                }
            }
            centers.push((cx, cy, radius));
            previous_radius = radius;
        }
        let mut candidate = drawing;
        let transaction = next_transaction_id();
        let mut entities = Vec::new();
        for (index, item) in input.items.iter().enumerate() {
            let (cx, cy, radius) = centers[index];
            write_balloon_shape(
                &mut candidate,
                layout,
                &mut entities,
                input.shape,
                *item,
                cx,
                cy,
                radius,
            );
            if let Some(leaders) = &input.leaders {
                let [tx, ty] = leaders[index];
                let rim = balloon_leader_rim(input.shape, cx, cy, *item, tx, ty, radius)?;
                push_leader(
                    &mut candidate,
                    layout,
                    &mut entities,
                    rim,
                    (tx, ty),
                    BALLOON_LEADER_ORDER,
                    BALLOON_ARROW_ORDER,
                );
            }
        }
        let (change_set, objects) = self.commit_symbol_entities(
            document_id,
            candidate,
            transaction,
            "balloonstack",
            &entities,
        )?;
        let items_text = input
            .items
            .iter()
            .map(|item| item.to_string())
            .collect::<Vec<_>>()
            .join(", ");
        let noun = if input.items.len() == 1 {
            "balloon"
        } else {
            "balloons"
        };
        let diagnostic = Diagnostic {
            object: None,
            code: "drawing.balloon_stack_created".into(),
            message: format!(
                "BALLOONSTACK: wrote {} stacked {noun} for items {items_text} from ({x} , {y}) \
                 going {direction} with {spacing} mm gaps; associative BOM links and a symbol \
                 library are NOT IMPLEMENTED",
                input.items.len(),
                x = input.x,
                y = input.y,
                direction = input.direction.as_token(),
                spacing = input.spacing,
            ),
        };
        Ok(CommandOutcome {
            objects,
            changes: Some(Arc::new(change_set)),
            diagnostics: vec![diagnostic],
            measurement: None,
            point_report: None,
        })
    }
}
