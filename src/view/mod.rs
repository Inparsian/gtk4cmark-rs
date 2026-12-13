mod imp;

use gtk4::glib::subclass::types::ObjectSubclassIsExt as _;
use gtk4::prelude::*;
use gtk4::glib::{self, Object};

use crate::ir::RenderMarker;
use crate::blocks::{BlockWidget, CodeBlock};

const MARKER_SPACING: i32 = 4;

glib::wrapper! {
    pub struct MarkdownView(ObjectSubclass<imp::MarkdownView>)
        @extends gtk4::Widget, gtk4::Box,
        @implements gtk4::Accessible, gtk4::Actionable, gtk4::Buildable, gtk4::ConstraintTarget, gtk4::Orientable;
}

impl Default for MarkdownView {
    fn default() -> Self {
        Object::builder().build()
    }
}

impl MarkdownView {
    /// Sets the function that is run before a new code block is appended.
    pub fn set_code_block_callback<F>(&self, callback: F)
    where
        F: Fn(&CodeBlock) + 'static,
    {
        let imp = self.imp();
        *imp.code_block_callback.borrow_mut() = Some(Box::new(callback));
    }
}

#[derive(Debug, Clone)]
struct MarkdownBlock {
    root: gtk4::Widget,
    marker_label: Option<gtk4::Label>,
    block: Box<dyn BlockWidget>,
}

impl MarkdownBlock {
    fn make_marker_label(marker: &RenderMarker) -> gtk4::Label {
        let indicator = match marker {
            RenderMarker::Bullet => "•",
            RenderMarker::Ordered(index) => &format!("{}.", index),
        };

        gtk4::Label::builder()
            .css_classes(["marker-label"])
            .valign(gtk4::Align::Start)
            .label(indicator)
            .build()
    }
    
    fn new(block: Box<dyn BlockWidget>, marker: Option<&RenderMarker>) -> Self {
        let root = gtk4::Box::builder()
            .orientation(gtk4::Orientation::Horizontal)
            .spacing(MARKER_SPACING)
            .css_classes(["marker-box"])
            .build();
        root.append(block.root());
        
        let marker_label = marker.map(Self::make_marker_label);
        if let Some(marker_label) = marker_label.clone() {
            root.prepend(&marker_label);
        }

        Self {
            root: root.upcast(),
            marker_label,
            block,
        }
    }

    fn set_marker(&mut self, marker: Option<&RenderMarker>) {
        if let Some(root) = self.root.downcast_ref::<gtk4::Box>() {
            if let Some(marker) = marker {
                if let Some(marker_label) = &self.marker_label {
                    root.remove(marker_label);
                }
                
                let new_marker_label = Self::make_marker_label(marker);
                root.prepend(&new_marker_label);
                self.marker_label = Some(new_marker_label);
            } else if let Some(marker_label) = &self.marker_label {
                root.remove(marker_label);
                self.marker_label = None;
            }
        }
    }
}