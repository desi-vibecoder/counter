pub mod state;
pub mod themes;

use std::cell::RefCell;
use std::rc::Rc;

use wasm_bindgen::prelude::*;
use wasm_bindgen::JsCast;
use web_sys::{
    Document, Element, Event, HtmlButtonElement, HtmlElement, HtmlInputElement, KeyboardEvent,
    MouseEvent, Storage, Window,
};

use state::{parse_count_input, parse_limit_input, CounterState, Screen};
use themes::THEMES;

const STORAGE_COUNT_KEY: &str = "simple_counter_count";
const STORAGE_THEME_KEY: &str = "simple_counter_theme";
const STORAGE_LIMIT_ENABLED_KEY: &str = "simple_counter_limit_enabled";
const STORAGE_LIMIT_AMOUNT_KEY: &str = "simple_counter_limit_amount";

const SIZE_CLASSES: &[&str] = &[
    "single-digit",
    "two-digits",
    "three-digits",
    "four-digits",
    "five-digits",
];

fn window() -> Window {
    web_sys::window().expect("global window should exist")
}

fn document() -> Document {
    window().document().expect("document should exist")
}

fn storage() -> Option<Storage> {
    window().local_storage().ok().flatten()
}

fn el(doc: &Document, id: &str) -> Element {
    doc.get_element_by_id(id)
        .unwrap_or_else(|| panic!("missing element #{id}"))
}

fn load_state() -> CounterState {
    let mut state = CounterState::default();
    if let Some(store) = storage() {
        if let Ok(Some(raw)) = store.get_item(STORAGE_COUNT_KEY) {
            if let Ok(val) = raw.parse::<i32>() {
                state.set_count(val);
            }
        }
        if let Ok(Some(raw)) = store.get_item(STORAGE_THEME_KEY) {
            state.set_theme(&raw);
        }
        if let Ok(Some(raw)) = store.get_item(STORAGE_LIMIT_ENABLED_KEY) {
            state.set_limit_enabled(raw == "true");
        }
        if let Ok(Some(raw)) = store.get_item(STORAGE_LIMIT_AMOUNT_KEY) {
            if let Ok(val) = raw.parse::<i32>() {
                state.set_limit_amount(val);
            }
        }
    }
    state
}

fn save_state(state: &CounterState) {
    if let Some(store) = storage() {
        let _ = store.set_item(STORAGE_COUNT_KEY, &state.count.to_string());
        let _ = store.set_item(STORAGE_THEME_KEY, &state.theme);
        let _ = store.set_item(
            STORAGE_LIMIT_ENABLED_KEY,
            if state.limit_enabled { "true" } else { "false" },
        );
        let _ = store.set_item(STORAGE_LIMIT_AMOUNT_KEY, &state.limit_amount.to_string());
    }
}

fn render(doc: &Document, state: &CounterState, sync_count_input: bool, sync_limit_input: bool) {
    let app = el(doc, "app");
    let _ = app.set_attribute("data-screen", state.screen.as_str());
    let _ = app.set_attribute("data-theme", &state.theme);
    let _ = app.set_attribute(
        "data-limit-enabled",
        if state.limit_enabled { "true" } else { "false" },
    );
    let _ = app.set_attribute("data-limit-amount", &state.limit_amount.to_string());

    if let Some(root) = doc.document_element() {
        if let Ok(html_root) = root.dyn_into::<HtmlElement>() {
            let _ = html_root
                .style()
                .set_property("--background-color", &state.theme);
        }
    }

    if let Ok(Some(meta)) = doc.query_selector("meta[name='theme-color']") {
        let _ = meta.set_attribute("content", &state.theme);
    }

    // Update main counter display & responsive digit-length class.
    let count_el = el(doc, "count");
    count_el.set_text_content(Some(&state.count.to_string()));
    let classes = count_el.class_list();
    for cls in SIZE_CLASSES {
        let _ = classes.remove_1(cls);
    }
    let _ = classes.add_1(state.count_size_class());

    // Update limit indicator at bottom of main screen.
    let spaces_container = el(doc, "spaces-container");
    let spaces_available = el(doc, "spaces-available");
    let spaces_notice = el(doc, "spaces-notice");
    let available = state.available_spaces();
    spaces_available.set_text_content(Some(&available.to_string()));

    if state.limit_enabled {
        let _ = spaces_container.set_attribute("aria-hidden", "false");
        let _ = spaces_container.class_list().add_1("visible");
    } else {
        let _ = spaces_container.set_attribute("aria-hidden", "true");
        let _ = spaces_container.class_list().remove_1("visible");
    }

    if state.is_limit_reached() {
        spaces_notice.set_text_content(Some("LIMIT REACHED"));
        let _ = spaces_notice.class_list().add_1("limit-reached");
    } else {
        spaces_notice.set_text_content(Some("AVAILABLE"));
        let _ = spaces_notice.class_list().remove_1("limit-reached");
    }

    // Update Settings inputs and Limit Tracking toggle.
    if sync_count_input {
        if let Ok(input) = el(doc, "set-count-input").dyn_into::<HtmlInputElement>() {
            input.set_value(&state.count.to_string());
        }
    }

    let limit_btn = el(doc, "limit-settings-button");
    let _ = limit_btn.set_attribute(
        "aria-checked",
        if state.limit_enabled { "true" } else { "false" },
    );

    let limit_container = el(doc, "set-limit-container");
    if state.limit_enabled {
        let _ = limit_container.class_list().add_1("open");
    } else {
        let _ = limit_container.class_list().remove_1("open");
    }

    if sync_limit_input {
        if let Ok(input) = el(doc, "set-limit-input").dyn_into::<HtmlInputElement>() {
            input.set_value(&state.limit_amount.to_string());
        }
    }

    // Highlight active theme swatch.
    if let Ok(nodes) = doc.query_selector_all("#theme-menu .theme-swatch") {
        for i in 0..nodes.length() {
            if let Some(node) = nodes.get(i) {
                if let Ok(btn) = node.dyn_into::<Element>() {
                    let is_active = btn
                        .get_attribute("data-theme")
                        .map(|t| t.eq_ignore_ascii_case(&state.theme))
                        .unwrap_or(false);
                    if is_active {
                        let _ = btn.class_list().add_1("active");
                        let _ = btn.set_attribute("aria-pressed", "true");
                    } else {
                        let _ = btn.class_list().remove_1("active");
                        let _ = btn.set_attribute("aria-pressed", "false");
                    }
                }
            }
        }
    }

    // Show/hide modal overlays using aria-hidden for accessibility.
    for (id, screen) in [
        ("info", Screen::Info),
        ("settings", Screen::Settings),
        ("reset", Screen::Reset),
    ] {
        let modal = el(doc, id);
        let active = state.screen == screen;
        let _ = modal.set_attribute("aria-hidden", if active { "false" } else { "true" });
    }
}

fn commit_and_render(
    doc: &Document,
    state: &Rc<RefCell<CounterState>>,
    sync_count_input: bool,
    sync_limit_input: bool,
) {
    let snapshot = state.borrow();
    save_state(&snapshot);
    render(doc, &snapshot, sync_count_input, sync_limit_input);
}

fn build_theme_menu(doc: &Document, state: &Rc<RefCell<CounterState>>) -> Result<(), JsValue> {
    let menu = el(doc, "theme-menu");
    menu.set_inner_html("");

    for theme in THEMES {
        let btn = doc.create_element("button")?.dyn_into::<HtmlButtonElement>()?;
        btn.set_type("button");
        btn.set_class_name("theme-swatch");
        btn.set_attribute("data-theme", theme.value)?;
        btn.set_attribute("aria-label", theme.label)?;
        btn.set_title(theme.label);
        btn.style().set_property("background-color", theme.value)?;

        let value = theme.value;
        let state_cb = Rc::clone(state);
        let doc_cb = doc.clone();
        let on_click = Closure::<dyn FnMut()>::new(move || {
            state_cb.borrow_mut().set_theme(value);
            commit_and_render(&doc_cb, &state_cb, false, false);
        });
        btn.add_event_listener_with_callback("click", on_click.as_ref().unchecked_ref())?;
        on_click.forget();

        menu.append_child(&btn)?;
    }

    Ok(())
}

fn on_click_id<F>(doc: &Document, id: &str, mut handler: F) -> Result<(), JsValue>
where
    F: FnMut() + 'static,
{
    let target = el(doc, id);
    let closure = Closure::<dyn FnMut()>::new(move || handler());
    target.add_event_listener_with_callback("click", closure.as_ref().unchecked_ref())?;
    closure.forget();
    Ok(())
}

fn pulse_button(doc: &Document, id: &str) {
    let btn = el(doc, id);
    let _ = btn.class_list().add_1("pressed");
    let btn_cb = btn.clone();
    let clear = Closure::once(move || {
        let _ = btn_cb.class_list().remove_1("pressed");
    });
    let _ = window().set_timeout_with_callback_and_timeout_and_arguments_0(
        clear.as_ref().unchecked_ref(),
        120,
    );
    clear.forget();
}

fn toggle_fullscreen(doc: &Document) {
    let active = doc.fullscreen_element().is_some();
    if active {
        doc.exit_fullscreen();
    } else if let Some(root) = doc.document_element() {
        let _ = root.request_fullscreen();
    }
}

fn update_fullscreen_button(doc: &Document) {
    let btn = el(doc, "fullscreen-button");
    if doc.fullscreen_element().is_some() {
        let _ = btn.set_attribute("data-fullscreen-active", "true");
        let _ = btn.set_attribute("aria-label", "Exit Fullscreen");
        let _ = btn.set_attribute("title", "Exit Fullscreen");
    } else {
        let _ = btn.remove_attribute("data-fullscreen-active");
        let _ = btn.set_attribute("aria-label", "Toggle Fullscreen");
        let _ = btn.set_attribute("title", "Toggle Fullscreen");
    }
}

fn is_input_event_target(event: &Event) -> bool {
    event
        .target()
        .map(|t| t.is_instance_of::<HtmlInputElement>())
        .unwrap_or(false)
}

#[wasm_bindgen(start)]
pub fn start() -> Result<(), JsValue> {
    let win = window();
    let doc = document();
    let state = Rc::new(RefCell::new(load_state()));

    build_theme_menu(&doc, &state)?;
    render(&doc, &state.borrow(), true, true);
    update_fullscreen_button(&doc);

    // Dismiss intro swipe screen cleanly on load.
    {
        let doc_cb = doc.clone();
        let hide_intro = Closure::once(move || {
            let intro = el(&doc_cb, "intro");
            let _ = intro.class_list().add_1("intro-done");
            let _ = intro.set_attribute("aria-hidden", "true");
        });
        let _ = win.set_timeout_with_callback_and_timeout_and_arguments_0(
            hide_intro.as_ref().unchecked_ref(),
            900,
        );
        hide_intro.forget();
    }

    // Increment / Decrement buttons.
    {
        let state_cb = Rc::clone(&state);
        let doc_cb = doc.clone();
        on_click_id(&doc, "add-button", move || {
            state_cb.borrow_mut().increment();
            commit_and_render(&doc_cb, &state_cb, true, false);
        })?;
    }
    {
        let state_cb = Rc::clone(&state);
        let doc_cb = doc.clone();
        on_click_id(&doc, "subtract-button", move || {
            state_cb.borrow_mut().decrement();
            commit_and_render(&doc_cb, &state_cb, true, false);
        })?;
    }

    // Top navigation buttons.
    {
        let state_cb = Rc::clone(&state);
        let doc_cb = doc.clone();
        on_click_id(&doc, "info-button", move || {
            state_cb.borrow_mut().set_screen(Screen::Info);
            render(&doc_cb, &state_cb.borrow(), false, false);
        })?;
    }
    {
        let state_cb = Rc::clone(&state);
        let doc_cb = doc.clone();
        on_click_id(&doc, "settings-button", move || {
            state_cb.borrow_mut().set_screen(Screen::Settings);
            render(&doc_cb, &state_cb.borrow(), true, true);
        })?;
    }
    {
        let state_cb = Rc::clone(&state);
        let doc_cb = doc.clone();
        on_click_id(&doc, "reset-button", move || {
            state_cb.borrow_mut().set_screen(Screen::Reset);
            render(&doc_cb, &state_cb.borrow(), false, false);
        })?;
    }
    {
        let doc_cb = doc.clone();
        on_click_id(&doc, "fullscreen-button", move || {
            toggle_fullscreen(&doc_cb);
        })?;
    }

    // Reset modal actions.
    {
        let state_cb = Rc::clone(&state);
        let doc_cb = doc.clone();
        on_click_id(&doc, "reset-confirm-button", move || {
            let mut st = state_cb.borrow_mut();
            st.reset_count();
            st.set_screen(Screen::Counter);
            drop(st);
            commit_and_render(&doc_cb, &state_cb, true, false);
        })?;
    }
    {
        let state_cb = Rc::clone(&state);
        let doc_cb = doc.clone();
        on_click_id(&doc, "reset-cancel-button", move || {
            state_cb.borrow_mut().set_screen(Screen::Counter);
            render(&doc_cb, &state_cb.borrow(), false, false);
        })?;
    }

    // Close buttons & backdrop close.
    {
        let state_cb = Rc::clone(&state);
        let doc_cb = doc.clone();
        on_click_id(&doc, "close-screen-background", move || {
            if state_cb.borrow().screen != Screen::Counter {
                state_cb.borrow_mut().set_screen(Screen::Counter);
                render(&doc_cb, &state_cb.borrow(), true, true);
            }
        })?;
    }
    if let Ok(buttons) = doc.query_selector_all(".close-button") {
        for i in 0..buttons.length() {
            if let Some(node) = buttons.get(i) {
                let state_cb = Rc::clone(&state);
                let doc_cb = doc.clone();
                let on_click = Closure::<dyn FnMut()>::new(move || {
                    state_cb.borrow_mut().set_screen(Screen::Counter);
                    render(&doc_cb, &state_cb.borrow(), true, true);
                });
                node.add_event_listener_with_callback("click", on_click.as_ref().unchecked_ref())?;
                on_click.forget();
            }
        }
    }

    // Clicking inside modal content shouldn't accidentally trigger backdrop close.
    if let Ok(panels) = doc.query_selector_all(".modal-content") {
        for i in 0..panels.length() {
            if let Some(node) = panels.get(i) {
                let stop = Closure::<dyn FnMut(MouseEvent)>::new(|ev: MouseEvent| {
                    ev.stop_propagation();
                });
                node.add_event_listener_with_callback("click", stop.as_ref().unchecked_ref())?;
                stop.forget();
            }
        }
    }

    // Settings: Set count live input & Enter commit.
    {
        let input = el(&doc, "set-count-input").dyn_into::<HtmlInputElement>()?;
        let input_cb = input.clone();
        let state_cb = Rc::clone(&state);
        let doc_cb = doc.clone();
        let on_input = Closure::<dyn FnMut()>::new(move || {
            let raw = input_cb.value();
            if let Some(val) = parse_count_input(&raw) {
                state_cb.borrow_mut().set_count(val);
                commit_and_render(&doc_cb, &state_cb, false, false);
                let clamped = val.to_string();
                if raw.trim() != clamped && raw.trim() != format!("-{val}") {
                    input_cb.set_value(&clamped);
                }
            }
        });
        input.add_event_listener_with_callback("input", on_input.as_ref().unchecked_ref())?;
        on_input.forget();

        let input_key = input.clone();
        let state_key = Rc::clone(&state);
        let doc_key = doc.clone();
        let on_keydown = Closure::<dyn FnMut(KeyboardEvent)>::new(move |ev: KeyboardEvent| {
            if ev.key() == "Enter" {
                ev.prevent_default();
                let parsed = parse_count_input(&input_key.value()).unwrap_or(0);
                let mut st = state_key.borrow_mut();
                st.set_count(parsed);
                st.set_screen(Screen::Counter);
                drop(st);
                commit_and_render(&doc_key, &state_key, true, false);
            }
        });
        input.add_event_listener_with_callback("keydown", on_keydown.as_ref().unchecked_ref())?;
        on_keydown.forget();
    }

    // Settings: Limit Tracking switch.
    {
        let state_cb = Rc::clone(&state);
        let doc_cb = doc.clone();
        on_click_id(&doc, "limit-settings-button", move || {
            let next = !state_cb.borrow().limit_enabled;
            state_cb.borrow_mut().set_limit_enabled(next);
            commit_and_render(&doc_cb, &state_cb, false, true);
        })?;
    }

    // Settings: Limit Amount input & Enter commit.
    {
        let input = el(&doc, "set-limit-input").dyn_into::<HtmlInputElement>()?;
        let input_cb = input.clone();
        let state_cb = Rc::clone(&state);
        let doc_cb = doc.clone();
        let on_change = Closure::<dyn FnMut()>::new(move || {
            if let Some(val) = parse_limit_input(&input_cb.value()) {
                state_cb.borrow_mut().set_limit_amount(val);
                commit_and_render(&doc_cb, &state_cb, false, true);
            }
        });
        input.add_event_listener_with_callback("change", on_change.as_ref().unchecked_ref())?;
        on_change.forget();

        let input_key = input.clone();
        let state_key = Rc::clone(&state);
        let doc_key = doc.clone();
        let on_keydown = Closure::<dyn FnMut(KeyboardEvent)>::new(move |ev: KeyboardEvent| {
            if ev.key() == "Enter" {
                ev.prevent_default();
                let mut st = state_key.borrow_mut();
                if let Some(val) = parse_limit_input(&input_key.value()) {
                    st.set_limit_amount(val);
                }
                st.set_screen(Screen::Counter);
                drop(st);
                commit_and_render(&doc_key, &state_key, false, true);
            }
        });
        input.add_event_listener_with_callback("keydown", on_keydown.as_ref().unchecked_ref())?;
        on_keydown.forget();
    }

    // Global keyboard shortcuts matching simplecounter.app.
    {
        let state_cb = Rc::clone(&state);
        let doc_cb = doc.clone();
        let on_keydown = Closure::<dyn FnMut(KeyboardEvent)>::new(move |ev: KeyboardEvent| {
            if is_input_event_target(ev.as_ref()) {
                return;
            }
            if state_cb.borrow().screen != Screen::Counter {
                return;
            }
            if ev.meta_key() || ev.ctrl_key() || ev.alt_key() {
                return;
            }

            match ev.key().as_str() {
                "ArrowUp" | "ArrowRight" | "+" | "=" => {
                    ev.prevent_default();
                    state_cb.borrow_mut().increment();
                    pulse_button(&doc_cb, "add-button");
                    commit_and_render(&doc_cb, &state_cb, true, false);
                }
                "ArrowDown" | "ArrowLeft" | "-" => {
                    ev.prevent_default();
                    state_cb.borrow_mut().decrement();
                    pulse_button(&doc_cb, "subtract-button");
                    commit_and_render(&doc_cb, &state_cb, true, false);
                }
                _ => {}
            }
        });
        win.add_event_listener_with_callback("keydown", on_keydown.as_ref().unchecked_ref())?;
        on_keydown.forget();
    }

    // Keep fullscreen button icon synced with browser fullscreen state.
    {
        let doc_cb = doc.clone();
        let on_fs = Closure::<dyn FnMut()>::new(move || {
            update_fullscreen_button(&doc_cb);
        });
        doc.add_event_listener_with_callback("fullscreenchange", on_fs.as_ref().unchecked_ref())?;
        on_fs.forget();
    }

    Ok(())
}
