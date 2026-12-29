import { expect, test } from "bun:test";
import { isSigned } from "./signature.ts";

// RFC 8032, 7.1, test 2: the message is the one letter "r".
const signer = {
  id: "rfc8032",
  public: "3d4017c3e843895a92b70aa74d1b7ebc9c982ccf2ec4968cc0cd55f12af4660c",
};
const SIGNED =
  "92a009a9f0d4cab8720e820b5f642540a2b27b5416503f8fb3762223ebdb69da" +
  "085ac1e43e15996e458f3613d0f11d8c387b2eaeb4302aeeb00d291612bb0c00";
const other = {
  id: "x",
  public: "d75a980182b10ab7d54bfed3c964073a0ee172f3daa62325af021a68f707511a",
};

test("a signature counts for its own text and its own key only", () => {
  expect(isSigned("r", SIGNED, [signer])).toBe(true);
  expect(isSigned("r", `${SIGNED}\n`, [other, signer])).toBe(true);
  expect(isSigned("s", SIGNED, [signer])).toBe(false);
  expect(isSigned("r", SIGNED, [other])).toBe(false);
  expect(isSigned("r", SIGNED, [])).toBe(false);
});

test("what isn't a signature is none", () => {
  for (const wrong of ["", "yes", SIGNED.slice(2), `${SIGNED}00`, SIGNED.replace("9", "g")]) {
    expect(isSigned("r", wrong, [signer])).toBe(false);
  }
});
