#[derive(Debug, Clone, Copy)]
pub enum Button {
    Display(i32),
    Mul(i32),
    Div(i32),
    AtoB(i32, i32),
    Octal,
    Backspace,
}

impl Button {
    pub fn parse(button_str: &str) -> Option<Self> {
        Some(match button_str {
            "[oct]" => Button::Octal,
            "[bksp]" => Button::Backspace,
            btn if btn.contains("/") => Button::Div(inner_parse(btn, "[/", "]")?),
            btn if btn.contains("*") => Button::Mul(inner_parse(btn, "[*", "]")?),
            btn if btn.contains("->") => {
                let mut nums = btn.strip_prefix("[")?.strip_suffix("]")?.split("->");

                let n1 = nums.next()?;
                let n2 = nums.next()?;

                Button::AtoB(n1.parse().ok()?, n2.parse().ok()?)
            }
            btn => Button::Display(inner_parse(btn, "[", "]")?),
        })
    }

    pub fn execute(&self, state: String) -> String {
        let state2 = match self {
            Button::Display(n) => format!("{}{}", state, n),
            Button::Mul(n) => {
                let num_state = state.parse::<i32>().unwrap_or(0);
                format!("{}", num_state * n)
            }
            Button::Div(n) => {
                let num_state = state.parse::<i32>().unwrap_or(0);
                format!("{}", num_state / n)
            }
            Button::AtoB(0, b) if state.is_empty() => format!("{}", b),
            Button::AtoB(a, b) => state.replace(&format!("{}", a), &format!("{}", b)),
            Button::Octal => format!("{:o}", state.parse::<i32>().unwrap_or(0)),
            Button::Backspace if state.is_empty() => state.clone(),
            Button::Backspace => state[..state.len() - 1].to_string(),
        };

        // println!("\t{:?} : {} -> {}", self, state, state2);
        if state2.len() > 4 {
            return state;
        }
        state2
    }
}

fn inner_parse(btn: &str, prefix: &str, suffix: &str) -> Option<i32> {
    btn.strip_prefix(prefix)?
        .strip_suffix(suffix)?
        .parse::<i32>()
        .ok()
}
