//! The roster in `AWESOME-HUMANS.md`, which `validate-sources` checks and `build-site` splits
//! into pages and exports as `sources.json`.

pub const ROSTER: &str = "AWESOME-HUMANS.md";

/// A roster table, which says where its sources stand.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Bucket {
    Citable,
    WatchList,
    OptedOut,
}

impl Bucket {
    pub const ALL: [Self; 3] = [Self::Citable, Self::WatchList, Self::OptedOut];

    /// The level-2 heading that opens the table's section, which can go on after this.
    pub fn heading(self) -> &'static str {
        match self {
            Self::Citable => "## Citable",
            Self::WatchList => "## Watch list",
            Self::OptedOut => "## Opted out",
        }
    }

    /// The standing `sources.json` gives a source in this table.
    pub fn standing(self) -> &'static str {
        match self {
            Self::Citable => "citable",
            Self::WatchList => "watch-list",
            Self::OptedOut => "opted-out",
        }
    }

    /// The table whose section a level-2 heading line opens, if any.
    pub fn of_heading(line: &str) -> Option<Self> {
        Self::ALL
            .into_iter()
            .find(|bucket| line.starts_with(bucket.heading()))
    }
}
