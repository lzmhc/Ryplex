mod event;
mod api;
mod app;
mod ui;

use crate::{event::AgentEvent};
use app::App;
use crossterm::{
    cursor, event::{self as ct_event, DisableMouseCapture, EnableMouseCapture, Event, KeyCode, KeyModifiers, MouseEventKind}, execute, terminal::{EnterAlternateScreen, LeaveAlternateScreen, disable_raw_mode, enable_raw_mode},
};
use ratatui::{Terminal, backend::CrosstermBackend};
use ratatui_image::picker::Picker;
use std::{io, sync::mpsc, time::Duration};
fn main() {
    if let Err(err) = run() {
        let _ = disable_raw_mode();
        let _ = execute!(io::stdout(), LeaveAlternateScreen);
        eprintln!("{err:#}");
        std::process::exit(1);
    }
}

fn run() -> color_eyre::eyre::Result<()> {
    color_eyre::install()?;

    let image_path = "./image.png";
    let sidebar_source = match image::open(image_path) {
        Ok(image) => Some(image),
        Err(err) => {
            eprintln!("Could not load sidebar image {image_path}: {err}");
            None
        }
    };

    enable_raw_mode()?;

    let mut stdout = io::stdout();

    execute!(stdout, EnterAlternateScreen)?;
    execute!(stdout, EnableMouseCapture)?;
    execute!(stdout, cursor::SetCursorStyle::BlinkingBlock)?;
    let mut sidebar_image = sidebar_source.map(|image| {
        let picker = Picker::from_query_stdio().unwrap_or_else(|_| Picker::halfblocks());
        picker.new_resize_protocol(image)
    });

    let backend = CrosstermBackend::new(stdout);

    let mut terminal = Terminal::new(backend)?;

    let mut app = App::new();

    let mut exit = false;

    {
        let rt = tokio::runtime::Runtime::new()?;
        match rt.block_on(api::fetch_status()) {
            Ok(status) => {
                app.status = Some(status);
            }
            Err(e) => {
                eprintln!("Failed to fetch status: {e}");
            }
        }
        match rt.block_on(api::fetch_sessions()) {
            Ok(sessions) => {
                app.update_sessions(sessions);
                app.toggle_session();
            }
            Err(e) => {
                eprintln!("Failed to fetch sessions: {e}");
            }
        }
    }

    let (tx, rx) = mpsc::channel::<AgentEvent>();
    loop {
        while let Ok(event) = rx.try_recv() {
            app.scroll_bottom_pending = true;
            if let AgentEvent::User { content } = &event {
                app.user_input.push(content.clone());
            }
            app.cur_user_input = (app.user_input.len() as u8).saturating_add(1);
            app.handle_agent_event(event);
        }
        // let draw_start = std::time::Instant::now();
        terminal.draw(|f| {
            ui::draw(f, &mut app, sidebar_image.as_mut());
        })?;
        // let draw_time = draw_start.elapsed();
        // eprintln!("draw: {:.2} ms", draw_time.as_secs_f64() * 1000.0);
        if ct_event::poll(Duration::from_millis(60))? {
            for _ in 0..12{
                if !ct_event::poll(Duration::ZERO)? {
                    break;
                }
                let event = ct_event::read()?;
                match event {
                    Event::Key(key) => {
                        match key.code {
                                KeyCode::Char('c') if key.modifiers.contains(KeyModifiers::CONTROL) => {
                                    exit = true;
                                }
                                KeyCode::Char('l') if key.modifiers.contains(KeyModifiers::CONTROL) => {
                                    if !app.show_session_popup {
                                        let rt = tokio::runtime::Runtime::new()?;
                                        match rt.block_on(api::fetch_sessions()) {
                                            Ok(sessions) => {
                                                app.update_sessions(sessions);
                                                app.toggle_session();
                                            }
                                            Err(e) => {
                                                eprintln!("Failed to fetch sessions: {e}");
                                            }
                                        }
                                    }
                                }
                                KeyCode::End if key.modifiers.contains(KeyModifiers::CONTROL) => {
                                    app.scroll = app.max_scroll
                                }
                                KeyCode::Up if app.show_session_popup => {
                                    app.session_list_prev();
                                }
                                KeyCode::Down if app.show_session_popup => {
                                    app.session_list_next();
                                }
                                KeyCode::Enter if app.show_session_popup => {
                                    let tx = tx.clone();
                                    if let Some(session_id) = app.select_current_session() {
                                        if session_id.is_empty() {
                                            let rt = tokio::runtime::Runtime::new().unwrap();
                                            match rt.block_on(api::start_new_session()) {
                                                Ok(session_id) => {
                                                    app.current_session_id = session_id;
                                                }
                                                Err(e) => {
                                                    eprintln!("Failed to fetch session_id: {e}");
                                                }
                                            }
                                        }else {
                                            let session_id_clone = session_id.clone();
                                            app.user_input.clear();
                                            std::thread::spawn(move || {
                                                let rt = tokio::runtime::Runtime::new().unwrap();
                                                rt.block_on(async {
                                                    match api::fetch_session_history(session_id_clone).await {
                                                        Ok(history) => {
                                                            for event in history {
                                                                let _ = tx.send(event);
                                                            }
                                                        }
                                                        Err(e) => {
                                                            eprintln!("Failed to fetch session history: {e}");
                                                        }
                                                    }
                                                });
                                            });
                                        }
                                    }
                                }

                                KeyCode::Esc if app.show_session_popup => {
                                    app.close_session_popup();
                                }

                                KeyCode::Char(c) => {
                                    app.insert_char(c);
                                }

                                KeyCode::Backspace => {
                                    app.backspace();
                                }

                                KeyCode::Enter => {
                                    let prompt: String = app.input.clone().into_iter().collect();
                                    let session_id = app.current_session_id.clone();
                                    if prompt.is_empty() {
                                        continue;
                                    }
                                    app.user_input.push(prompt.clone());
                                    app.blocks.push(AgentEvent::User { content: prompt.clone() });
                                    app.scroll_bottom_pending = true;
                                    app.reset_cursor();
                                    let tx = tx.clone();
                                    std::thread::spawn(move || {
                                        let rt: tokio::runtime::Runtime = tokio::runtime::Runtime::new().unwrap();
                                        rt.block_on(async {
                                            match api::chat(prompt, session_id, tx).await{
                                                Ok(_) => {}
                                                Err(e) => {
                                                    eprintln!("{e}");
                                                }
                                            }
                                        });
                                    });
                                    app.clear();
                                }
                                KeyCode::Home if !app.show_session_popup => {
                                    app.scroll = 0;
                                }
                                KeyCode::PageUp => {
                                    app.scroll = app.scroll.saturating_sub(app.chat_height-2);
                                }
                                KeyCode::PageDown => {
                                    app.scroll = app.scroll.saturating_add(app.chat_height-2);
                                }
                                KeyCode::Up => {
                                    app.reset_cursor();
                                    app.cur_user_input = app.cur_user_input.saturating_sub(1);
                                    match app.user_input.get(app.cur_user_input as usize){
                                        Some(input) => app.input = input.chars().collect(),
                                        None => {}
                                    }
                                }
                                KeyCode::Down => {
                                    app.reset_cursor();
                                    app.cur_user_input = app.cur_user_input.saturating_add(1).min(app.user_input.len().saturating_add(1) as u8);
                                    match app.user_input.get(app.cur_user_input as usize){
                                        Some(input) => app.input = input.chars().collect(),
                                        None => app.input = Vec::new()
                                    }
                                }
                                KeyCode::Left => {
                                    app.move_cursor_left();
                                }
                                KeyCode::Right => {
                                    app.move_cursor_right();
                                }
                                KeyCode::Esc => {
                                    app.reset_cursor();
                                    app.clear();
                                }

                                _ => {}
                        }
                    }
                    Event::Mouse(mouse) => {
                        match mouse.kind{
                            MouseEventKind::Down(_) => {
                                app.follow_buttom(mouse.row, mouse.column);
                            }
                            MouseEventKind::Up(_) => {}
                            MouseEventKind::Moved => {
                                app.focus_buttom(mouse.row, mouse.column);
                            }
                            MouseEventKind::ScrollUp => {
                                app.scroll = app.scroll.saturating_sub(1);
                            }
                            MouseEventKind::ScrollDown => {
                                app.scroll = app.scroll.saturating_add(1);
                            }
                            _ => {}
                        }
                    }
                    _ => {}
                }
            }
        }
        if exit{
            break;
        }
    }

    disable_raw_mode()?;

    execute!(terminal.backend_mut(), LeaveAlternateScreen)?;
    execute!(std::io::stdout(), DisableMouseCapture)?;
    terminal.show_cursor()?;

    Ok(())
}
