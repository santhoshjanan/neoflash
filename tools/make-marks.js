// Writes src/marks.rs: where runs of combining marks (Unicode category M) begin and end.
// Run from the repository: node tools/make-marks.js, then cargo fmt.
const fs = require('fs');
const bounds = [];
let inside = false;
for (let c = 0; c <= 0x110000; c++) {
  const mark = c < 0x110000 && /\p{M}/u.test(String.fromCodePoint(c));
  if (mark !== inside) bounds.push('0x' + c.toString(16));
  inside = mark;
}
fs.writeFileSync('src/marks.rs', `// Made by tools/make-marks.js from Unicode ${process.versions.unicode}. Do not edit.
// Combining marks run from each odd entry up to, but not including, the next.
pub const BOUNDS: [u32; ${bounds.length}] = [${bounds.join(', ')}];
`);