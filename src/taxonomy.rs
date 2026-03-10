use std::fmt;
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(u8)]
pub enum IsaId {
    X86 = 0,
    X86_64 = 1,
    Arm32Le = 2,
    Arm32Be = 3,
    Thumb2Le = 4,
    AArch64Le = 5,
    AArch64Be = 6,
    Mips32Le = 7,
    Mips32Be = 8,
    Mips64Le = 9,
    Mips64Be = 10,
    RiscV32 = 11,
    RiscV64 = 12,
    Ppc32Be = 13,
    Ppc64Be = 14,
    Hexagon = 15,
    Sparc32Be = 16,
    Sparc64Be = 17,
    S390x = 18,
    Avr = 19,
    Csky = 20,
    Hcs12 = 21,
    Jvm = 22,
    MicroBlaze = 23,
    Nios2 = 24,
    PpcVle = 25,
    Vax = 26,
    Alpha = 27,
    Blackfin = 28,
    Dalvik = 29,
    Lanai = 30,
    OpenRisc = 31,
    Wasm = 32,
    Arc = 33,
    C166 = 34,
    Fr30 = 35,
    I860 = 36,
    LoongArch = 37,
    Mod = 38,
    PaRisc = 39,
    Rl78 = 40,
    SuperH = 41,
    TriCore = 42,
    CellSpu = 43,
    Hc11 = 44,
    Ia64 = 45,
    M68k = 46,
    Msp430 = 47,
    S12z = 48,
    Tic6000 = 49,
    V850 = 50,
    Xtensa = 51,
    Unknown = 255,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Endianness {
    Little,
    Big,
    Indeterminate,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum WidthClass {
    Fixed16,
    Fixed32,
    Mixed16_32,
    Variable,
    Vliw,
    Unknown,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ContentClass {
    Code,
    Data,
    Text,
    Padding,
    Compressed,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum CompilerHint {
    Unknown,
    Gcc,
    Clang,
    Msvc,
    Iar,
    Qualcomm,
    Ibm,
    SunStudio,
}

#[derive(Debug, Clone, Copy)]
pub struct IsaSpec {
    pub id: IsaId,
    pub canonical_name: &'static str,
    pub family: &'static str,
    pub aliases: &'static [&'static str],
    pub width_class: WidthClass,
    pub endianness: Endianness,
    pub instruction_width_bytes: Option<u8>,
}

pub const ALL_ISAS: [IsaId; 52] = [
    IsaId::X86,
    IsaId::X86_64,
    IsaId::Arm32Le,
    IsaId::Arm32Be,
    IsaId::Thumb2Le,
    IsaId::AArch64Le,
    IsaId::AArch64Be,
    IsaId::Mips32Le,
    IsaId::Mips32Be,
    IsaId::Mips64Le,
    IsaId::Mips64Be,
    IsaId::RiscV32,
    IsaId::RiscV64,
    IsaId::Ppc32Be,
    IsaId::Ppc64Be,
    IsaId::Hexagon,
    IsaId::Sparc32Be,
    IsaId::Sparc64Be,
    IsaId::S390x,
    IsaId::Avr,
    IsaId::Csky,
    IsaId::Hcs12,
    IsaId::Jvm,
    IsaId::MicroBlaze,
    IsaId::Nios2,
    IsaId::PpcVle,
    IsaId::Vax,
    IsaId::Alpha,
    IsaId::Blackfin,
    IsaId::Dalvik,
    IsaId::Lanai,
    IsaId::OpenRisc,
    IsaId::Wasm,
    IsaId::Arc,
    IsaId::C166,
    IsaId::Fr30,
    IsaId::I860,
    IsaId::LoongArch,
    IsaId::Mod,
    IsaId::PaRisc,
    IsaId::Rl78,
    IsaId::SuperH,
    IsaId::TriCore,
    IsaId::CellSpu,
    IsaId::Hc11,
    IsaId::Ia64,
    IsaId::M68k,
    IsaId::Msp430,
    IsaId::S12z,
    IsaId::Tic6000,
    IsaId::V850,
    IsaId::Xtensa,
];

const UNKNOWN_SPEC: IsaSpec = IsaSpec {
    id: IsaId::Unknown,
    canonical_name: "unknown",
    family: "unknown",
    aliases: &["unknown"],
    width_class: WidthClass::Unknown,
    endianness: Endianness::Indeterminate,
    instruction_width_bytes: None,
};

pub const ISA_SPECS: [IsaSpec; 52] = [
    IsaSpec {
        id: IsaId::X86,
        canonical_name: "x86",
        family: "x86",
        aliases: &["ia32", "i386"],
        width_class: WidthClass::Variable,
        endianness: Endianness::Little,
        instruction_width_bytes: None,
    },
    IsaSpec {
        id: IsaId::X86_64,
        canonical_name: "x86_64",
        family: "x86",
        aliases: &["amd64", "x64"],
        width_class: WidthClass::Variable,
        endianness: Endianness::Little,
        instruction_width_bytes: None,
    },
    IsaSpec {
        id: IsaId::Arm32Le,
        canonical_name: "arm32_le",
        family: "arm",
        aliases: &["arm", "arm32", "armle", "arm32le"],
        width_class: WidthClass::Fixed32,
        endianness: Endianness::Little,
        instruction_width_bytes: Some(4),
    },
    IsaSpec {
        id: IsaId::Arm32Be,
        canonical_name: "arm32_be",
        family: "arm",
        aliases: &["armbe", "arm32be"],
        width_class: WidthClass::Fixed32,
        endianness: Endianness::Big,
        instruction_width_bytes: Some(4),
    },
    IsaSpec {
        id: IsaId::Thumb2Le,
        canonical_name: "thumb2_le",
        family: "thumb2",
        aliases: &["thumb", "thumb2", "thumble", "thumb2le"],
        width_class: WidthClass::Mixed16_32,
        endianness: Endianness::Little,
        instruction_width_bytes: None,
    },
    IsaSpec {
        id: IsaId::AArch64Le,
        canonical_name: "aarch64_le",
        family: "aarch64",
        aliases: &["aarch64", "aarch64le", "arm64", "arm64le"],
        width_class: WidthClass::Fixed32,
        endianness: Endianness::Little,
        instruction_width_bytes: Some(4),
    },
    IsaSpec {
        id: IsaId::AArch64Be,
        canonical_name: "aarch64_be",
        family: "aarch64",
        aliases: &["aarch64be", "arm64be"],
        width_class: WidthClass::Fixed32,
        endianness: Endianness::Big,
        instruction_width_bytes: Some(4),
    },
    IsaSpec {
        id: IsaId::Mips32Le,
        canonical_name: "mips32_le",
        family: "mips",
        aliases: &["mips", "mips32", "mipsle", "mips32le"],
        width_class: WidthClass::Fixed32,
        endianness: Endianness::Little,
        instruction_width_bytes: Some(4),
    },
    IsaSpec {
        id: IsaId::Mips32Be,
        canonical_name: "mips32_be",
        family: "mips",
        aliases: &["mipsbe", "mips32be"],
        width_class: WidthClass::Fixed32,
        endianness: Endianness::Big,
        instruction_width_bytes: Some(4),
    },
    IsaSpec {
        id: IsaId::Mips64Le,
        canonical_name: "mips64_le",
        family: "mips",
        aliases: &["mips64", "mips64le"],
        width_class: WidthClass::Fixed32,
        endianness: Endianness::Little,
        instruction_width_bytes: Some(4),
    },
    IsaSpec {
        id: IsaId::Mips64Be,
        canonical_name: "mips64_be",
        family: "mips",
        aliases: &["mips64be"],
        width_class: WidthClass::Fixed32,
        endianness: Endianness::Big,
        instruction_width_bytes: Some(4),
    },
    IsaSpec {
        id: IsaId::RiscV32,
        canonical_name: "riscv32",
        family: "riscv",
        aliases: &["riscv", "rv32", "rv32i", "riscv32i"],
        width_class: WidthClass::Mixed16_32,
        endianness: Endianness::Little,
        instruction_width_bytes: None,
    },
    IsaSpec {
        id: IsaId::RiscV64,
        canonical_name: "riscv64",
        family: "riscv",
        aliases: &["rv64", "rv64i", "riscv64i"],
        width_class: WidthClass::Mixed16_32,
        endianness: Endianness::Little,
        instruction_width_bytes: None,
    },
    IsaSpec {
        id: IsaId::Ppc32Be,
        canonical_name: "ppc32_be",
        family: "ppc",
        aliases: &["ppc", "ppc32", "powerpc", "powerpc32"],
        width_class: WidthClass::Fixed32,
        endianness: Endianness::Big,
        instruction_width_bytes: Some(4),
    },
    IsaSpec {
        id: IsaId::Ppc64Be,
        canonical_name: "ppc64_be",
        family: "ppc",
        aliases: &["ppc64", "powerpc64"],
        width_class: WidthClass::Fixed32,
        endianness: Endianness::Big,
        instruction_width_bytes: Some(4),
    },
    IsaSpec {
        id: IsaId::Hexagon,
        canonical_name: "hexagon",
        family: "hexagon",
        aliases: &["qdsp6"],
        width_class: WidthClass::Vliw,
        endianness: Endianness::Little,
        instruction_width_bytes: Some(4),
    },
    IsaSpec {
        id: IsaId::Sparc32Be,
        canonical_name: "sparc32_be",
        family: "sparc",
        aliases: &["sparc", "sparc32"],
        width_class: WidthClass::Fixed32,
        endianness: Endianness::Big,
        instruction_width_bytes: Some(4),
    },
    IsaSpec {
        id: IsaId::Sparc64Be,
        canonical_name: "sparc64_be",
        family: "sparc",
        aliases: &["sparc64"],
        width_class: WidthClass::Fixed32,
        endianness: Endianness::Big,
        instruction_width_bytes: Some(4),
    },
    IsaSpec {
        id: IsaId::S390x,
        canonical_name: "s390x",
        family: "s390x",
        aliases: &["systemz", "zarch"],
        width_class: WidthClass::Variable,
        endianness: Endianness::Big,
        instruction_width_bytes: None,
    },
    IsaSpec {
        id: IsaId::Avr,
        canonical_name: "avr",
        family: "avr",
        aliases: &["avr8"],
        width_class: WidthClass::Mixed16_32,
        endianness: Endianness::Little,
        instruction_width_bytes: None,
    },
    IsaSpec {
        id: IsaId::Csky,
        canonical_name: "csky",
        family: "csky",
        aliases: &["cskyabiv2"],
        width_class: WidthClass::Mixed16_32,
        endianness: Endianness::Little,
        instruction_width_bytes: None,
    },
    IsaSpec {
        id: IsaId::Hcs12,
        canonical_name: "hcs12",
        family: "hcs12",
        aliases: &["68hcs12"],
        width_class: WidthClass::Variable,
        endianness: Endianness::Big,
        instruction_width_bytes: None,
    },
    IsaSpec {
        id: IsaId::Jvm,
        canonical_name: "jvm",
        family: "jvm",
        aliases: &["javabytecode", "java"],
        width_class: WidthClass::Variable,
        endianness: Endianness::Big,
        instruction_width_bytes: None,
    },
    IsaSpec {
        id: IsaId::MicroBlaze,
        canonical_name: "microblaze",
        family: "microblaze",
        aliases: &["mb"],
        width_class: WidthClass::Fixed32,
        endianness: Endianness::Little,
        instruction_width_bytes: Some(4),
    },
    IsaSpec {
        id: IsaId::Nios2,
        canonical_name: "nios2",
        family: "nios2",
        aliases: &["niosii"],
        width_class: WidthClass::Fixed32,
        endianness: Endianness::Little,
        instruction_width_bytes: Some(4),
    },
    IsaSpec {
        id: IsaId::PpcVle,
        canonical_name: "ppcvle",
        family: "ppcvle",
        aliases: &["vle", "powerpcvle"],
        width_class: WidthClass::Mixed16_32,
        endianness: Endianness::Big,
        instruction_width_bytes: None,
    },
    IsaSpec {
        id: IsaId::Vax,
        canonical_name: "vax",
        family: "vax",
        aliases: &[],
        width_class: WidthClass::Variable,
        endianness: Endianness::Little,
        instruction_width_bytes: None,
    },
    IsaSpec {
        id: IsaId::Alpha,
        canonical_name: "alpha",
        family: "alpha",
        aliases: &[],
        width_class: WidthClass::Fixed32,
        endianness: Endianness::Little,
        instruction_width_bytes: Some(4),
    },
    IsaSpec {
        id: IsaId::Blackfin,
        canonical_name: "blackfin",
        family: "blackfin",
        aliases: &["bfin"],
        width_class: WidthClass::Mixed16_32,
        endianness: Endianness::Little,
        instruction_width_bytes: None,
    },
    IsaSpec {
        id: IsaId::Dalvik,
        canonical_name: "dalvik",
        family: "dalvik",
        aliases: &["dex", "dalvikbytecode"],
        width_class: WidthClass::Variable,
        endianness: Endianness::Little,
        instruction_width_bytes: None,
    },
    IsaSpec {
        id: IsaId::Lanai,
        canonical_name: "lanai",
        family: "lanai",
        aliases: &[],
        width_class: WidthClass::Fixed32,
        endianness: Endianness::Big,
        instruction_width_bytes: Some(4),
    },
    IsaSpec {
        id: IsaId::OpenRisc,
        canonical_name: "openrisc",
        family: "openrisc",
        aliases: &["or1k", "openrisc1000"],
        width_class: WidthClass::Fixed32,
        endianness: Endianness::Big,
        instruction_width_bytes: Some(4),
    },
    IsaSpec {
        id: IsaId::Wasm,
        canonical_name: "wasm",
        family: "wasm",
        aliases: &["webassembly"],
        width_class: WidthClass::Variable,
        endianness: Endianness::Indeterminate,
        instruction_width_bytes: None,
    },
    IsaSpec {
        id: IsaId::Arc,
        canonical_name: "arc",
        family: "arc",
        aliases: &["arcompact"],
        width_class: WidthClass::Mixed16_32,
        endianness: Endianness::Little,
        instruction_width_bytes: None,
    },
    IsaSpec {
        id: IsaId::C166,
        canonical_name: "c166",
        family: "c166",
        aliases: &[],
        width_class: WidthClass::Variable,
        endianness: Endianness::Little,
        instruction_width_bytes: None,
    },
    IsaSpec {
        id: IsaId::Fr30,
        canonical_name: "fr30",
        family: "fr30",
        aliases: &[],
        width_class: WidthClass::Mixed16_32,
        endianness: Endianness::Big,
        instruction_width_bytes: None,
    },
    IsaSpec {
        id: IsaId::I860,
        canonical_name: "i860",
        family: "i860",
        aliases: &[],
        width_class: WidthClass::Fixed32,
        endianness: Endianness::Little,
        instruction_width_bytes: Some(4),
    },
    IsaSpec {
        id: IsaId::LoongArch,
        canonical_name: "loongarch",
        family: "loongarch",
        aliases: &["la32", "la64"],
        width_class: WidthClass::Fixed32,
        endianness: Endianness::Little,
        instruction_width_bytes: Some(4),
    },
    IsaSpec {
        id: IsaId::Mod,
        canonical_name: "mod",
        family: "mod",
        aliases: &["modexperimental"],
        width_class: WidthClass::Variable,
        endianness: Endianness::Indeterminate,
        instruction_width_bytes: None,
    },
    IsaSpec {
        id: IsaId::PaRisc,
        canonical_name: "parisc",
        family: "parisc",
        aliases: &["parisc", "hppa", "hppa20", "parisc20"],
        width_class: WidthClass::Fixed32,
        endianness: Endianness::Big,
        instruction_width_bytes: Some(4),
    },
    IsaSpec {
        id: IsaId::Rl78,
        canonical_name: "rl78",
        family: "rl78",
        aliases: &[],
        width_class: WidthClass::Variable,
        endianness: Endianness::Little,
        instruction_width_bytes: None,
    },
    IsaSpec {
        id: IsaId::SuperH,
        canonical_name: "superh",
        family: "superh",
        aliases: &["sh", "sh2", "sh4"],
        width_class: WidthClass::Fixed16,
        endianness: Endianness::Little,
        instruction_width_bytes: Some(2),
    },
    IsaSpec {
        id: IsaId::TriCore,
        canonical_name: "tricore",
        family: "tricore",
        aliases: &[],
        width_class: WidthClass::Mixed16_32,
        endianness: Endianness::Little,
        instruction_width_bytes: None,
    },
    IsaSpec {
        id: IsaId::CellSpu,
        canonical_name: "cellspu",
        family: "cellspu",
        aliases: &["spu"],
        width_class: WidthClass::Fixed32,
        endianness: Endianness::Big,
        instruction_width_bytes: Some(4),
    },
    IsaSpec {
        id: IsaId::Hc11,
        canonical_name: "hc11",
        family: "hc11",
        aliases: &["68hc11"],
        width_class: WidthClass::Variable,
        endianness: Endianness::Big,
        instruction_width_bytes: None,
    },
    IsaSpec {
        id: IsaId::Ia64,
        canonical_name: "ia64",
        family: "ia64",
        aliases: &["itanium"],
        width_class: WidthClass::Vliw,
        endianness: Endianness::Little,
        instruction_width_bytes: Some(16),
    },
    IsaSpec {
        id: IsaId::M68k,
        canonical_name: "m68k",
        family: "m68k",
        aliases: &["68000", "68k"],
        width_class: WidthClass::Variable,
        endianness: Endianness::Big,
        instruction_width_bytes: None,
    },
    IsaSpec {
        id: IsaId::Msp430,
        canonical_name: "msp430",
        family: "msp430",
        aliases: &[],
        width_class: WidthClass::Mixed16_32,
        endianness: Endianness::Little,
        instruction_width_bytes: None,
    },
    IsaSpec {
        id: IsaId::S12z,
        canonical_name: "s12z",
        family: "s12z",
        aliases: &["68s12z"],
        width_class: WidthClass::Variable,
        endianness: Endianness::Big,
        instruction_width_bytes: None,
    },
    IsaSpec {
        id: IsaId::Tic6000,
        canonical_name: "tic6000",
        family: "tic6000",
        aliases: &["c6000", "tms320c6000"],
        width_class: WidthClass::Vliw,
        endianness: Endianness::Little,
        instruction_width_bytes: Some(4),
    },
    IsaSpec {
        id: IsaId::V850,
        canonical_name: "v850",
        family: "v850",
        aliases: &[],
        width_class: WidthClass::Mixed16_32,
        endianness: Endianness::Little,
        instruction_width_bytes: None,
    },
    IsaSpec {
        id: IsaId::Xtensa,
        canonical_name: "xtensa",
        family: "xtensa",
        aliases: &[],
        width_class: WidthClass::Variable,
        endianness: Endianness::Little,
        instruction_width_bytes: None,
    },
];


impl IsaId {
    pub fn spec(self) -> &'static IsaSpec {
        if self == IsaId::Unknown {
            &UNKNOWN_SPEC
        } else {
            &ISA_SPECS[self as usize]
        }
    }

    pub fn as_str(self) -> &'static str {
        self.spec().canonical_name
    }

    pub fn from_str(s: &str) -> Option<Self> {
        let normalized = normalize_name(s);
        if normalized == "unknown" {
            return Some(IsaId::Unknown);
        }
        for spec in ISA_SPECS.iter() {
            if normalized == normalize_name(spec.canonical_name)
                || normalized == normalize_name(spec.family)
                || spec.aliases.iter().any(|alias| normalized == normalize_name(alias))
            {
                return Some(spec.id);
            }
        }
        None
    }

    pub fn from_repr(value: u8) -> Option<Self> {
        if value == 255 {
            Some(IsaId::Unknown)
        } else {
            ALL_ISAS.get(value as usize).copied()
        }
    }

    pub fn width_class(self) -> WidthClass {
        self.spec().width_class
    }

    pub fn instruction_width_bytes(self) -> Option<u8> {
        self.spec().instruction_width_bytes
    }

    pub fn endianness(self) -> Endianness {
        self.spec().endianness
    }

    pub fn family(self) -> &'static str {
        self.spec().family
    }

    pub fn aliases(self) -> &'static [&'static str] {
        self.spec().aliases
    }

    pub fn display_name(self) -> &'static str {
        self.as_str()
    }
}

impl fmt::Display for IsaId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct IsaBitSet(u128);

impl IsaBitSet {
    pub const fn empty() -> Self {
        Self(0)
    }

    pub fn full() -> Self {
        let mut set = Self::empty();
        for isa in ALL_ISAS {
            set.insert(isa);
        }
        set
    }

    pub fn insert(&mut self, isa: IsaId) {
        if isa != IsaId::Unknown {
            self.0 |= 1u128 << (isa as u8);
        }
    }

    pub fn remove(&mut self, isa: IsaId) {
        if isa != IsaId::Unknown {
            self.0 &= !(1u128 << (isa as u8));
        }
    }

    pub fn contains(self, isa: IsaId) -> bool {
        if isa == IsaId::Unknown {
            return false;
        }
        (self.0 & (1u128 << (isa as u8))) != 0
    }

    pub fn len(self) -> usize {
        self.iter().count()
    }

    pub fn is_empty(self) -> bool {
        self.0 == 0
    }

    pub fn intersect(self, rhs: Self) -> Self {
        Self(self.0 & rhs.0)
    }

    pub fn union(self, rhs: Self) -> Self {
        Self(self.0 | rhs.0)
    }

    pub fn iter(self) -> impl Iterator<Item = IsaId> {
        ALL_ISAS
            .iter()
            .copied()
            .filter(move |candidate| self.contains(*candidate))
    }

    pub fn from_slice(items: &[IsaId]) -> Self {
        let mut set = Self::empty();
        for isa in items {
            set.insert(*isa);
        }
        set
    }
}

impl fmt::Display for Endianness {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Endianness::Little => f.write_str("little"),
            Endianness::Big => f.write_str("big"),
            Endianness::Indeterminate => f.write_str("indeterminate"),
        }
    }
}

impl fmt::Display for WidthClass {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            WidthClass::Fixed16 => f.write_str("fixed16"),
            WidthClass::Fixed32 => f.write_str("fixed32"),
            WidthClass::Mixed16_32 => f.write_str("mixed16_32"),
            WidthClass::Variable => f.write_str("variable"),
            WidthClass::Vliw => f.write_str("vliw"),
            WidthClass::Unknown => f.write_str("unknown"),
        }
    }
}

pub fn candidates_from_priors(width: WidthClass, endianness: Endianness) -> IsaBitSet {
    let mut set = IsaBitSet::empty();
    for isa in ALL_ISAS {
        let spec = isa.spec();
        if width_compatible(width, spec.width_class) && endianness_compatible(endianness, spec.endianness) {
            set.insert(isa);
        }
    }
    if set.is_empty() {
        IsaBitSet::full()
    } else {
        set
    }
}

fn width_compatible(observed: WidthClass, candidate: WidthClass) -> bool {
    use WidthClass::*;
    match observed {
        Unknown => true,
        Fixed16 => matches!(candidate, Fixed16 | Mixed16_32 | Variable),
        Fixed32 => matches!(candidate, Fixed32 | Mixed16_32 | Vliw),
        Mixed16_32 => matches!(candidate, Mixed16_32 | Fixed16 | Fixed32 | Variable),
        Variable => matches!(candidate, Variable | Mixed16_32 | Fixed16),
        Vliw => matches!(candidate, Vliw | Fixed32),
    }
}

fn endianness_compatible(observed: Endianness, candidate: Endianness) -> bool {
    match observed {
        Endianness::Indeterminate => true,
        _ if observed == candidate => true,
        _ if candidate == Endianness::Indeterminate => true,
        _ => false,
    }
}

fn normalize_name(s: &str) -> String {
    s.chars()
        .filter(|c| c.is_ascii_alphanumeric())
        .map(|c| c.to_ascii_lowercase())
        .collect()
}
