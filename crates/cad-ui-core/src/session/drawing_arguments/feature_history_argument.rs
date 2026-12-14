//! `FEATUREDELETE <order>` / `FEATUREREORDER <order> <new_order>` typed lines.
//!
//! Both orders are unsigned applied-feature-history positions. A missing, extra
//! or non-integer token is refused by name before dispatch; a reorder to the same
//! order is refused here because the typed line would only request a no-op.

use cad_app::{CommandId, CommandPayload, FeatureOrderInput, FeatureReorderInput};

impl super::super::CadSession {
    /// `FEATUREDELETE <order>`: one applied feature-history order.
    pub(crate) fn featuredelete_argument(&self, argument: &str, text: &str) -> Result<(), String> {
        let parts: Vec<&str> = argument.split_whitespace().collect();
        let order = match parts.as_slice() {
            [order] => order.parse::<u32>().ok(),
            _ => None,
        };
        let Some(order) = order else {
            return self.refuse_argument(format!(
                "feature.delete_invalid: FEATUREDELETE takes one unsigned order; got {text}"
            ));
        };
        self.dispatch_typed_argument(
            "FEATUREDELETE",
            CommandId::FeatureDelete,
            CommandPayload::FeatureDelete(FeatureOrderInput { order }),
        )
    }

    /// `FEATUREREORDER <order> <new_order>`: two distinct unsigned orders.
    pub(crate) fn featurereorder_argument(&self, argument: &str, text: &str) -> Result<(), String> {
        let parts: Vec<&str> = argument.split_whitespace().collect();
        let parsed = match parts.as_slice() {
            [order, new_order] => order.parse::<u32>().ok().zip(new_order.parse::<u32>().ok()),
            _ => None,
        };
        let Some((order, new_order)) = parsed else {
            return self.refuse_argument(format!(
                "feature.reorder_invalid: FEATUREREORDER takes two unsigned orders; got {text}"
            ));
        };
        if order == new_order {
            return self.refuse_argument(
                "feature.reorder_invalid: the two orders must differ".to_string(),
            );
        }
        self.dispatch_typed_argument(
            "FEATUREREORDER",
            CommandId::FeatureReorder,
            CommandPayload::FeatureReorder(FeatureReorderInput { order, new_order }),
        )
    }
}
