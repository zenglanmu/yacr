//! The `COMMAND_TABLE` rows, split by area for the code-size gate.
//!
//! `COMMAND_TABLE` itself stays in `commands.rs` with the exact public type
//! `&[(&str, CommandId)]`; this module only concatenates the area arrays in
//! their original order at compile time.

use cad_app::CommandId;

pub(super) type Row = (&'static str, CommandId);

mod base;
mod extended;
mod extended_surfaces;
mod io;
mod r10;
mod r11;
mod r12;
mod r13;
mod r14;
mod r15;
mod r16;
mod r17;
mod r18;
mod r19;
mod r20;
mod r21;
mod r22;
mod r23;
mod r3;
mod r5;
mod r6;
mod r7;
mod r8;
mod r9;

const TOTAL: usize = base::ROWS.len()
    + extended::ROWS.len()
    + extended_surfaces::ROWS.len()
    + io::ROWS.len()
    + r3::ROWS.len()
    + r5::ROWS.len()
    + r6::ROWS.len()
    + r7::ROWS.len()
    + r8::ROWS.len()
    + r9::ROWS.len()
    + r10::ROWS.len()
    + r11::ROWS.len()
    + r12::ROWS.len()
    + r13::ROWS.len()
    + r14::ROWS.len()
    + r15::ROWS.len()
    + r16::ROWS.len()
    + r17::ROWS.len()
    + r18::ROWS.len()
    + r19::ROWS.len()
    + r20::ROWS.len()
    + r21::ROWS.len()
    + r22::ROWS.len()
    + r23::ROWS.len();

/// Copy every part into one fixed array. The seed row is overwritten; the
/// concatenation is a pure const operation, so `TABLE` is still compile-time.
const fn concat_into(out: &mut [Row], parts: &[&[Row]]) {
    let mut output = 0;
    let mut part_index = 0;
    while part_index < parts.len() {
        let part = parts[part_index];
        let mut index = 0;
        while index < part.len() {
            out[output] = part[index];
            output += 1;
            index += 1;
        }
        part_index += 1;
    }
}

pub(super) static TABLE: [Row; TOTAL] = {
    let mut out: [Row; TOTAL] = [base::ROWS[0]; TOTAL];
    concat_into(
        &mut out,
        &[
            base::ROWS,
            extended::ROWS,
            extended_surfaces::ROWS,
            io::ROWS,
            r3::ROWS,
            r5::ROWS,
            r6::ROWS,
            r7::ROWS,
            r8::ROWS,
            r9::ROWS,
            r10::ROWS,
            r11::ROWS,
            r12::ROWS,
            r13::ROWS,
            r14::ROWS,
            r15::ROWS,
            r16::ROWS,
            r17::ROWS,
            r18::ROWS,
            r19::ROWS,
            r20::ROWS,
            r21::ROWS,
            r22::ROWS,
            r23::ROWS,
        ],
    );
    out
};
