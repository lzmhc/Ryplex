use ratatui::{style::{Color, Style}, widgets::{Block, ListState, ScrollbarState}};

use crate::{api::{AppStatus, SessionInfo}, event::{AgentEvent}};

pub struct App {
    pub current_session_id: String,

    pub input: Vec<char>, //input char list
    pub character_index: usize, // current cursor index
    pub cur_user_input: u8, // current input string
    pub user_input: Vec<String>, //user input list (String)
    pub input_line_count: u16, //input_area line count

    pub blocks: Vec<AgentEvent>,

    pub max_scroll: u16, //text max line count
    pub scroll: u16, //current line count
    pub chat_height: u16,//chat area height
    pub chat_width: u16,
    pub bottom_line: u16,//bottom area line 
    pub bottom_style: Style,//bottom area style
    pub scroll_bottom_pending: bool, //auto bottom

    pub scrollbar: ScrollbarState,

    pub status: Option<AppStatus>,

    pub show_session_popup: bool,                                              
    
    pub sessions: Vec<SessionInfo>,                                            
    
    pub session_list_state: ListState,

    pub completion_tokens: u64,
    pub prompt_tokens: u64,
    pub total_tokens: u64,
}

impl App {
    pub fn new() -> Self {
        Self {
            current_session_id: String::new(),
            input: Vec::new(),
            character_index: 0,
            cur_user_input: 0,
            user_input: Vec::new(),
            input_line_count: 0,
            blocks: Vec::new(),
            max_scroll: 0,
            scroll: 0,
            chat_height: 0,
            chat_width: 0,
            bottom_line: 65535,
            bottom_style: Style::default().fg(Color::DarkGray),
            scroll_bottom_pending: false,
            scrollbar: ScrollbarState::default(),
            status: None,
            show_session_popup: false,
            sessions: Vec::new(),
            session_list_state: ListState::default(),

            completion_tokens: 0,
            prompt_tokens: 0,
            total_tokens: 0
        }
    }

    pub fn insert_char(&mut self, c: char) {
        self.input.insert(self.character_index, c);
        self.move_cursor_right();
    }

    pub fn backspace(&mut self) {
        let is_not_cursor_leftmost = self.character_index > 0;
        if is_not_cursor_leftmost {
            self.input.remove(self.character_index-1);
            self.move_cursor_left();
        }
    }

    pub fn clear(&mut self) {
        self.input.clear();
    }

    pub fn handle_agent_event(&mut self, event: AgentEvent) {
         self.blocks.push(event)
    }

    pub fn toggle_session(&mut self) {
        self.show_session_popup = !self.show_session_popup;
        if !self.show_session_popup {
            self.session_list_state.select(None);
        }
    }

    pub fn session_list_next(&mut self) {
        if self.sessions.is_empty() { return; }
        let i = match self.session_list_state.selected() {
            Some(i) => (i+1)%self.sessions.len(),
            None => 0,
        };
        self.session_list_state.select(Some(i));
    }

    pub fn session_list_prev(&mut self) {
        if self.sessions.is_empty() { return; }
        let i = match self.session_list_state.selected() {
            Some(i) => {
                if i==0 { self.sessions.len() - 1 } else { i - 1 }
            }
            None => 0,
        };
        self.session_list_state.select(Some(i));
    }

    pub fn select_current_session(&mut self) -> Option<String> {
        if let Some(i) = self.session_list_state.selected() {
            if i == 0{
                self.current_session_id = String::new();
                self.blocks.clear();
                self.scroll = 0;
                self.show_session_popup = false;
                return Some(String::new());
            }
            if let Some(session) = self.sessions.get(i) {
                let session_id = session.session_id.clone();
                self.current_session_id = session_id.clone();
                self.blocks.clear();
                self.scroll = 0;
                self.show_session_popup = false;
                return Some(session_id);
            }
        }
        None
    }

    pub fn close_session_popup(&mut self) {
        self.show_session_popup = false;
        self.session_list_state.select(None);
    }

    pub fn update_sessions(&mut self, mut sessions: Vec<SessionInfo>) {
        self.sessions.clear();
        self.sessions.push(SessionInfo { session_id: "new".to_string() });
        self.sessions.append(&mut sessions);
        if !self.sessions.is_empty() {
            self.session_list_state.select(Some(0));
        } else {
            self.session_list_state.select(None);
        }
    }

    pub fn follow_buttom(&mut self, row: u16, column: u16){
        if self.bottom_line == row && column > 20{
            self.scroll = self.max_scroll;
        }
    }

    pub fn focus_buttom(&mut self, row: u16, column: u16){
        if self.bottom_line == row && column > 20{
            self.bottom_style = Style::default()
                .fg(Color::White);
        }else {
            self.bottom_style = Style::default()
                .fg(Color::DarkGray);
        }
    }

    pub const fn reset_cursor(&mut self) {
        self.character_index = 0;
    }

    pub fn move_cursor_left(&mut self){
        self.character_index = self.character_index.saturating_sub(1).max(0);
    }

    pub fn move_cursor_right(&mut self){
        self.character_index = self.character_index.saturating_add(1).min(self.input.len());

    }
}
