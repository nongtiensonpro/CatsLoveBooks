use serde::{Deserialize, Serialize};

/// Zero-based page index used in the database, PDFium and all internal APIs.
///
/// The UI converts this to a one-based [`PageNumber`] for display.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(transparent)]
pub struct PageIndex(u32);

impl PageIndex {
    #[must_use]
    pub const fn new(value: u32) -> Self {
        Self(value)
    }

    #[must_use]
    pub const fn get(self) -> u32 {
        self.0
    }

    /// Converts to the one-based number shown to users.
    ///
    /// Page counts are far below `u32::MAX`; callers must not construct an
    /// index of `u32::MAX`.
    #[must_use]
    pub const fn to_page_number(self) -> PageNumber {
        PageNumber(self.0 + 1)
    }
}

/// One-based page number used only at the UI and API display boundary.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(transparent)]
pub struct PageNumber(u32);

impl PageNumber {
    /// Creates a one-based page number. Returns `None` for zero.
    #[must_use]
    pub const fn from_one_based(value: u32) -> Option<Self> {
        if value == 0 { None } else { Some(Self(value)) }
    }

    #[must_use]
    pub const fn get(self) -> u32 {
        self.0
    }

    /// Converts to the zero-based index used internally.
    #[must_use]
    pub const fn to_page_index(self) -> PageIndex {
        PageIndex(self.0 - 1)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn first_page_is_index_zero_and_number_one() {
        let index = PageIndex::new(0);
        assert_eq!(index.get(), 0);
        assert_eq!(index.to_page_number().get(), 1);
        assert_eq!(index.to_page_number().to_page_index(), index);
    }

    #[test]
    fn page_number_zero_is_rejected() {
        assert!(PageNumber::from_one_based(0).is_none());
        assert_eq!(
            PageNumber::from_one_based(1).map(PageNumber::to_page_index),
            Some(PageIndex::new(0))
        );
    }
}
