#![allow(unused_imports, unused_macros)]
use super::*;

impl HighlightScene {
    pub(crate) fn missing(&mut self, code: &str, message: String) {
        self.diagnostics.push(Diagnostic {
            object: None,
            code: code.into(),
            message: message.clone(),
        });
        self.completeness = self
            .completeness
            .clone()
            .combine(Completeness::Missing(vec![message]));
    }

    pub(crate) fn partial(&mut self, code: &str, message: String) {
        self.diagnostics.push(Diagnostic {
            object: None,
            code: code.into(),
            message: message.clone(),
        });
        self.completeness = self
            .completeness
            .clone()
            .combine(Completeness::Partial(vec![message]));
    }
}
