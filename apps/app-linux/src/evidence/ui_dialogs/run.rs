#![allow(unused_imports, unused_macros)]
use super::*;

/// The whole bounded timeline.
pub(crate) fn run(app: tauri::AppHandle, webview: tauri::Webview, timeline: Timeline) {
    let start = Instant::now();
    let evidence = Arc::new(Mutex::new(Evidence::default()));

    // ---- at: main window handle + Ctrl+1 through the app's global handler ----
    let second = timeline.properties_key();
    {
        let app = app.clone();
        let webview = webview.clone();
        let evidence = evidence.clone();
        schedule_step(&start, second, move || {
            steps::properties_key(&app, &webview, &evidence, second)
        });
    }

    // ---- at+2: read the palette back from the DOM ----
    let second = timeline.properties_read();
    {
        let webview = webview.clone();
        let evidence = evidence.clone();
        schedule_step(&start, second, move || {
            steps::properties_read(&webview, &evidence, second)
        });
    }

    // ---- at+5: one synthetic canvas click on the fixture's LINE at x = 1 ----
    let second = timeline.select_click();
    {
        let app = app.clone();
        let webview = webview.clone();
        let evidence = evidence.clone();
        schedule_step(&start, second, move || {
            steps::select_click(&app, &webview, &evidence, second)
        });
    }

    // ---- at+7: the real cad_status.selection ----
    let second = timeline.select_read();
    {
        let app = app.clone();
        let webview = webview.clone();
        let evidence = evidence.clone();
        schedule_step(&start, second, move || {
            steps::select_read(&app, &webview, &evidence, second)
        });
    }

    // ---- at+12: type DIST + Enter into the real command field ----
    let second = timeline.command_dist();
    {
        let webview = webview.clone();
        let evidence = evidence.clone();
        schedule_step(&start, second, move || {
            steps::type_command(&webview, &evidence, second, "DIST", L_COMMAND_DIST)
        });
    }

    // ---- at+15 / at+17: the two measurement picks ----
    for (index, (world_x, world_y, pointer_label, step)) in steps::PICKS.into_iter().enumerate() {
        let second = if index == 0 {
            timeline.pick_a()
        } else {
            timeline.pick_b()
        };
        let webview = webview.clone();
        schedule_step(&start, second, move || {
            steps::pick(&webview, second, (world_x, world_y), pointer_label, step)
        });
    }

    // ---- at+20: the real cad_status.commandLog ----
    let second = timeline.command_log_read();
    {
        let app = app.clone();
        let evidence = evidence.clone();
        schedule_step(&start, second, move || {
            steps::command_log(&app, &evidence, second)
        });
    }

    // ---- at+24: type OPTIONS + Enter; the chrome intercepts it ----
    let second = timeline.options();
    {
        let webview = webview.clone();
        let evidence = evidence.clone();
        schedule_step(&start, second, move || {
            steps::type_options(&webview, &evidence, second)
        });
    }

    // ---- at+27 (+ one retry at at+30): the in-DOM popup overlay identity ----
    let second = timeline.popup_handle();
    {
        let app = app.clone();
        let evidence = evidence.clone();
        schedule_step(&start, second, move || {
            steps::popup_handle(&app, &evidence, second, false)
        });
    }
    let second = timeline.popup_handle_retry();
    {
        let app = app.clone();
        let evidence = evidence.clone();
        schedule_step(&start, second, move || {
            steps::popup_handle(&app, &evidence, second, true)
        });
    }

    // ---- at+24+hold: the same host close path cad_close_popup runs ----
    let second = timeline.close();
    {
        let app = app.clone();
        let evidence = evidence.clone();
        schedule_step(&start, second, move || {
            steps::close(&app, &evidence, second)
        });
    }

    // ---- close+2: the real cad_status.popup must be back to null ----
    let second = timeline.close_read();
    {
        let app = app.clone();
        let evidence = evidence.clone();
        schedule_step(&start, second, move || {
            steps::popup_after_close(&app, &evidence, second)
        });
    }

    // ---- close+4: one summary line ----
    let second = timeline.summary();
    let evidence = evidence.clone();
    let hold = timeline.hold();
    schedule_step(&start, second, move || {
        steps::summary(&evidence, second, hold)
    });
}
