/// The colour that marks which portal you are in, like the colour of a patch cable. It
/// underlines the current page in the sidebar and rings focused links.
///
/// Give each service a different one, so portals open side by side are told apart at a glance.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Cable {
    #[default]
    Coral,
    Blue,
    Yellow,
    Green,
    Red,
    Orange,
    Purple,
    Grey,
}

impl Cable {
    /// The name the stylesheet knows the colour by.
    pub(crate) fn name(self) -> &'static str {
        match self {
            Self::Coral => "coral",
            Self::Blue => "blue",
            Self::Yellow => "yellow",
            Self::Green => "green",
            Self::Red => "red",
            Self::Orange => "orange",
            Self::Purple => "purple",
            Self::Grey => "grey",
        }
    }
}
