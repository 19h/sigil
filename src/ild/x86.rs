use crate::taxonomy::IsaId;

use super::InstructionLengthDecoder;

#[derive(Debug, Clone, Copy)]
pub struct X86Decoder {
    isa: IsaId,
    mode64: bool,
}

pub static X86_32: X86Decoder = X86Decoder {
    isa: IsaId::X86,
    mode64: false,
};

pub static X86_64: X86Decoder = X86Decoder {
    isa: IsaId::X86_64,
    mode64: true,
};

#[derive(Debug, Clone, Copy)]
struct OpcodeProps {
    has_modrm: bool,
    imm_bytes: u8,
    second_imm_bytes: u8,
    valid: bool,
}

impl OpcodeProps {
    const fn invalid() -> Self {
        Self {
            has_modrm: false,
            imm_bytes: 0,
            second_imm_bytes: 0,
            valid: false,
        }
    }
}

impl InstructionLengthDecoder for X86Decoder {
    fn isa(&self) -> IsaId {
        self.isa
    }

    fn decode_length(&self, bytes: &[u8]) -> u8 {
        decode_x86_length(bytes, self.mode64)
    }
}

fn is_legacy_prefix(byte: u8) -> bool {
    matches!(
        byte,
        0xf0 | 0xf2 | 0xf3 | 0x2e | 0x36 | 0x3e | 0x26 | 0x64 | 0x65 | 0x66 | 0x67
    )
}

fn operand_size(mode64: bool, operand_override: bool, rex_w: bool) -> u8 {
    if mode64 && rex_w {
        8
    } else if operand_override {
        2
    } else {
        4
    }
}

fn one_byte_no_modrm(
    opcode: u8,
    mode64: bool,
    operand_override: bool,
    rex_w: bool,
    address_override: bool,
) -> Option<OpcodeProps> {
    let op_size = operand_size(mode64, operand_override, rex_w);
    let addr_size = if address_override { 2 } else { 4 };

    Some(match opcode {
        0x04 | 0x0c | 0x14 | 0x1c | 0x24 | 0x2c | 0x34 | 0x3c => OpcodeProps {
            has_modrm: false,
            imm_bytes: 1,
            second_imm_bytes: 0,
            valid: true,
        },
        0x05 | 0x0d | 0x15 | 0x1d | 0x25 | 0x2d | 0x35 | 0x3d => OpcodeProps {
            has_modrm: false,
            imm_bytes: op_size,
            second_imm_bytes: 0,
            valid: true,
        },
        0x06 | 0x07 | 0x0e | 0x16 | 0x17 | 0x1e | 0x1f => {
            if mode64 {
                return None;
            }
            OpcodeProps {
                has_modrm: false,
                imm_bytes: 0,
                second_imm_bytes: 0,
                valid: true,
            }
        }
        0x27 | 0x2f | 0x37 | 0x3f => {
            if mode64 {
                return None;
            }
            OpcodeProps {
                has_modrm: false,
                imm_bytes: 0,
                second_imm_bytes: 0,
                valid: true,
            }
        }
        0x40..=0x4f => {
            if mode64 {
                return None;
            }
            OpcodeProps {
                has_modrm: false,
                imm_bytes: 0,
                second_imm_bytes: 0,
                valid: true,
            }
        }
        0x50..=0x5f => OpcodeProps {
            has_modrm: false,
            imm_bytes: 0,
            second_imm_bytes: 0,
            valid: true,
        },
        0x60 | 0x61 => {
            if mode64 {
                return None;
            }
            OpcodeProps {
                has_modrm: false,
                imm_bytes: 0,
                second_imm_bytes: 0,
                valid: true,
            }
        }
        0x68 => OpcodeProps {
            has_modrm: false,
            imm_bytes: op_size,
            second_imm_bytes: 0,
            valid: true,
        },
        0x6a => OpcodeProps {
            has_modrm: false,
            imm_bytes: 1,
            second_imm_bytes: 0,
            valid: true,
        },
        0x70..=0x7f => OpcodeProps {
            has_modrm: false,
            imm_bytes: 1,
            second_imm_bytes: 0,
            valid: true,
        },
        0x90..=0x9f => OpcodeProps {
            has_modrm: false,
            imm_bytes: 0,
            second_imm_bytes: 0,
            valid: true,
        },
        0xa0..=0xa3 => OpcodeProps {
            has_modrm: false,
            imm_bytes: addr_size,
            second_imm_bytes: 0,
            valid: true,
        },
        0xa4..=0xa7 => OpcodeProps {
            has_modrm: false,
            imm_bytes: 0,
            second_imm_bytes: 0,
            valid: true,
        },
        0xa8 => OpcodeProps {
            has_modrm: false,
            imm_bytes: 1,
            second_imm_bytes: 0,
            valid: true,
        },
        0xa9 => OpcodeProps {
            has_modrm: false,
            imm_bytes: op_size,
            second_imm_bytes: 0,
            valid: true,
        },
        0xaa..=0xaf => OpcodeProps {
            has_modrm: false,
            imm_bytes: 0,
            second_imm_bytes: 0,
            valid: true,
        },
        0xb0..=0xb7 => OpcodeProps {
            has_modrm: false,
            imm_bytes: 1,
            second_imm_bytes: 0,
            valid: true,
        },
        0xb8..=0xbf => OpcodeProps {
            has_modrm: false,
            imm_bytes: op_size,
            second_imm_bytes: 0,
            valid: true,
        },
        0xc2 => OpcodeProps {
            has_modrm: false,
            imm_bytes: 2,
            second_imm_bytes: 0,
            valid: true,
        },
        0xc3 => OpcodeProps {
            has_modrm: false,
            imm_bytes: 0,
            second_imm_bytes: 0,
            valid: true,
        },
        0xc8 => OpcodeProps {
            has_modrm: false,
            imm_bytes: 2,
            second_imm_bytes: 1,
            valid: true,
        },
        0xc9 | 0xcb | 0xcc | 0xcf => OpcodeProps {
            has_modrm: false,
            imm_bytes: 0,
            second_imm_bytes: 0,
            valid: true,
        },
        0xca => OpcodeProps {
            has_modrm: false,
            imm_bytes: 2,
            second_imm_bytes: 0,
            valid: true,
        },
        0xcd => OpcodeProps {
            has_modrm: false,
            imm_bytes: 1,
            second_imm_bytes: 0,
            valid: true,
        },
        0xce => {
            if mode64 {
                return None;
            }
            OpcodeProps {
                has_modrm: false,
                imm_bytes: 0,
                second_imm_bytes: 0,
                valid: true,
            }
        }
        0xd4 | 0xd5 => {
            if mode64 {
                return None;
            }
            OpcodeProps {
                has_modrm: false,
                imm_bytes: 1,
                second_imm_bytes: 0,
                valid: true,
            }
        }
        0xd7 => OpcodeProps {
            has_modrm: false,
            imm_bytes: 0,
            second_imm_bytes: 0,
            valid: true,
        },
        0xe0..=0xe3 => OpcodeProps {
            has_modrm: false,
            imm_bytes: 1,
            second_imm_bytes: 0,
            valid: true,
        },
        0xe4..=0xe7 => OpcodeProps {
            has_modrm: false,
            imm_bytes: 1,
            second_imm_bytes: 0,
            valid: true,
        },
        0xe8 | 0xe9 => OpcodeProps {
            has_modrm: false,
            imm_bytes: if operand_override { 2 } else { 4 },
            second_imm_bytes: 0,
            valid: true,
        },
        0xea => OpcodeProps {
            has_modrm: false,
            imm_bytes: if operand_override { 4 } else { 6 },
            second_imm_bytes: 0,
            valid: !mode64,
        },
        0xeb => OpcodeProps {
            has_modrm: false,
            imm_bytes: 1,
            second_imm_bytes: 0,
            valid: true,
        },
        0xec..=0xef => OpcodeProps {
            has_modrm: false,
            imm_bytes: 0,
            second_imm_bytes: 0,
            valid: true,
        },
        0xf1 => OpcodeProps {
            has_modrm: false,
            imm_bytes: 0,
            second_imm_bytes: 0,
            valid: mode64,
        },
        0xf4 | 0xf5 | 0xf8..=0xfd => OpcodeProps {
            has_modrm: false,
            imm_bytes: 0,
            second_imm_bytes: 0,
            valid: true,
        },
        _ => return None,
    })
}

fn two_byte_props(opcode: u8, operand_override: bool) -> OpcodeProps {
    let imm_rel = if operand_override { 2 } else { 4 };
    match opcode {
        0x05
        | 0x07
        | 0x31
        | 0x32
        | 0x33
        | 0x34
        | 0x35
        | 0x37
        | 0x77
        | 0xa0
        | 0xa1
        | 0xa2
        | 0xa8
        | 0xa9
        | 0xaa
        | 0xc8..=0xcf => OpcodeProps {
            has_modrm: false,
            imm_bytes: 0,
            second_imm_bytes: 0,
            valid: true,
        },
        0x80..=0x8f => OpcodeProps {
            has_modrm: false,
            imm_bytes: imm_rel,
            second_imm_bytes: 0,
            valid: true,
        },
        0x70 | 0x71 | 0x72 | 0x73 | 0xa4 | 0xa5 | 0xac | 0xba | 0xc2 | 0xc4 | 0xc6 => OpcodeProps {
            has_modrm: true,
            imm_bytes: 1,
            second_imm_bytes: 0,
            valid: true,
        },
        _ => OpcodeProps {
            has_modrm: true,
            imm_bytes: 0,
            second_imm_bytes: 0,
            valid: true,
        },
    }
}

fn map_props(
    map: u8,
    opcode: u8,
    mode64: bool,
    operand_override: bool,
    rex_w: bool,
    address_override: bool,
) -> OpcodeProps {
    match map {
        0 => {
            if let Some(props) =
                one_byte_no_modrm(opcode, mode64, operand_override, rex_w, address_override)
            {
                return props;
            }
            match opcode {
                0x62 => OpcodeProps::invalid(),
                0x69 => OpcodeProps {
                    has_modrm: true,
                    imm_bytes: operand_size(mode64, operand_override, rex_w),
                    second_imm_bytes: 0,
                    valid: true,
                },
                0x6b => OpcodeProps {
                    has_modrm: true,
                    imm_bytes: 1,
                    second_imm_bytes: 0,
                    valid: true,
                },
                0x80 | 0x81 | 0x82 | 0x83 | 0x84 | 0x85 | 0x86 | 0x87 | 0x88 | 0x89 | 0x8a
                | 0x8b | 0x8c | 0x8d | 0x8e | 0x8f | 0xc0 | 0xc1 | 0xc6 | 0xc7 | 0xd0 | 0xd1
                | 0xd2 | 0xd3 | 0xf6 | 0xf7 | 0xfe | 0xff => OpcodeProps {
                    has_modrm: true,
                    imm_bytes: 0,
                    second_imm_bytes: 0,
                    valid: true,
                },
                _ => OpcodeProps {
                    has_modrm: true,
                    imm_bytes: 0,
                    second_imm_bytes: 0,
                    valid: true,
                },
            }
        }
        1 => OpcodeProps {
            has_modrm: true,
            imm_bytes: 1,
            second_imm_bytes: 0,
            valid: true,
        },
        2 | 3 => two_byte_props(opcode, operand_override),
        _ => OpcodeProps::invalid(),
    }
}

fn apply_modrm_special_cases(
    opcode: u8,
    map: u8,
    modrm: u8,
    mode64: bool,
    operand_override: bool,
    rex_w: bool,
    props: &mut OpcodeProps,
) {
    let reg = (modrm >> 3) & 0x7;
    if map == 0 {
        match opcode {
            0x80 => props.imm_bytes = 1,
            0x81 | 0x82 => props.imm_bytes = operand_size(mode64, operand_override, rex_w),
            0x83 => props.imm_bytes = 1,
            0xc0 | 0xc1 | 0xc6 => props.imm_bytes = 1,
            0xc7 => props.imm_bytes = operand_size(mode64, operand_override, rex_w),
            0xf6 => {
                if reg <= 1 {
                    props.imm_bytes = 1;
                }
            }
            0xf7 => {
                if reg <= 1 {
                    props.imm_bytes = operand_size(mode64, operand_override, rex_w);
                }
            }
            _ => {}
        }
    }
}

fn decode_x86_length(bytes: &[u8], mode64: bool) -> u8 {
    if bytes.is_empty() {
        return 0;
    }

    let mut index = 0usize;
    let mut operand_override = false;
    let mut address_override = false;
    let mut rex_w = false;

    while index < bytes.len() {
        let byte = bytes[index];
        if is_legacy_prefix(byte) {
            operand_override |= byte == 0x66;
            address_override |= byte == 0x67;
            index += 1;
            continue;
        }
        if mode64 && (0x40..=0x4f).contains(&byte) {
            rex_w = (byte & 0x08) != 0;
            index += 1;
            continue;
        }
        break;
    }

    if index >= bytes.len() {
        return 0;
    }

    let mut map = 0u8;
    let first = bytes[index];
    index += 1;

    let opcode = match first {
        0x0f => {
            if index >= bytes.len() {
                return 0;
            }
            let second = bytes[index];
            index += 1;
            if second == 0x38 {
                map = 1;
                if index >= bytes.len() {
                    return 0;
                }
                let op = bytes[index];
                index += 1;
                op
            } else if second == 0x3a {
                if index >= bytes.len() {
                    return 0;
                }
                let op = bytes[index];
                index += 1;
                let mut props = map_props(1, op, mode64, operand_override, rex_w, address_override);
                props.imm_bytes = 1;
                if !props.valid {
                    return 0;
                }
                let (index_after_modrm, valid) = consume_optional_modrm(
                    bytes,
                    index,
                    &mut props,
                    op,
                    1,
                    mode64,
                    operand_override,
                    rex_w,
                    address_override,
                );
                if !valid {
                    return 0;
                }
                return (index_after_modrm
                    + props.imm_bytes as usize
                    + props.second_imm_bytes as usize)
                    .min(15) as u8;
            } else {
                map = 3;
                second
            }
        }
        0xc4 => {
            if index + 1 >= bytes.len() {
                return 0;
            }
            let vex1 = bytes[index];
            let vex2 = bytes[index + 1];
            let mmmmm = vex1 & 0x1f;
            map = match mmmmm {
                1 => 3,
                2 => 1,
                3 => 1,
                _ => return 0,
            };
            rex_w = (vex2 & 0x80) != 0;
            operand_override = (vex2 & 0x04) != 0;
            index += 2;
            if index >= bytes.len() {
                return 0;
            }
            let op = bytes[index];
            index += 1;
            op
        }
        0xc5 => {
            if index >= bytes.len() {
                return 0;
            }
            let vex = bytes[index];
            rex_w = false;
            operand_override = (vex & 0x04) != 0;
            map = 3;
            index += 1;
            if index >= bytes.len() {
                return 0;
            }
            let op = bytes[index];
            index += 1;
            op
        }
        0x62 => {
            return 0;
        }
        op => op,
    };

    let mut props = map_props(
        map,
        opcode,
        mode64,
        operand_override,
        rex_w,
        address_override,
    );
    if !props.valid {
        return 0;
    }

    let (mut index, ok) = consume_optional_modrm(
        bytes,
        index,
        &mut props,
        opcode,
        map,
        mode64,
        operand_override,
        rex_w,
        address_override,
    );
    if !ok {
        return 0;
    }

    index += props.imm_bytes as usize;
    index += props.second_imm_bytes as usize;
    if index > bytes.len() || index > 15 {
        return 0;
    }
    index as u8
}

fn consume_optional_modrm(
    bytes: &[u8],
    mut index: usize,
    props: &mut OpcodeProps,
    opcode: u8,
    map: u8,
    mode64: bool,
    operand_override: bool,
    rex_w: bool,
    address_override: bool,
) -> (usize, bool) {
    if !props.has_modrm {
        return (index, true);
    }

    if index >= bytes.len() {
        return (index, false);
    }
    let modrm = bytes[index];
    index += 1;
    apply_modrm_special_cases(opcode, map, modrm, mode64, operand_override, rex_w, props);

    let mode = modrm >> 6;
    let rm = modrm & 0x7;

    if address_override {
        match mode {
            0 => {
                if rm == 6 {
                    index += 2;
                }
            }
            1 => index += 1,
            2 => index += 2,
            _ => {}
        }
    } else {
        if mode != 3 && rm == 4 {
            if index >= bytes.len() {
                return (index, false);
            }
            let sib = bytes[index];
            index += 1;
            let base = sib & 0x7;
            if mode == 0 && base == 5 {
                index += 4;
            }
        }
        match mode {
            0 => {
                if rm == 5 {
                    index += 4;
                }
            }
            1 => index += 1,
            2 => index += 4,
            _ => {}
        }
    }

    (index, index <= bytes.len())
}
