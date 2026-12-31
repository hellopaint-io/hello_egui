//! Scrolling to an item by index, in a list of rows with different heights.

use egui::{Align, Rect, ScrollArea, Vec2};
use egui_kittest::kittest::Queryable as _;
use egui_kittest::Harness;
use egui_virtual_list::VirtualList;

const HEIGHT: f32 = 400.0;

struct State {
    list: VirtualList,
    /// The rows' names. A row's height depends on its name.
    rows: Vec<i32>,
}

fn harness(rows: impl Iterator<Item = i32>) -> Harness<'static, State> {
    let state = State {
        list: VirtualList::new(),
        rows: rows.collect(),
    };
    Harness::builder()
        .with_size(Vec2::new(200.0, HEIGHT))
        .build_ui_state(
            |ui, state| {
                ScrollArea::vertical().animated(false).show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    let State { list, rows } = state;
                    list.ui_custom_layout(ui, rows.len(), |ui, index| {
                        let row = rows[index];
                        let height = 20.0 + 15.0 * row.rem_euclid(4) as f32;
                        ui.add_sized([100.0, height], egui::Button::new(format!("row {row}")));
                        1
                    });
                });
            },
            state,
        )
}

fn scroll_to(harness: &mut Harness<'_, State>, index: usize, align: Option<Align>) -> Rect {
    harness.state_mut().list.scroll_to_item(index, align);
    harness.run();
    let row = harness.state().rows[index];
    let rect = harness.get_by_label(&format!("row {row}")).rect();
    assert!(rect.min.y >= 0.0 && rect.max.y <= HEIGHT, "{row}: {rect:?}");
    rect
}

#[test]
fn scrolls_to_an_item() {
    let mut harness = harness(0..500);
    // Far below, never laid out before.
    let rect = scroll_to(&mut harness, 300, Some(Align::Center));
    assert!((rect.center().y - HEIGHT / 2.0).abs() < 5.0, "{rect:?}");
    // It stays there.
    harness.run_steps(5);
    assert_eq!(harness.get_by_label("row 300").rect(), rect);

    // Back up, over rows with known positions.
    let rect = scroll_to(&mut harness, 100, Some(Align::Center));
    assert!((rect.center().y - HEIGHT / 2.0).abs() < 5.0, "{rect:?}");

    // `None` leaves a visible row where it is.
    let visible = harness.get_by_label("row 101").rect();
    assert_eq!(scroll_to(&mut harness, 101, None), visible);

    // The ends can't be centered.
    scroll_to(&mut harness, 0, Some(Align::Center));
    scroll_to(&mut harness, 499, Some(Align::Center));
}

#[test]
fn scrolls_further_than_one_frame_lays_out() {
    let mut harness = harness(0..3000);
    // 1000 rows a frame.
    harness
        .state_mut()
        .list
        .scroll_to_item(2500, Some(Align::Center));
    harness.run_steps(6);
    let rect = harness.get_by_label("row 2500").rect();
    assert!((rect.center().y - HEIGHT / 2.0).abs() < 5.0, "{rect:?}");
}

#[test]
fn counts_items_inserted_in_the_same_frame() {
    let mut harness = harness(0..100);
    let state = harness.state_mut();
    state.rows.splice(0..0, -20..0);
    state.list.items_inserted_at_start(20);
    let rect = scroll_to(&mut harness, 50, Some(Align::Center));
    assert_eq!(harness.get_by_label("row 30").rect(), rect);
    assert!((rect.center().y - HEIGHT / 2.0).abs() < 5.0, "{rect:?}");
}

#[test]
fn ignores_an_index_past_the_end() {
    let mut harness = harness(0..10);
    harness.state_mut().list.scroll_to_item(10, None);
    harness.run();
    harness.get_by_label("row 0");
}
