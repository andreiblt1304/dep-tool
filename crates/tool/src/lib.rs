use std::str::FromStr;

#[repr(u8)]
pub enum Tool {
    Inspect,
    Info,
    Invalid,
}

impl Tool {
    pub fn as_str(&self) -> &str {
        match self {
            Tool::Inspect => "inspect",
            Tool::Info => "info",
            _ => "invalid",
        }
    }
}

impl FromStr for Tool {
    type Err = Self;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s {
            "inspect" => Ok(Tool::Inspect),
            "info" => Ok(Tool::Info),
            _ => Err(Tool::Invalid),
        }
    }
}
