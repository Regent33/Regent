// A CSV or TSV file as rows of cells: quotes, line breaks inside quotes, and
// the sign between cells that the first line uses most.
export function readCsv(text: string, most = 20_000): { rows: string[][]; cut: boolean } {
  const body = text.replace(/^\ufeff/, '');
  const first = body.slice(0, body.search(/\r?\n|$/)).replace(/"[^"]*"/g, '');
  const [between] = [',', ';', '\t', '|'].map((sign) => [sign, first.split(sign).length] as const).reduce((a, b) => (b[1] > a[1] ? b : a));
  const rows: string[][] = [];
  let row: string[] = [];
  let at = 0;
  while (at < body.length) {
    let cell = '';
    if (body[at] === '"') {
      for (;;) {
        const end = body.indexOf('"', at + 1);
        cell += body.slice(at + 1, end === -1 ? undefined : end);
        at = end === -1 ? body.length : end + 1;
        if (body[at] !== '"') break;
        cell += '"';
      }
    }
    const start = at;
    while (at < body.length && body[at] !== between && body[at] !== '\n') at++;
    row.push(cell + body.slice(start, at).replace(/\r$/, ''));
    if (body[at] === between) {
      at++;
      // The file ends right behind the sign: one more, empty cell.
      if (at < body.length) continue;
      row.push('');
    } else at++;
    rows.push(row);
    row = [];
    if (rows.length === most) return { rows, cut: at < body.length };
  }
  return { rows, cut: false };
}
