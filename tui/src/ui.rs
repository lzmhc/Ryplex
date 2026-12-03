use std::format;
use crate::event::AgentEvent;
use crate::{app::App};
use ratatui::layout::Alignment;
use ratatui::style::{Stylize};
use ratatui::{layout::Rect, widgets::ListItem};
use ratatui::widgets::{Clear, HighlightSpacing, List, ScrollbarState, Wrap};
use ratatui_image::{StatefulImage, protocol::StatefulProtocol};
use ratatui::{
    Frame,
    layout::{Constraint, Direction, Layout},
    style::{Color, Modifier, Style},
    text::{Line, Span, Text},
    widgets::{Block, Borders, Paragraph, Scrollbar, ScrollbarOrientation},
};
use unicode_width::{UnicodeWidthStr};

pub fn draw(frame: &mut Frame, app: &mut App, sidebar_image: Option<&mut StatefulProtocol>) {

    let layout = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([
            Constraint::Max(20),
            Constraint::Fill(1)
        ]).split(frame.area());

    let left_area = layout[0];
    let center_area = Layout::vertical([Constraint::Fill(1), Constraint::Length(app.input_line_count)])
            .flex(ratatui::layout::Flex::Center)
            .split(layout[1]);

    draw_left(frame, left_area, app, sidebar_image);

    draw_chat(frame, center_area[0], app);

    draw_input(frame, center_area[1], app);

    app.bottom_line = frame.area().height - center_area[1].height;

    if app.show_session_popup {
        draw_session_popup(frame, frame.area(), app)
    }
}

fn draw_left(
    frame: &mut Frame,
    area: Rect,
    app: &App,
    sidebar_image: Option<&mut StatefulProtocol>,
) {
    let rows = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(1),
            Constraint::Length(1),
            Constraint::Length(2),
            Constraint::Length(1),
            Constraint::Length(1),
            Constraint::Length(1),
            Constraint::Length(1),
            Constraint::Length(2),
            Constraint::Length(2),
            Constraint::Fill(1),
            Constraint::Length(12)
        ]).split(area);
    let os = if let Some(status) = &app.status {
        format!("{}", status.name)
    } else {
        "Loading...".to_string()
    };
    let model = if let Some(status) = &app.status {
        format!("{}", status.model)
    } else {
        "Loading...".to_string()
    };
    let reason = if let Some(status) = &app.status {
        format!("{}", status.model_reasoning_effort)
    } else {
        "Loading...".to_string()
    };
    let left_os = Paragraph::new(os)
        .style(
            Style::default()
            .fg(Color::LightGreen)
        );
    let left_model = Paragraph::new(model)
    .style(
        Style::default()
        .fg(Color::LightGreen)
    );
    let left_reason = Paragraph::new(reason)
    .style(
        Style::default()
        .fg(Color::LightGreen)
    ).block(Block::default().borders(Borders::BOTTOM));
    let help_up = Paragraph::new("↑:Page Up")
        .style(Style::default().fg(Color::DarkGray));
    let help_down = Paragraph::new("↓:Page Down")
        .style(Style::default().fg(Color::DarkGray));
    let help_l = Paragraph::new("Session:Ctrl_l")
        .style(Style::default().fg(Color::DarkGray));
    let help_c = Paragraph::new("Exit:Ctrl_c")
        .style(Style::default().fg(Color::DarkGray));
    let help_end  = Paragraph::new("Latest:Ctrl_end")
        .style(Style::default().fg(Color::DarkGray))
        .block(Block::default().borders(Borders::BOTTOM));
    let max_scroll = app.max_scroll;
    let scroll = app.scroll;
    let scroll_line = Paragraph::new(format!("总:{max_scroll} 行:{scroll}"))
        .style(Style::default().fg(Color::LightMagenta))
        .block(Block::bordered().borders(Borders::BOTTOM));
    frame.render_widget(left_os, rows[0]);
    frame.render_widget(left_model, rows[1]);
    frame.render_widget(left_reason, rows[2]);
    frame.render_widget(help_up, rows[3]);
    frame.render_widget(help_down, rows[4]);
    frame.render_widget(help_l, rows[5]);
    frame.render_widget(help_c, rows[6]);
    frame.render_widget(help_end, rows[7]);
    frame.render_widget(scroll_line, rows[8]);
    if let Some(image) = sidebar_image {
        frame.render_stateful_widget(StatefulImage::new(), rows[10], image);
    }
}

fn draw_chat(frame: &mut Frame, area: Rect, app: &mut App) {

    let layout = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([
            Constraint::Fill(1),
            Constraint::Length(2)
        ]).split(area);

    let mut text = Text::default();
    let mut delta = true;
    for block in &app.blocks {
        match block {
            AgentEvent::User{content} => {
                text.lines.push(Line::default());
                text.lines.push(
                    Line::from(Span::styled(format!("➪ {content}"), Style::default().fg(Color::White)))
                );
                text.lines.push(Line::default());
                delta = true;
                true
            }

            AgentEvent::Content{ content } => {
                for c in content.split("\n"){
                    text.lines.push(Line::from(
                        Span::styled(format!("{c}"), Style::default().fg(Color::Cyan))
                    ));
                }
                true
            }

            AgentEvent::ContentDeltaEvent{ content } => {
                if delta{
                    text.lines.push(Line::default());
                    delta = false;
                }
                
                text.push_span(Span::from(Span::styled(format!("{content}"),Style::default().fg(Color::Cyan))));
                if content.ends_with("\n"){
                    text.lines.push(Line::default());
                }
                true
            }

            AgentEvent::ToolCallEvent{ call_id, name, args } => {
                text.lines.push(Line::from(vec![
                    Span::styled(format!("🛠 {name}({args})"), Style::default().fg(Color::Yellow))
                ]));
                delta = true;
                true
            }

            AgentEvent::ToolDeltaEvent { call_id, content } => {
                text.lines.push(Line::from(vec![
                    Span::styled(format!("{content}"), Style::default().fg(Color::Green))
                ]));
                delta = true;
                true
            }

            AgentEvent::ToolResultEvent{ call_id, content } => {
                text.lines.push(Line::from(vec![
                    Span::styled(format!("⚡ {content}"), Style::default().fg(Color::Green))
                ]));
                delta = true;
                true
            }

            AgentEvent::Error{content} => {
                text.lines.push(Line::from(vec![
                    Span::styled(format!("❌{content}"), Style::default().fg(Color::Red))
                ]));
                delta = true;
                true
            }

            AgentEvent::Token { completion_tokens, prompt_tokens, total_tokens } => {
                let s = format!("(⇑{}⇓{}➣{})", completion_tokens, prompt_tokens, total_tokens);
                text.push_span(Span::from(
                    Span::styled(s, Style::default().fg(Color::DarkGray))
                ));
                delta = true;
                true
            }

            AgentEvent::Stop{} => {
                true
            }

            _ => {
                false
            }
        };
    }
    let chat = Paragraph::new(text).wrap(Wrap { trim: false });
    app.chat_height = layout[0].height;
    app.max_scroll = chat.line_count(layout[0].width) as u16;
    let max_offset = app.max_scroll.saturating_sub(app.chat_height);
    if app.scroll_bottom_pending {
        app.scroll = max_offset;
        app.scroll_bottom_pending = false;
    }else{
        app.scroll = app.scroll.min(max_offset);
    }
    app.scrollbar = ScrollbarState::new(app.max_scroll.saturating_sub(app.chat_height).into())
        .position(usize::from(app.scroll));
    let scrollbar = Scrollbar::new(ScrollbarOrientation::VerticalRight);
    
    frame.render_widget(chat.scroll((app.scroll, 0)), layout[0]);
    frame.render_stateful_widget(scrollbar, layout[1], &mut app.scrollbar);
}

fn draw_input(frame: &mut Frame, area: Rect, app: & mut App) {
    let layout = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(1),
            Constraint::Fill(1)
        ]).split(area);
    
    let bottom = Paragraph::new("▾ Jump to latest message")
            .style(app.bottom_style)
            .alignment(Alignment::Center);

    let block = Block::default()
        .style(Style::default()
            .bg(Color::DarkGray)
            .fg(Color::Green)
        );
    let input_text: String = app.input.clone().into_iter().collect();
    let input = Paragraph::new(input_text)
        .wrap(Wrap { trim: true })
        .block(block.clone());
    let inner_area = block.inner(area);
    let w = inner_area.width; 
    let characters : String= app.input.clone()[0..app.character_index].into_iter().collect();
    let x_size = characters.width() as u16;
    let cursor_x = inner_area.x + x_size % w;
    let cursor_y = inner_area.y + 1 + x_size / w;
    if app.scroll < app.max_scroll.saturating_sub(app.chat_height){
        frame.render_widget(bottom, layout[0]);
    }
    app.input_line_count = (x_size / w + 2).max(3);
    frame.render_widget(input, layout[1]);
    frame.set_cursor_position((cursor_x, cursor_y));
}

fn draw_session_popup(frame: &mut Frame, _area: Rect, app: &mut App) {
    let area = frame.area();
    let popup_area = area.centered(
        Constraint::Percentage(60), 
        Constraint::Percentage(50)
    );
    
    let items: Vec<ListItem> = app
        .sessions
        .iter()
        .map(|s| {                                                                                                                                       
            ListItem::new(Line::from(format!("{}", &s.session_id)))    
        })
        .collect();
    let list = List::new(items)                                                                                                                                   
           .block(                                                                                                                                                   
               Block::default()                                                                                                                                     
                   .title(" Sessions List ")
                   .bg(Color::DarkGray)
                   .fg(Color::White)
           )                                                                                                                                                         
           .highlight_style(Style::default().bg(Color::Gray).add_modifier(Modifier::BOLD))                                                                       
           .highlight_symbol(" ▸ ")                                                                                                                                  
           .highlight_spacing(HighlightSpacing::Always);                                                                                                             
    frame.render_widget(Clear, popup_area);
    frame.render_stateful_widget(list, popup_area, &mut app.session_list_state);
}
