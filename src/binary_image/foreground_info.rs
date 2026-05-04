use strum_macros::Display;
use strum_macros::EnumString;

#[derive(Debug, Clone, Copy, EnumString)]
pub enum BinaryColor {
    #[strum(serialize = "black")]
    Black,
    #[strum(serialize = "white")]
    White,
}

#[derive(Debug, Clone, Copy)]
pub struct ForegroundInfo {
    pub color: BinaryColor,
    pub connectivity: Connectivity,
    pub composition_type: CompositionType,
    pub padding: Option<BinaryColor>,
}

#[derive(Clone, Copy, Debug, EnumString)]
pub enum CompositionType {
    #[strum(serialize = "union")]
    Union,
    #[strum(serialize = "intersection")]
    Intersection,
}

#[derive(Debug, Clone, Copy, EnumString, Display)]
pub enum Connectivity {
    #[strum(serialize = "4")]
    Four,
    #[strum(serialize = "8")]
    Eight,
}

impl Default for Connectivity {
    fn default() -> Self {
        Connectivity::Four
    }
}

impl ForegroundInfo {
    pub fn invert(foreground_info: &ForegroundInfo) -> ForegroundInfo {
        ForegroundInfo {
            color: match foreground_info.color {
                BinaryColor::Black => BinaryColor::White,
                BinaryColor::White => BinaryColor::Black,
            },
            connectivity: match foreground_info.connectivity {
                Connectivity::Four => Connectivity::Eight,
                Connectivity::Eight => Connectivity::Four,
            },
            composition_type: match foreground_info.composition_type {
                CompositionType::Union => CompositionType::Intersection,
                CompositionType::Intersection => CompositionType::Union,
            },
            padding: foreground_info.padding.map(|color| match color {
                BinaryColor::Black => BinaryColor::White,
                BinaryColor::White => BinaryColor::Black,
            }),
        }
    }
}
