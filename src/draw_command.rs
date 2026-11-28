use crate::paint::Paint;
use crate::shapes::Rect;
use crate::text::textbuffer::TextLayout;

pub enum DrawCommand {
    FillRect {
        rect: Rect,
        transform: glam::Mat3,
        paint: Paint,
    },
    Text {
        layout: TextLayout,
        transform: glam::Mat3,
        paint: Paint,
    },
}
