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
