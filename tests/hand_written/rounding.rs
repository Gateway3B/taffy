use taffy::prelude::*;
use taffy_test_helpers::new_test_tree;

#[test]
fn rounding_doesnt_leave_gaps() {
    // First create an instance of TaffyTree
    let mut taffy = new_test_tree();

    let w_square = Size { width: length(100.3), height: length(100.3) };
    let child_a = taffy.new_leaf(Style { size: w_square, ..Default::default() }).unwrap();
    let child_b = taffy.new_leaf(Style { size: w_square, ..Default::default() }).unwrap();

    let root_node = taffy
        .new_with_children(
            Style {
                size: Size { width: length(963.3333), height: length(1000.) },
                justify_content: JustifyContent::CENTER,
                ..Default::default()
            },
            &[child_a, child_b],
        )
        .unwrap();

    taffy.compute_layout(root_node, Size::MAX_CONTENT).unwrap();
    taffy.print_tree(root_node);

    let layout_a = taffy.layout(child_a).unwrap();
    let layout_b = taffy.layout(child_b).unwrap();
    assert_eq!(layout_a.location.x + layout_a.size.width, layout_b.location.x);
}

/// At a scale factor of 1.5 a border one device pixel wide is 2/3 of a unit. Rounded to whole
/// units it comes out as 0 or 1 depending on where the box falls; rounded to the device-pixel
/// grid it is one device pixel wherever the box is, and every edge is on a device pixel.
#[test]
fn rounding_to_a_grid_keeps_thin_borders() {
    const SCALE: f32 = 1.5;
    let border = 1.0 / SCALE;
    let mut taffy = new_test_tree();
    taffy.set_rounding_grid(SCALE);

    let rows: Vec<NodeId> = (0..12)
        .map(|_| {
            taffy
                .new_leaf(Style {
                    size: Size { width: length(300.0), height: length(69.867) },
                    border: Rect { left: zero(), right: zero(), top: zero(), bottom: length(border) },
                    ..Default::default()
                })
                .unwrap()
        })
        .collect();
    let root =
        taffy.new_with_children(Style { flex_direction: FlexDirection::Column, ..Default::default() }, &rows).unwrap();
    taffy.compute_layout(root, Size::MAX_CONTENT).unwrap();

    let on_grid = |value: f32| ((value * SCALE) - (value * SCALE).round()).abs() < 1e-3;
    let mut bottom = 0.0;
    for row in rows {
        let layout = taffy.layout(row).unwrap();
        assert!(
            (layout.border.bottom - border).abs() < 1e-3,
            "border {} at {}",
            layout.border.bottom,
            layout.location.y
        );
        assert!(on_grid(layout.location.y) && on_grid(layout.size.height), "{layout:?} is off the grid");
        assert_eq!(layout.location.y, bottom, "a gap or an overlap between rows");
        bottom = layout.location.y + layout.size.height;
    }
}
