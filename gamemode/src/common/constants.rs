use omprs::types::colour::Colour;

#[allow(dead_code)]
pub(crate) enum DefaultColour {
    Error,
    Success,
    Info,
    White,
}

impl DefaultColour {
    pub(crate) fn to_colour(&self) -> Colour {
        match self {
            DefaultColour::Error => Colour::from_rgba(0xFF0000FF),
            DefaultColour::Success => Colour::from_rgba(0x00FF00FF),
            DefaultColour::Info => Colour::from_rgba(0x33CCFFFF),
            DefaultColour::White => Colour::from_rgba(0xFFFFFFFF),
        }
    }
}
