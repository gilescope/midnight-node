// This file is part of Substrate.

// Copyright (C) Parity Technologies (UK) Ltd.
// SPDX-License-Identifier: Apache-2.0

//! Drop DWARF (`.debug_*` custom sections) from a wasm module.
//!
//! Replaces binaryen's `StripDwarf` pass. Every kept section is copied byte for byte, so the
//! code is exactly what rustc emitted; `name`, `runtime_version` and `runtime_apis` stay.

/// Returns `wasm` without its `.debug_*` custom sections.
pub fn strip_debug_sections(wasm: &[u8]) -> Result<Vec<u8>, String> {
	if wasm.get(..4) != Some(b"\0asm") {
		return Err("not a wasm module: expected magic `\\0asm` at offset 0".into());
	}
	let mut out = wasm.get(..8).ok_or("wasm header truncated before offset 8")?.to_vec();
	let mut at = 8;
	while at < wasm.len() {
		let start = at;
		let id = wasm[at];
		at += 1;
		let size = leb_u32(wasm, &mut at)? as usize;
		let end = at
			.checked_add(size)
			.filter(|&e| e <= wasm.len())
			.ok_or_else(|| format!("section {id} at offset {start} claims {size} bytes, past the end ({})", wasm.len()))?;
		if id == 0 && is_dwarf(&wasm[at..end]).map_err(|e| format!("custom section at offset {start}: {e}"))? {
			at = end;
			continue;
		}
		out.extend_from_slice(&wasm[start..end]);
		at = end;
	}
	Ok(out)
}

fn is_dwarf(body: &[u8]) -> Result<bool, String> {
	let mut at = 0;
	let len = leb_u32(body, &mut at)? as usize;
	let name = body.get(at..at + len).ok_or("name runs past the section")?;
	Ok(name.starts_with(b".debug_"))
}

fn leb_u32(buf: &[u8], at: &mut usize) -> Result<u32, String> {
	let mut v = 0u32;
	for shift in (0..35).step_by(7) {
		let b = *buf.get(*at).ok_or_else(|| format!("LEB128 truncated at offset {}", *at))?;
		*at += 1;
		v |= u32::from(b & 0x7f) << shift;
		if b & 0x80 == 0 {
			return Ok(v);
		}
	}
	Err(format!("LEB128 longer than 5 bytes ending at offset {}", *at))
}
