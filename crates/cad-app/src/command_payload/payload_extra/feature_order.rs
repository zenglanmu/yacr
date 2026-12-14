//! `FEATUREDELETE` / `FEATUREREORDER` typed payloads.

/// `FEATUREDELETE <order>`: one applied feature-history order.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FeatureOrderInput {
    pub order: u32,
}

/// `FEATUREREORDER <order> <new_order>`: two applied feature-history orders.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FeatureReorderInput {
    pub order: u32,
    pub new_order: u32,
}
