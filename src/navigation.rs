use gtk4::gdk::ModifierType;
use gtk4::prelude::*;
use gtk4 as gtk;
use std::cell::RefCell;
use std::rc::Rc;

use crate::app::ViewerController;
use crate::keyboard::KeyAction;
use crate::layout::{
    compute_fit_page_scale, compute_fit_width_scale, continuous_page_top, CONTINUOUS_BOTTOM_MARGIN,
    CONTINUOUS_SIDE_MARGIN, CONTINUOUS_TOP_MARGIN,
};
use crate::viewer_state::{apply_render_request, sanitize_scale};

fn zoom_step_from_settings() -> f64 {
    crate::session::normalize_zoom_step(crate::session::load_app_settings().zoom_step)
}

pub(crate) fn scroll_zoom_step(delta_y: f64, state: ModifierType) -> f64 {
    if !state.contains(ModifierType::CONTROL_MASK) {
        return 0.0;
    }
    let zoom_step = zoom_step_from_settings();
    if delta_y < 0.0 {
        zoom_step
    } else if delta_y > 0.0 {
        -zoom_step
    } else {
        0.0
    }
}

pub(crate) fn handle_key_action(controller: &ViewerController, action: KeyAction) {
    let zoom_step = zoom_step_from_settings();
    match action {
        KeyAction::NextPage => {
            let page = controller.state.borrow().page_index + 1;
            navigate_to(controller, page);
        }
        KeyAction::PreviousPage => {
            let page = controller.state.borrow().page_index - 1;
            navigate_to(controller, page);
        }
        KeyAction::FirstPage => navigate_to(controller, 0),
        KeyAction::LastPage => {
            let page_count = controller.state.borrow().page_count;
            if page_count > 0 {
                navigate_to(controller, page_count - 1);
            }
        }
        KeyAction::ZoomIn => change_zoom(controller, zoom_step),
        KeyAction::ZoomOut => change_zoom(controller, -zoom_step),
        KeyAction::FitWidth => fit_width(controller),
        KeyAction::FitPage => fit_page(controller),
        KeyAction::RotateLeft => rotate_page(controller, -90),
        KeyAction::RotateRight => rotate_page(controller, 90),
        KeyAction::OpenFile => {
            controller
                .status
                .set_text("Abra um PDF pelo botão da barra de ferramentas ou pelo menu.");
        }
        KeyAction::FocusSearch => {
            controller.show_search();
        }
        KeyAction::ToggleFullscreen => toggle_fullscreen(controller),
        KeyAction::TogglePresentation => toggle_presentation_mode(controller),
    }
}

pub(crate) fn toggle_fullscreen(controller: &ViewerController) {
    if controller.window.is_fullscreen() {
        controller.window.unfullscreen();
        controller.header.set_visible(true);
        controller.menu_bar.set_visible(true);
        controller.toolbar_host.set_visible(true);
        controller.status.set_visible(true);
    } else {
        controller.header.set_visible(false);
        controller.window.fullscreen();
    }
}

pub(crate) fn toggle_presentation_mode(controller: &ViewerController) {
    let entering = controller.toolbar_host.is_visible() || controller.status.is_visible();
    controller.header.set_visible(!entering);
    controller.menu_bar.set_visible(!entering);
    controller.toolbar_host.set_visible(!entering);
    controller
        .search_host
        .set_visible(!entering && controller.search_bar.is_visible());
    controller.status.set_visible(!entering);
    if entering {
        controller.window.fullscreen();
    } else {
        controller.window.unfullscreen();
        controller.header.set_visible(true);
        controller.menu_bar.set_visible(true);
        controller.toolbar_host.set_visible(true);
        controller
            .search_host
            .set_visible(controller.search_bar.is_visible());
        controller.status.set_visible(true);
    }
    controller.area.queue_draw();
}

pub(crate) fn navigate_to(controller: &ViewerController, page_index: i32) {
    navigate_to_with_history(controller, page_index, true);
}

pub(crate) fn navigate_to_with_gen(
    search_generation: std::sync::Arc<std::sync::atomic::AtomicU64>,
    state: Rc<RefCell<crate::viewer_state::ViewerState>>,
    area: gtk::DrawingArea,
    scrolled: gtk::ScrolledWindow,
    path: std::path::PathBuf,
    page_index: i32,
    record_history: bool,
) {
    search_generation.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    let (path, page_index, scale, rotation) = {
        let mut s = state.borrow_mut();
        if s.page_count == 0 {
            return;
        }
        let current_scale = s.scale;
        let current_rotation = s.rotation;
        let target = page_index.clamp(0, s.page_count - 1);
        if target != s.page_index && record_history {
            let current_page = s.page_index;
            if s.page_history.len() == 128 {
                s.page_history.remove(0);
            }
            s.page_history.push(current_page);
            s.forward_history.clear();
        }
        let render_context = crate::viewer_state::apply_render_request(
            &mut s,
            Some(path),
            target,
            current_scale,
            current_rotation,
        );
        if s.split_sync && s.split_mode != crate::viewer_state::SplitViewMode::Off {
            s.sync_split_view_to_primary();
        }
        match render_context {
            Some((path, page_index, scale, rotation)) => (path, page_index, scale, rotation),
            None => return,
        }
    };
    area.queue_draw();
    let layout_mode = { state.borrow().layout_mode };
    let page_height_points = { state.borrow().page_height_points };
    if layout_mode == crate::viewer_state::LayoutMode::Continuous && page_height_points > 0.0 {
        let adjustment = scrolled.vadjustment();
        let target = crate::layout::continuous_page_top(page_index, page_height_points, scale);
        let lower = adjustment.lower();
        let upper = adjustment.upper();
        let page_size = adjustment.page_size();
        let max_value = (upper - page_size).max(lower);
        adjustment.set_value(target.clamp(lower, max_value));
    }
}

fn navigate_to_with_history(controller: &ViewerController, page_index: i32, record_history: bool) {
    let (path, page_index, scale, rotation) = {
        let mut state = controller.state.borrow_mut();
        if state.page_count == 0 {
            return;
        }
        let path = state.path.clone();
        let current_scale = state.scale;
        let current_rotation = state.rotation;
        let target = page_index.clamp(0, state.page_count - 1);
        if target != state.page_index && record_history {
            let current_page = state.page_index;
            if state.page_history.len() == 128 {
                state.page_history.remove(0);
            }
            state.page_history.push(current_page);
            state.forward_history.clear();
        }
        let render_context =
            apply_render_request(&mut state, path, target, current_scale, current_rotation);
        if state.split_sync && state.split_mode != crate::viewer_state::SplitViewMode::Off {
            state.sync_split_view_to_primary();
        }
        match render_context {
            Some((path, page_index, scale, rotation)) => (path, page_index, scale, rotation),
            None => return,
        }
    };
    let (layout_mode, page_height_points) = {
        let state = controller.state.borrow();
        (
            state.layout_mode,
            state.page_height_points,
        )
    };
    controller.request_render(path, page_index, scale, rotation);
    if layout_mode == crate::viewer_state::LayoutMode::Continuous && page_height_points > 0.0 {
        let adjustment = controller.scrolled.vadjustment();
        let target = continuous_page_top(page_index, page_height_points, scale);
        let lower = adjustment.lower();
        let upper = adjustment.upper();
        let page_size = adjustment.page_size();
        let max_value = (upper - page_size).max(lower);
        adjustment.set_value(target.clamp(lower, max_value));
    }
}

pub(crate) fn go_page_back(controller: &ViewerController) {
    let target = {
        let mut state = controller.state.borrow_mut();
        let Some(target) = state.page_history.pop() else {
            return;
        };
        let current_page = state.page_index;
        if state.forward_history.len() == 128 {
            state.forward_history.remove(0);
        }
        state.forward_history.push(current_page);
        target
    };
    navigate_to_with_history(controller, target, false);
}

pub(crate) fn go_page_forward(controller: &ViewerController) {
    let target = {
        let mut state = controller.state.borrow_mut();
        let Some(target) = state.forward_history.pop() else {
            return;
        };
        let current_page = state.page_index;
        if state.page_history.len() == 128 {
            state.page_history.remove(0);
        }
        state.page_history.push(current_page);
        target
    };
    navigate_to_with_history(controller, target, false);
}

pub(crate) fn change_zoom(controller: &ViewerController, delta: f64) {
    let (path, page_index, scale, rotation) = {
        let mut state = controller.state.borrow_mut();
        if state.page_count == 0 {
            return;
        }
        let path = state.path.clone();
        let current_page = state.page_index;
        let current_rotation = state.rotation;
        let next_scale = sanitize_scale(state.scale + delta);
        let render_context =
            apply_render_request(&mut state, path, current_page, next_scale, current_rotation);
        match render_context {
            Some((path, page_index, scale, rotation)) => (path, page_index, scale, rotation),
            None => return,
        }
    };
    controller.request_render(path, page_index, scale, rotation);
}

pub(crate) fn set_zoom(controller: &ViewerController, scale: f64) {
    let (path, page_index, scale, rotation) = {
        let mut state = controller.state.borrow_mut();
        if state.page_count == 0 {
            return;
        }
        let path = state.path.clone();
        let current_page = state.page_index;
        let current_rotation = state.rotation;
        let target_scale = sanitize_scale(scale);
        let render_context = apply_render_request(
            &mut state,
            path,
            current_page,
            target_scale,
            current_rotation,
        );
        match render_context {
            Some((path, page_index, scale, rotation)) => (path, page_index, scale, rotation),
            None => return,
        }
    };
    controller.request_render(path, page_index, scale, rotation);
}

pub(crate) fn rotate_page(controller: &ViewerController, delta: i32) {
    let (path, page_index, scale, rotation) = {
        let mut state = controller.state.borrow_mut();
        let path = match state.path.clone() {
            Some(path) => path,
            None => return,
        };
        let current_page = state.page_index;
        let current_scale = state.scale;
        let current_rotation = state.rotation;
        let render_context = apply_render_request(
            &mut state,
            Some(path),
            current_page,
            current_scale,
            current_rotation + delta,
        );
        match render_context {
            Some((path, page_index, scale, rotation)) => (path, page_index, scale, rotation),
            None => return,
        }
    };
    controller.request_render(path, page_index, scale, rotation);
}

pub(crate) fn fit_width(controller: &ViewerController) {
    let base_width = controller.scrolled.width().max(1);
    let (path, page_index, scale, rotation, layout_mode, page_height_points) = {
        let mut state = controller.state.borrow_mut();
        if state.page_width_points <= 0.0 {
            return;
        }
        let path = state.path.clone();
        let current_page = state.page_index;
        let current_rotation = state.rotation;
        let viewport_width = if state.layout_mode == crate::viewer_state::LayoutMode::Continuous {
            base_width
                .saturating_sub((CONTINUOUS_SIDE_MARGIN as i32) * 2)
                .saturating_sub(8)
                .max(1)
        } else {
            base_width.saturating_sub(32).max(1)
        };
        let next_scale = compute_fit_width_scale(state.page_width_points, viewport_width);
        let layout_mode = state.layout_mode;
        let page_height_points = state.page_height_points;
        let render_context =
            apply_render_request(&mut state, path, current_page, next_scale, current_rotation);
        match render_context {
            Some((path, page_index, scale, rotation)) => (
                path,
                page_index,
                scale,
                rotation,
                layout_mode,
                page_height_points,
            ),
            None => return,
        }
    };
    controller.request_render(path, page_index, scale, rotation);
    if layout_mode == crate::viewer_state::LayoutMode::Continuous && page_height_points > 0.0 {
        let adjustment = controller.scrolled.vadjustment();
        let target = continuous_page_top(page_index, page_height_points, scale);
        let lower = adjustment.lower();
        let upper = adjustment.upper();
        let page_size = adjustment.page_size();
        let max_value = (upper - page_size).max(lower);
        adjustment.set_value(target.clamp(lower, max_value));
    }
}

pub(crate) fn fit_page(controller: &ViewerController) {
    let base_width = controller.scrolled.width().max(1);
    let base_height = controller.scrolled.height().max(1);
    let (path, page_index, scale, rotation, layout_mode, page_height_points) = {
        let mut state = controller.state.borrow_mut();
        if state.page_width_points <= 0.0 || state.page_height_points <= 0.0 {
            return;
        }
        let path = state.path.clone();
        let current_page = state.page_index;
        let current_rotation = state.rotation;
        let (viewport_width, viewport_height) =
            if state.layout_mode == crate::viewer_state::LayoutMode::Continuous {
                (
                    base_width
                        .saturating_sub((CONTINUOUS_SIDE_MARGIN as i32) * 2)
                        .saturating_sub(8)
                        .max(1),
                    base_height
                        .saturating_sub((CONTINUOUS_TOP_MARGIN + CONTINUOUS_BOTTOM_MARGIN) as i32)
                        .saturating_sub(8)
                        .max(1),
                )
            } else {
                (
                    base_width.saturating_sub(32).max(1),
                    base_height.saturating_sub(56).max(1),
                )
            };
        let next_scale = compute_fit_page_scale(
            state.page_width_points,
            state.page_height_points,
            viewport_width,
            viewport_height,
        );
        let layout_mode = state.layout_mode;
        let page_height_points = state.page_height_points;
        let render_context =
            apply_render_request(&mut state, path, current_page, next_scale, current_rotation);
        match render_context {
            Some((path, page_index, scale, rotation)) => (
                path,
                page_index,
                scale,
                rotation,
                layout_mode,
                page_height_points,
            ),
            None => return,
        }
    };
    controller.request_render(path, page_index, scale, rotation);
    if layout_mode == crate::viewer_state::LayoutMode::Continuous && page_height_points > 0.0 {
        let adjustment = controller.scrolled.vadjustment();
        let target = continuous_page_top(page_index, page_height_points, scale);
        let lower = adjustment.lower();
        let upper = adjustment.upper();
        let page_size = adjustment.page_size();
        let max_value = (upper - page_size).max(lower);
        adjustment.set_value(target.clamp(lower, max_value));
    }
}
