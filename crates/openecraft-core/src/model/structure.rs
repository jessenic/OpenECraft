//! Data of `crate::structure` that the project file holds (see `docs/architecture.md`).


use serde::{Deserialize, Serialize};

/// Structure management of the project. In the file the aspects and identifiers of the
/// functional assignment and the other aspect are fields of their own ([`Stored`]), so
/// that older versions, which know four aspects, still read it.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(from = "Stored", into = "Stored")]
pub struct Structures {
    /// Aspects the pages use; empty = function and location.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub aspects: Vec<Aspect>,
    /// Defined identifiers with their descriptions.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub entries: Vec<Entry>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub work_areas: Vec<WorkArea>,
    /// Letter codes of the device tags (`crate::letter_codes`): new devices get them and
    /// the check compares the tags with them; none = the letters of the symbols.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub letters: Option<LetterScheme>,
    /// Page aspects the pages use (document kind `&` …) with their codes, in the
    /// order of `crate::structure::PAGE_ASPECTS`; devices do not inherit them.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub page_aspects: Vec<PageAspect>,
    /// Levels of the page tree by structure: keys of aspects and page aspects
    /// (`function`, `location`, `document` …); empty = one level per page designation.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub page_tree: Vec<String>,
    /// What new page numbers count in.
    #[serde(skip_serializing_if = "PageNumbers::is_default")]
    pub page_numbers: PageNumbers,
}

/// [`Structures`] as the file holds it: the aspects of the first versions in `aspects`
/// and `entries`, the newer ones (`assignment`, `other`) by their key in
/// `more_aspects` and `more_entries`.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Stored {
    #[serde(skip_serializing_if = "Vec::is_empty")]
    aspects: Vec<Aspect>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    more_aspects: Vec<String>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    entries: Vec<Entry>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    more_entries: Vec<KeyedEntry>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    work_areas: Vec<WorkArea>,
    #[serde(skip_serializing_if = "Option::is_none")]
    letters: Option<LetterScheme>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    page_aspects: Vec<PageAspect>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    page_tree: Vec<String>,
    #[serde(skip_serializing_if = "PageNumbers::is_default")]
    page_numbers: PageNumbers,
}

/// An identifier of an aspect named by its key.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(default)]
struct KeyedEntry {
    aspect: String,
    id: String,
    #[serde(skip_serializing_if = "String::is_empty")]
    description: String,
}

/// The aspects stored by their key instead of their name.
const MORE: [(Aspect, &str); 2] = [(Aspect::Assignment, "assignment"), (Aspect::Other, "other")];

fn more_key(a: Aspect) -> Option<&'static str> {
    MORE.iter().find(|m| m.0 == a).map(|m| m.1)
}

fn more_aspect(key: &str) -> Option<Aspect> {
    MORE.iter().find(|m| m.1 == key).map(|m| m.0)
}

impl From<Stored> for Structures {
    fn from(s: Stored) -> Structures {
        let mut aspects = s.aspects;
        aspects.extend(s.more_aspects.iter().filter_map(|k| more_aspect(k)));
        aspects.sort();
        aspects.dedup();
        let mut entries = s.entries;
        if !s.more_entries.is_empty() {
            entries.extend(s.more_entries.into_iter().filter_map(|e| Some(Entry { aspect: more_aspect(&e.aspect)?, id: e.id, description: e.description })));
            // Back in the order of the aspects, as the structure management keeps them.
            entries.sort_by_key(|e| e.aspect);
        }
        Structures { aspects, entries, work_areas: s.work_areas, letters: s.letters, page_aspects: s.page_aspects, page_tree: s.page_tree, page_numbers: s.page_numbers }
    }
}

impl From<Structures> for Stored {
    fn from(s: Structures) -> Stored {
        let (more, aspects): (Vec<Aspect>, Vec<Aspect>) = s.aspects.into_iter().partition(|a| more_key(*a).is_some());
        let (more_entries, entries): (Vec<Entry>, Vec<Entry>) = s.entries.into_iter().partition(|e| more_key(e.aspect).is_some());
        Stored {
            aspects,
            more_aspects: more.into_iter().filter_map(more_key).map(String::from).collect(),
            entries,
            more_entries: more_entries.into_iter().map(|e| KeyedEntry { aspect: more_key(e.aspect).unwrap_or_default().to_string(), id: e.id, description: e.description }).collect(),
            work_areas: s.work_areas,
            letters: s.letters,
            page_aspects: s.page_aspects,
            page_tree: s.page_tree,
            page_numbers: s.page_numbers,
        }
    }
}

impl Structures {
    /// Does the project use what older versions cannot keep (the functional assignment
    /// or the other aspect, letter codes)? Then it is written in the newer file format.
    pub fn uses_newer_data(&self) -> bool {
        self.letters.is_some()
            || self.aspects.iter().chain(self.entries.iter().map(|e| &e.aspect)).any(|a| more_key(*a).is_some())
            || self.work_areas.iter().any(|w| !w.filter.assignment.is_empty() || !w.filter.other.is_empty())
    }
}

/// An aspect of the page designation that devices do not inherit, with the codes of
/// its classification (DCC of IEC 61355-1, ICC of IEC/ISO 81355-1, a customer list).
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct PageAspect {
    /// `document`; see `crate::structure::PAGE_ASPECTS`.
    pub key: String,
    /// Name of the classification, e.g. `IEC 61355-1 (DCC)`.
    #[serde(skip_serializing_if = "String::is_empty")]
    pub scheme: String,
    /// Defined codes; their order is the order of the pages.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub entries: Vec<Code>,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Code {
    pub id: String,
    #[serde(skip_serializing_if = "String::is_empty")]
    pub description: String,
}

/// What a new page number counts in.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PageNumbers {
    /// The pages of the section with the same designation: `&EFS/1` and `&EMA/1`.
    PerDesignation,
    /// The pages of the section (`3` exists once per section); also for values of
    /// newer versions.
    #[default]
    #[serde(other)]
    PerSection,
}

impl PageNumbers {
    pub fn is_default(&self) -> bool {
        *self == PageNumbers::PerSection
    }
}

/// Aspect of a structure identifier.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
pub enum Aspect {
    /// `==` the functional assignment, a grouping above the functions.
    Assignment,
    /// `=` what the system does.
    Function,
    /// `++` the plant, building or area.
    Installation,
    /// `+` where it is mounted (enclosure, field).
    Location,
    /// `#` any other aspect the project defines.
    Other,
    /// `-` the higher-level product (assembly) the device belongs to.
    Product,
}

/// Letter codes of device tags after a classification such as IEC 81346-2: the code of
/// every object class (`crate::letter_codes::CLASSES` and the scheme's own `classes`).
/// A built-in scheme is stored by its name alone, one of a plugin with its codes.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct LetterScheme {
    /// snake_case, unique among the schemes.
    pub name: String,
    #[serde(skip_serializing_if = "String::is_empty")]
    pub title: String,
    #[serde(skip_serializing_if = "String::is_empty")]
    pub description: String,
    /// Code of each class (`contactor` → `QA`); further codes it accepts follow after
    /// `|` (`QA|FC`).
    #[serde(skip_serializing_if = "std::collections::BTreeMap::is_empty")]
    pub codes: std::collections::BTreeMap<String, String>,
    /// Classes the scheme adds to the built-in ones: key (snake_case) → title. Devices
    /// get them from their own class, their symbol or their part.
    #[serde(skip_serializing_if = "std::collections::BTreeMap::is_empty")]
    pub classes: std::collections::BTreeMap<String, String>,
    /// A device of no class keeps only the first letter of its symbol's letters.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub one_letter: bool,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Entry {
    pub aspect: Aspect,
    pub id: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub description: String,
}

/// A defined part of the project: only the pages and devices whose structure
/// matches the filter are shown.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct WorkArea {
    pub name: String,
    /// Pattern per aspect: empty = any, `*` = any characters; without `*` the
    /// identifier and its sub-levels (`A1.2`, `U1-A3`) match.
    pub filter: Dt,
}

/// A structure box drawn on a schematic page: the devices whose insertion point lies
/// in the rectangle `a`..`b` take the aspects set in `structure` instead of the
/// page's (empty aspects are inherited from the page or an enclosing box).
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct StructureBox {
    pub id: u64,
    /// Corners: `a` top left, `b` bottom right.
    pub a: crate::geom::P,
    pub b: crate::geom::P,
    /// Aspects the box sets (without prefix signs); `name` is not used.
    pub structure: Dt,
    #[serde(skip_serializing_if = "String::is_empty")]
    pub description: String,
    /// Corner of the box where its identifiers are written.
    #[serde(skip_serializing_if = "is_top_left")]
    pub label: BoxCorner,
    /// Shift of the identifiers from their corner.
    #[serde(skip_serializing_if = "is_origin")]
    pub label_offset: crate::geom::P,
    #[serde(skip_serializing_if = "is_dash_dot")]
    pub line: BoxLine,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub color: Option<[u8; 3]>,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum BoxCorner {
    #[default]
    TopLeft,
    TopRight,
    BottomLeft,
    BottomRight,
}

/// Outline of a structure box.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum BoxLine {
    #[default]
    DashDot,
    Dashed,
    Solid,
}

fn is_top_left(c: &BoxCorner) -> bool {
    *c == BoxCorner::TopLeft
}

fn is_origin(q: &crate::geom::P) -> bool {
    q.x == 0.0 && q.y == 0.0
}

fn is_dash_dot(l: &BoxLine) -> bool {
    *l == BoxLine::DashDot
}

/// A device tag split into its aspects (stored without the prefix signs, except
/// the device name which keeps its `-`). Product levels are separated by `-`.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Dt {
    #[serde(skip_serializing_if = "String::is_empty")]
    pub assignment: String,
    #[serde(skip_serializing_if = "String::is_empty")]
    pub function: String,
    #[serde(skip_serializing_if = "String::is_empty")]
    pub installation: String,
    #[serde(skip_serializing_if = "String::is_empty")]
    pub location: String,
    #[serde(skip_serializing_if = "String::is_empty")]
    pub other: String,
    #[serde(skip_serializing_if = "String::is_empty")]
    pub product: String,
    #[serde(skip_serializing_if = "String::is_empty")]
    pub name: String,
}
