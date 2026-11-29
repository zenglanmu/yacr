#![allow(unused_imports, unused_macros)]
use super::*;

impl Mapper<'_> {
    pub(crate) fn unmodelled(&mut self, label: &str, object: ObjectId) {
        *self.unmodelled_types.entry(label.to_string()).or_insert(0) += 1;
        self.note(
            crate::ELEMENT_NOT_MODELLED,
            format!("{label} has no cad-db vector mapping and was skipped"),
            Some(object),
        );
    }

    pub(crate) fn reject(&mut self, object: ObjectId, reason: &str) {
        self.rejected += 1;
        self.note(
            GEOMETRY_REJECTED,
            format!("element was skipped: {reason}"),
            Some(object),
        );
    }
}
pub(crate) fn map_halign(align: HAlign) -> (TextAlignH, bool) {
    match align {
        HAlign::Left => (TextAlignH::Left, false),
        HAlign::Center => (TextAlignH::Center, false),
        HAlign::Right => (TextAlignH::Right, false),
        // The domain has no aligned/fit/middle variants; left is the honest
        // neutral fallback and the loss is reported.
        HAlign::Aligned | HAlign::Fit | HAlign::Middle => (TextAlignH::Left, true),
    }
}
pub(crate) fn map_valign(align: VAlign) -> TextAlignV {
    match align {
        VAlign::Baseline => TextAlignV::Baseline,
        VAlign::Bottom => TextAlignV::Bottom,
        VAlign::Middle => TextAlignV::Middle,
        VAlign::Top => TextAlignV::Top,
    }
}
pub(crate) fn map_attachment(attachment: Attachment) -> (TextAlignH, TextAlignV) {
    use Attachment as A;
    let h = match attachment {
        A::TopLeft | A::MiddleLeft | A::BottomLeft => TextAlignH::Left,
        A::TopCenter | A::MiddleCenter | A::BottomCenter => TextAlignH::Center,
        A::TopRight | A::MiddleRight | A::BottomRight => TextAlignH::Right,
    };
    let v = match attachment {
        A::TopLeft | A::TopCenter | A::TopRight => TextAlignV::Top,
        A::MiddleLeft | A::MiddleCenter | A::MiddleRight => TextAlignV::Middle,
        A::BottomLeft | A::BottomCenter | A::BottomRight => TextAlignV::Bottom,
    };
    (h, v)
}
