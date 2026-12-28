use serde::{Deserialize, Serialize};
use thiserror::Error;

/// What the phone shows: pages of widgets placed on a grid.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Layout {
    pub grid: Grid,
    pub pages: Vec<Page>,
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct Grid {
    pub columns: u8,
    pub rows: u8,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Page {
    pub name: String,
    pub widgets: Vec<WidgetPlacement>,
}

/// A widget on the landscape grid. `options` are the widget's own settings (for a button: its action).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct WidgetPlacement {
    pub widget: String,
    pub x: u8,
    pub y: u8,
    pub w: u8,
    pub h: u8,
    #[serde(default)]
    pub options: serde_json::Value,
}

#[derive(Debug, Error, PartialEq)]
pub enum LayoutError {
    #[error("the layout needs at least one page")]
    NoPages,
    #[error("the grid must have at least one column and one row")]
    EmptyGrid,
    #[error("widget '{widget}' on page '{page}' does not fit the {columns}x{rows} grid")]
    OutOfGrid {
        page: String,
        widget: String,
        columns: u8,
        rows: u8,
    },
}

impl Layout {
    pub fn validate(&self) -> Result<(), LayoutError> {
        if self.pages.is_empty() {
            return Err(LayoutError::NoPages);
        }
        if self.grid.columns == 0 || self.grid.rows == 0 {
            return Err(LayoutError::EmptyGrid);
        }
        for page in &self.pages {
            for w in &page.widgets {
                let fits = w.w > 0
                    && w.h > 0
                    && u16::from(w.x) + u16::from(w.w) <= u16::from(self.grid.columns)
                    && u16::from(w.y) + u16::from(w.h) <= u16::from(self.grid.rows);
                if !fits {
                    return Err(LayoutError::OutOfGrid {
                        page: page.name.clone(),
                        widget: w.widget.clone(),
                        columns: self.grid.columns,
                        rows: self.grid.rows,
                    });
                }
            }
        }
        Ok(())
    }

    /// Ids of the actions that buttons on any page point at.
    pub fn referenced_actions(&self) -> impl Iterator<Item = &str> {
        self.pages
            .iter()
            .flat_map(|p| p.widgets.iter())
            .filter(|w| w.widget == "button")
            .filter_map(|w| w.options.get("action").and_then(|a| a.as_str()))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn layout(widgets: Vec<WidgetPlacement>) -> Layout {
        Layout {
            grid: Grid { columns: 4, rows: 2 },
            pages: vec![Page {
                name: "Main".into(),
                widgets,
            }],
        }
    }

    fn placed(widget: &str, x: u8, y: u8, w: u8, h: u8) -> WidgetPlacement {
        WidgetPlacement {
            widget: widget.into(),
            x,
            y,
            w,
            h,
            options: json!({}),
        }
    }

    #[test]
    fn accepts_widgets_inside_the_grid() {
        assert_eq!(
            layout(vec![placed("cpu", 0, 0, 2, 2), placed("button", 3, 1, 1, 1)]).validate(),
            Ok(())
        );
    }

    #[test]
    fn rejects_widgets_outside_the_grid() {
        let err = layout(vec![placed("cpu", 3, 0, 2, 1)]).validate().unwrap_err();
        assert!(matches!(err, LayoutError::OutOfGrid { .. }));
        assert!(layout(vec![placed("cpu", 0, 0, 0, 1)]).validate().is_err());
    }

    #[test]
    fn lists_the_actions_buttons_point_at() {
        let mut button = placed("button", 0, 0, 1, 1);
        button.options = json!({ "action": "files" });
        let l = layout(vec![button, placed("cpu", 1, 0, 2, 2)]);
        assert_eq!(l.referenced_actions().collect::<Vec<_>>(), vec!["files"]);
    }
}
