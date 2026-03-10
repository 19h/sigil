use sigil::ild::decoder_for;
use sigil::models::Models;
use sigil::taxonomy::{IsaId, ALL_ISAS};

#[test]
fn builtin_models_cover_every_isa() {
    let models = Models::builtin();
    for isa in ALL_ISAS {
        assert!(models.has_isa(isa), "missing builtin models for {isa}");
    }
}

#[test]
fn decoder_registry_covers_every_isa() {
    for isa in ALL_ISAS {
        let decoder = decoder_for(isa);
        assert_eq!(decoder.isa(), isa, "decoder registry mismatch for {isa}");
    }
}

#[test]
fn requested_aliases_resolve() {
    let expected = [
        ("aarch64", IsaId::AArch64Le),
        ("avr", IsaId::Avr),
        ("csky", IsaId::Csky),
        ("hcs12", IsaId::Hcs12),
        ("jvm", IsaId::Jvm),
        ("microblaze", IsaId::MicroBlaze),
        ("nios2", IsaId::Nios2),
        ("ppcvle", IsaId::PpcVle),
        ("s390x", IsaId::S390x),
        ("vax", IsaId::Vax),
        ("alpha", IsaId::Alpha),
        ("blackfin", IsaId::Blackfin),
        ("dalvik", IsaId::Dalvik),
        ("hexagon", IsaId::Hexagon),
        ("lanai", IsaId::Lanai),
        ("mips", IsaId::Mips32Le),
        ("openrisc", IsaId::OpenRisc),
        ("riscv", IsaId::RiscV32),
        ("sparc", IsaId::Sparc32Be),
        ("wasm", IsaId::Wasm),
        ("arc", IsaId::Arc),
        ("c166", IsaId::C166),
        ("fr30", IsaId::Fr30),
        ("i860", IsaId::I860),
        ("loongarch", IsaId::LoongArch),
        ("mod", IsaId::Mod),
        ("parisc", IsaId::PaRisc),
        ("rl78", IsaId::Rl78),
        ("superh", IsaId::SuperH),
        ("tricore", IsaId::TriCore),
        ("x86", IsaId::X86),
        ("arm", IsaId::Arm32Le),
        ("cellspu", IsaId::CellSpu),
        ("hc11", IsaId::Hc11),
        ("ia64", IsaId::Ia64),
        ("m68k", IsaId::M68k),
        ("msp430", IsaId::Msp430),
        ("ppc", IsaId::Ppc32Be),
        ("s12z", IsaId::S12z),
        ("tic6000", IsaId::Tic6000),
        ("v850", IsaId::V850),
        ("xtensa", IsaId::Xtensa),
    ];

    for (name, isa) in expected {
        assert_eq!(IsaId::from_str(name), Some(isa), "alias did not resolve: {name}");
    }
}
