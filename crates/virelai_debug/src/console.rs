const MAX_OUTPUT_LINES: usize = 100;

/// Text-based debug console with input buffer, output log, history, and tab completion.
pub struct DebugConsole {
    open: bool,
    input_buffer: String,
    output_lines: Vec<String>,
    command_history: Vec<String>,
    history_index: Option<usize>, // None = not browsing history
    cursor_visible: bool,
    cursor_timer: f32,
    completions: Vec<String>,
    completion_index: usize,
    completion_prefix: Option<String>, // original prefix captured on first Tab press
}

impl DebugConsole {
    pub fn new() -> Self {
        Self {
            open: false,
            input_buffer: String::new(),
            output_lines: Vec::new(),
            command_history: Vec::new(),
            history_index: None,
            cursor_visible: true,
            cursor_timer: 0.0,
            completions: Vec::new(),
            completion_index: 0,
            completion_prefix: None,
        }
    }

    pub fn is_open(&self) -> bool {
        self.open
    }

    pub fn set_open(&mut self, open: bool) {
        self.open = open;
    }

    pub fn input_buffer(&self) -> &str {
        &self.input_buffer
    }

    pub fn output_lines(&self) -> &[String] {
        &self.output_lines
    }

    pub fn history_len(&self) -> usize {
        self.command_history.len()
    }

    pub fn push_char(&mut self, ch: char) {
        self.input_buffer.push(ch);
        self.completions.clear();
        self.completion_prefix = None; // Reset tab completion state on new input
    }

    pub fn backspace(&mut self) {
        self.input_buffer.pop();
        self.completions.clear();
        self.completion_prefix = None;
    }

    /// Take the current input, push it to history, clear input buffer.
    /// Returns the taken input string for command execution.
    pub fn take_input(&mut self) -> String {
        let input = std::mem::take(&mut self.input_buffer);
        if !input.trim().is_empty() {
            self.command_history.push(input.clone());
        }
        self.history_index = None;
        self.completions.clear();
        self.completion_prefix = None;
        input
    }

    pub fn history_up(&mut self) {
        if self.command_history.is_empty() {
            return;
        }
        let new_idx = match self.history_index {
            None => self.command_history.len() - 1,
            Some(0) => 0,
            Some(i) => i - 1,
        };
        self.history_index = Some(new_idx);
        self.input_buffer = self.command_history[new_idx].clone();
    }

    pub fn history_down(&mut self) {
        match self.history_index {
            None => {}
            Some(i) => {
                if i + 1 >= self.command_history.len() {
                    self.history_index = None;
                    self.input_buffer.clear();
                } else {
                    self.history_index = Some(i + 1);
                    self.input_buffer = self.command_history[i + 1].clone();
                }
            }
        }
    }

    pub fn tab_complete(&mut self, candidates: &[String]) {
        // On first Tab press, capture the original prefix before any replacement.
        // On subsequent Tab presses, reuse the stored prefix so cycling works
        // correctly (the completed text in input_buffer would be a wrong prefix).
        let prefix = match &self.completion_prefix {
            Some(p) => p.clone(),
            None => {
                let p = self.input_buffer.trim().to_string();
                self.completion_prefix = Some(p.clone());
                p
            }
        };

        let matches: Vec<&String> = candidates
            .iter()
            .filter(|c| c.starts_with(&prefix) && c.as_str() != prefix)
            .collect();
        if matches.is_empty() {
            return;
        }

        if self.completions.is_empty()
            || self.completions
                != matches
                    .iter()
                    .map(|s| s.to_string())
                    .collect::<Vec<_>>()
        {
            self.completions = matches.iter().map(|s| s.to_string()).collect();
            self.completion_index = 0;
        } else {
            self.completion_index = (self.completion_index + 1) % self.completions.len();
        }
        self.input_buffer = self.completions[self.completion_index].clone();
    }

    pub fn push_output(&mut self, line: &str) {
        self.output_lines.push(line.to_string());
        if self.output_lines.len() > MAX_OUTPUT_LINES {
            self.output_lines.remove(0);
        }
    }

    pub fn push_output_lines(&mut self, lines: &[String]) {
        for line in lines {
            self.push_output(line);
        }
    }

    pub fn clear_output(&mut self) {
        self.output_lines.clear();
    }

    /// Update cursor blink timer. Call each frame when console is open.
    pub fn update_cursor(&mut self, dt: f32) {
        self.cursor_timer += dt;
        if self.cursor_timer >= 0.5 {
            self.cursor_timer -= 0.5;
            self.cursor_visible = !self.cursor_visible;
        }
    }

    pub fn cursor_visible(&self) -> bool {
        self.cursor_visible
    }
}

impl Default for DebugConsole {
    fn default() -> Self {
        Self::new()
    }
}
