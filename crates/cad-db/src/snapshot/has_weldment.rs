impl DocumentSnapshot {

    pub fn has_weldment_gussets(&self) -> bool {
        self.tables
            .get(TableKind::WeldmentGussets)
            .is_some_and(|rows| !rows.is_empty())
    }

    pub fn has_weldment_features(&self) -> bool {
        self.tables
            .get(TableKind::WeldmentFeatures)
            .is_some_and(|rows| !rows.is_empty())
    }

    pub fn has_weldment(&self) -> bool {
        self.tables
            .get(TableKind::Weldment)
            .is_some_and(|rows| !rows.is_empty())
    }
}
