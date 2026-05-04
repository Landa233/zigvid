use std::fmt;

#[derive(Clone, PartialEq, Eq, Hash, Copy)]
pub enum Bar {
    OpenOpen(usize, usize),
    OpenClosed(usize, usize),
    ClosedOpen(usize, usize),
    ClosedClosed(usize, usize),
}

impl fmt::Debug for Bar {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Bar::OpenOpen(start, end) => write!(f, "({},{})", start, end),
            Bar::OpenClosed(start, end) => write!(f, "({},{}]", start, end),
            Bar::ClosedOpen(start, end) => write!(f, "[{},{})", start, end),
            Bar::ClosedClosed(start, end) => write!(f, "[{},{}]", start, end),
        }
    }
}
