// The Bestiary's "Note length": how long a key plays a call, and the rate that makes it so.
import { expect, test } from "bun:test";
import { callLength, defaultKeyLen, formatKeyLen, KEY_LEN_MIN, keyLenMax, keyRate, snapKeyLen } from "../src/ui/keyLength.ts";
import { initEngine } from "./harness.ts";

await initEngine();
const { creatureById } = await import("../src/wasm/engine.ts");

const cat = creatureById("cat")!;
const sing = cat.calls.find((c) => c.id === "sing")!;
const meow = cat.calls.find((c) => c.id === "meow")!;

test("the sung meow: 0.12 s to twice its written 0.56 s, a tap at half", () => {
  expect(callLength(sing)).toBe(0.56);
  expect(sing.hold).toBe(0.3);
  expect(KEY_LEN_MIN).toBe(0.12);
  expect(keyLenMax(sing)).toBe(1.12);
  expect(defaultKeyLen(sing)).toBe(0.28);
  expect(keyRate(sing, 0.28)).toBe(2);
  expect(formatKeyLen(sing, 0.28)).toBe("0.28 s (50%)");
  expect(formatKeyLen(sing, 0.56)).toBe("0.56 s (100%)");
});

test("lengths snap to 0.04 s steps and to the call's own length, inside the range", () => {
  expect(snapKeyLen(0.293, sing)).toBe(0.28);
  expect(snapKeyLen(0.31, sing)).toBe(0.32);
  expect(snapKeyLen(0.05, sing)).toBe(0.12);
  expect(snapKeyLen(3, sing)).toBe(1.12);
  // the meow is 0.95 s, off the grid: its own length is still a stop
  expect(snapKeyLen(0.94, meow)).toBe(0.95);
  expect(snapKeyLen(0.9, meow)).toBe(0.92);
});

test("a call that cannot be held plays as written until the slider says otherwise", () => {
  expect(meow.hold).toBeUndefined();
  expect(defaultKeyLen(meow)).toBe(0.95);
  expect(keyRate(meow, defaultKeyLen(meow))).toBe(1);
});
