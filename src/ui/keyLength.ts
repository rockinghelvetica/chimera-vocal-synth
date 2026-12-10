/**
 * How long a creature's call lasts when a key plays it: the Bestiary's "Note length". A call is
 * written at one length (its last key); the keys run it faster or slower to the length set here.
 */
import type { CallDef } from "../wasm/types.ts";

/** The shortest note: below about this the cat's gesture no longer completes. */
export const KEY_LEN_MIN = 0.12;
/** Lengths snap to this grid (s), counted from the shortest, and to the call's own length. */
const STEP = 0.04;

/** The call's length as written (s). */
export function callLength(call: CallDef): number {
  return call.keys[call.keys.length - 1]?.t ?? 0;
}

/** The longest note: twice as slow as written. */
export function keyLenMax(call: CallDef): number {
  return Math.max(KEY_LEN_MIN + STEP, 2 * callLength(call));
}

export function snapKeyLen(v: number, call: CallDef): number {
  const len = callLength(call);
  if (Math.abs(v - len) < STEP / 2) return len;
  const snapped = KEY_LEN_MIN + Math.round((v - KEY_LEN_MIN) / STEP) * STEP;
  return Math.min(keyLenMax(call), Math.max(KEY_LEN_MIN, Math.round(snapped * 100) / 100));
}

/** A call that can be held is a note: a tap plays it at half its written length (an eighth note
 *  at a pop tempo, for the cat's sung meow). Any other call plays as written. */
export function defaultKeyLen(call: CallDef): number {
  return call.hold === undefined ? callLength(call) : snapKeyLen(callLength(call) / 2, call);
}

/** How fast the call runs to last `len` seconds. */
export function keyRate(call: CallDef, len: number): number {
  return len > 0 ? callLength(call) / len : 1;
}

export function formatKeyLen(call: CallDef, len: number): string {
  return `${len.toFixed(2)} s (${Math.round((len / callLength(call)) * 100)}%)`;
}
