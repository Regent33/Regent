import { expect, test } from "bun:test";
import { nearest } from "./nearest.ts";

const NAMES = ["help", "chat", "status", "sessions", "setup", "doctor", "memory", "model"];

test("a slip of the fingers finds the command that was meant", () => {
  expect(nearest("hlep", NAMES)).toBe("help");
  expect(nearest("Doctro", NAMES)).toBe("doctor");
  expect(nearest("sesions", NAMES)).toBe("sessions");
  expect(nearest("mem", NAMES)).toBe("memory");
});

test("nothing close means no guess", () => {
  expect(nearest("nosuchcmd", NAMES)).toBeUndefined();
  expect(nearest("xy", NAMES)).toBeUndefined();
});
