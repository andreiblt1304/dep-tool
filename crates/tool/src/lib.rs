use std::str::FromStr;

#[derive(Eq, PartialEq, Hash, Debug)]
#[repr(u8)]
pub enum Tool {
    Inspect = 0,
    Info = 1,
    Invalid = 255,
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

impl TryFrom<u8> for Tool {
    type Error = ();
    fn try_from(value: u8) -> Result<Self, Self::Error> {
        match value {
            0 => Ok(Tool::Inspect),
            1 => Ok(Tool::Info),
            _ => Err(()),
        }
    }
}

impl FromStr for Tool {
    type Err = Self;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s {
            "inspect" => Ok(Tool::Inspect),
            "info" => Ok(Tool::Info),
            _ => {
                let value = s.parse::<u8>().map_err(|_| Tool::Invalid)?;
                Tool::try_from(value).map_err(|_| Tool::Invalid)
            }
        }
    }
}
