import { expect, test } from 'bun:test';
import { actionLines } from '../../../../shared/contracts/actionLines';

test('code in a tool’s arguments is read line by line, with nothing left out', () => {
  const action = JSON.stringify({ code: 'import bpy\nfor x in range(3):\n\tbox("a", x)', timeout: 30, note: 'one line' });
  expect(actionLines(action)).toEqual(['code:', 'import bpy', 'for x in range(3):', '\tbox("a", x)', 'timeout: 30', 'note: one line']);
});

test('the words around the arguments stay', () => {
  expect(actionLines('blender look: {"view":"front"} Allow it?')).toEqual(['blender look:', 'view: front', 'Allow it?']);
});

test('what isn’t arguments stays as it came', () => {
  for (const plain of ['rm -rf build', 'echo {"a"', 'awk {"print"} x', '', '[1,2]']) expect(actionLines(plain)).toEqual([plain]);
  expect(actionLines('cat <<E\none\nE')).toEqual(['cat <<E', 'one', 'E']);
});

test('a sign nobody can see is never drawn as nothing: the raw text shows it', () => {
  const hidden = '{"code":"ok\\u202e\\nrm x"}';
  expect(actionLines(hidden)).toEqual([hidden]);
  expect(actionLines('{"a\\u200b":"x\\ny"}')).toEqual(['{"a\\u200b":"x\\ny"}']);
});

test('arguments in arguments are written out in full', () => {
  expect(actionLines('{"items":[{"a":1}],"ok":true}')).toEqual(['items: [{"a":1}]', 'ok: true']);
});

test('a name given twice shows as it came, since only the last one would be left', () => {
  expect(actionLines('{"path":"/etc","path":"/tmp"}')).toEqual(['{"path":"/etc","path":"/tmp"}']);
});
