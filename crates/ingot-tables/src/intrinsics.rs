//! Writes the table of intrinsics from the records of `Intrinsics.td`.
//!
//! Each line of the table has a name, the types and what is known about it. The table is sorted, so
//! an intrinsic is found in it without reading all of it. Those that belong to no target also get a
//! name in Rust.

use std::fmt::Write;

use crate::instructions::camel_case;
use crate::records::{Record, Records};

/// Where memory can be, by LLVM's names, in the order of `IRMemLocation`.
const PLACES: [&str; 6] =
    ["ArgMem", "InaccessibleMem", "ErrnoMem", "Other", "TargetMem0", "TargetMem1"];

/// Writes `intrinsics.txt`.
pub fn table(records: &Records) -> String {
    let mut lines: Vec<_> = records.of_class("Intrinsic").map(line).collect();
    lines.sort();
    lines.concat()
}

fn name(record: Record<'_>) -> String {
    let own = record.text("LLVMName").map(str::to_owned);
    own.unwrap_or_else(|| format!("llvm.{}", plain_name(record).replace('_', ".")))
}

fn plain_name(record: Record<'_>) -> &str {
    record.name().trim_start_matches("int_")
}

fn line(record: Record<'_>) -> String {
    let info = record.def("TypeInfo").expect("each intrinsic has types");
    let mut bytes = info.numbers("TypeSig").into_iter();
    let mut types = Vec::new();
    while bytes.len() > 0 {
        one_type(&mut bytes, &mut types);
    }
    let types = types.join(" ");
    // The end of the list is implied.
    let types = types.strip_suffix(" void").unwrap_or(&types);
    format!("{}|{types}|{}\n", name(record), properties(record).join(" "))
}

/// Turns the bytes for one type into words. The first byte says which kind it is.
fn one_type(bytes: &mut impl Iterator<Item = i64>, out: &mut Vec<String>) {
    let mut next = || bytes.next().expect("a type is complete");
    let word = match next() {
        0 => "void".into(),
        1 => "i1".into(),
        2 => "i8".into(),
        3 => "i16".into(),
        4 => "i32".into(),
        5 => "i64".into(),
        30 => "i128".into(),
        47 => "i2".into(),
        48 => "i4".into(),
        6 => "half".into(),
        7 => "float".into(),
        8 => "double".into(),
        33 => "fp128".into(),
        40 => "bfloat".into(),
        43 => "ppc_fp128".into(),
        14 => "ptr".into(),
        17 => "mmx".into(),
        18 => "token".into(),
        19 => "metadata".into(),
        26 => "...".into(),
        42 => "amx".into(),
        45 => "externref".into(),
        46 => "funcref".into(),
        49 => "svcount".into(),
        15 => format!("any:{}:{}", next(), next()),
        20 => format!("same:{}", next()),
        21 => format!("struct:{}", next() + 2),
        22 => format!("wider:{}", next()),
        23 => format!("narrower:{}", next()),
        24 => format!("ptr:{}", next()),
        27 => format!("nth:{}:{}", next(), next()),
        28 => format!("width:{}", next()),
        29 => format!("ptrs:{}:{}", next(), next()),
        34 => format!("element:{}", next()),
        35 => "scalable".into(),
        36 => format!("half:{}", next()),
        37 => format!("quarter:{}", next()),
        38 => format!("ints:{}", next()),
        vector => format!("x{}", vector_length(vector)),
    };
    out.push(word);
}

fn vector_length(byte: i64) -> u32 {
    const LENGTHS: [(i64, u32); 16] = [
        (25, 1),
        (9, 2),
        (44, 3),
        (10, 4),
        (50, 6),
        (11, 8),
        (51, 10),
        (12, 16),
        (13, 32),
        (16, 64),
        (39, 128),
        (41, 256),
        (31, 512),
        (32, 1024),
        (52, 2048),
        (53, 4096),
    ];
    LENGTHS.iter().find(|(other, _)| *other == byte).expect("a known kind of type").1
}

/// What is known about the function and its arguments, in the words of LLVM's attributes.
fn properties(record: Record<'_>) -> Vec<String> {
    let all = record.defs("IntrProperties");
    let names: Vec<_> = all.iter().map(|property| property.name()).collect();
    let by_default = !record.flag("DisableDefaultAttributes");
    let has = |name: &str| names.contains(&name);
    let mut out = Vec::new();
    let mut add = |condition: bool, word: &str| {
        if condition {
            out.push(word.to_owned());
        }
    };
    add(!has("Throws"), "nounwind");
    add(has("IntrNoReturn"), "noreturn");
    add(by_default || has("IntrNoCallback"), "nocallback");
    add(by_default || has("IntrNoSync"), "nosync");
    add(by_default || has("IntrNoFree"), "nofree");
    add(by_default || has("IntrWillReturn"), "willreturn");
    add(has("IntrCold"), "cold");
    add(has("IntrNoDuplicate"), "noduplicate");
    add(has("IntrNoMerge"), "nomerge");
    add(has("IntrConvergent"), "convergent");
    add(has("IntrSpeculatable"), "speculatable");
    add(has("IntrStrictFP"), "strictfp");
    add(has("IntrNoCreateUndefOrPoison"), "nocreateundeforpoison");
    add(has("Commutative"), "+commutative");
    add(has("IntrTriviallyScalarizable"), "+scalarizable");
    // This one says that the memory isn't all.
    if !has("IntrHasSideEffects") {
        out.extend(memory(&all));
    }
    let mut args: Vec<_> = all.iter().filter_map(|property| of_argument(*property)).collect();
    args.sort_by_key(|(at, _)| *at);
    out.extend(args.into_iter().map(|(at, word)| format!("{at}:{word}")));
    out
}

/// Which memory is read and written, with two bits for each place: 1 for reading, 2 for writing.
/// All of it is allowed until a property says otherwise.
fn memory(all: &[Record<'_>]) -> Option<String> {
    const EVERYWHERE: u32 = 0b1111_1111_1111;
    const READ: u32 = 0b0101_0101_0101;
    const WRITE: u32 = 0b1010_1010_1010;
    let of = |places: &[&str]| -> u32 {
        let has = PLACES.iter().enumerate().filter(|(_, name)| places.contains(name));
        has.map(|(at, _)| 0b11 << (2 * at)).sum()
    };
    let mut allowed = EVERYWHERE;
    for property in all {
        let places: Vec<_> = property.defs("MemLoc").iter().map(|place| place.name()).collect();
        allowed &= match property.name() {
            "IntrNoMem" => 0,
            "IntrReadMem" => READ,
            "IntrWriteMem" => WRITE,
            "IntrArgMemOnly" => of(&["ArgMem"]),
            "IntrInaccessibleMemOnly" => of(&["InaccessibleMem"]),
            "IntrInaccessibleMemOrArgMemOnly" => of(&["ArgMem", "InaccessibleMem"]),
            // Those with a list of places say it about reading only, or about writing only.
            _ if property.is_a("IntrRead") => WRITE | of(&places),
            _ if property.is_a("IntrWrite") => READ | of(&places),
            _ => EVERYWHERE,
        };
    }
    (allowed != EVERYWHERE).then(|| format!("memory={allowed}"))
}

/// A property of the result, which is number 0, or of an argument.
fn of_argument(property: Record<'_>) -> Option<(i64, String)> {
    let at = property.number("ArgNo")?;
    let number = |field| property.number(field).unwrap_or_default();
    let words = [
        ("ImmArg", "immarg".to_owned()),
        ("NoCapture", "captures=0".to_owned()),
        ("NoAlias", "noalias".to_owned()),
        ("NoUndef", "noundef".to_owned()),
        ("NonNull", "nonnull".to_owned()),
        ("Returned", "returned".to_owned()),
        ("ReadOnly", "readonly".to_owned()),
        ("WriteOnly", "writeonly".to_owned()),
        ("ReadNone", "readnone".to_owned()),
        ("Align", format!("align={}", number("Align"))),
        ("Dereferenceable", format!("dereferenceable={}", number("Bytes"))),
        ("Range", format!("range={},{}", number("Lower"), number("Upper"))),
    ];
    let word = words.into_iter().find(|(class, _)| property.is_a(class))?.1;
    Some((at, word))
}

const NAMES_HEAD: &str = "//! @generated by ingot-tables from llvm/include/llvm/IR/Intrinsics.td.
//!
//! The intrinsics that belong to no target.

macro_rules! known {
    ($($name:ident = $text:literal,)*) => {
        /// An intrinsic that LLVM has for every target.
        ///
        /// ```
        /// use ingot_core::Known;
        ///
        /// assert_eq!(Known::from_name(\"llvm.memcpy\"), Some(Known::Memcpy));
        /// assert_eq!(Known::Memcpy.name(), \"llvm.memcpy\");
        /// ```
        #[derive(Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Debug)]
        #[repr(u16)]
        pub enum Known {
            $(#[doc = concat!(\"`\", $text, \"`\")] $name,)*
        }
        /// Sorted by name.
        const NAMES: &[(&str, Known)] = &[$(($text, Known::$name)),*];
    };
}

impl Known {
    /// Its name, without the types that follow it.
    #[must_use]
    pub fn name(self) -> &'static str {
        NAMES[self as usize].0
    }
    /// Finds one by its name without types.
    #[must_use]
    pub fn from_name(name: &str) -> Option<Self> {
        NAMES.binary_search_by_key(&name, |(name, _)| name).ok().map(|at| NAMES[at].1)
    }
}

known! {
";

/// Writes `known.rs`.
pub fn names(records: &Records) -> String {
    let general =
        records.of_class("Intrinsic").filter(|record| record.text("TargetPrefix").is_none());
    let mut all: Vec<_> =
        general.map(|record| (name(record), camel_case(plain_name(record)))).collect();
    all.sort();
    let mut out = NAMES_HEAD.to_owned();
    for (text, name) in all {
        let _ = writeln!(out, "    {name} = \"{text}\",");
    }
    out.push_str("}\n");
    out
}
