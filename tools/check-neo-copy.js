'use strict';

// Compares a NEO library with its NeoFlash working copy:
//   node tools/check-neo-copy.js <original> <copy> [--changed <book>/<chapter>]...
// Only the chapters named as changed may differ, and NEO must read them as saved.
// First every file by hash. Then what NEO's own storage code reads from each.
// NEO can repair files as it reads, so it only ever sees disposable duplicates.
// Loading follows reference/neo/scripts/filesystem.test.js (MIT, Hugh Howey).

const crypto = require('node:crypto');
const fs = require('node:fs');
const os = require('node:os');
const path = require('node:path');
const vm = require('node:vm');
const { createRequire } = require('node:module');

// The only file that NeoFlash adds to a copy.
const MARK = 'neoflash-copy.txt';
const root = path.join(__dirname, '..', 'reference', 'neo');

function hashes(dir) {
  const out = {};
  const walk = (at) => {
    for (const entry of fs.readdirSync(at, { withFileTypes: true })) {
      const file = path.join(at, entry.name);
      const name = path.relative(dir, file).split(path.sep).join('/');
      if (entry.isDirectory()) {
        out[name + '/'] = 'folder';
        walk(file);
      } else {
        out[name] = crypto.createHash('sha256').update(fs.readFileSync(file)).digest('hex');
      }
    }
  };
  walk(dir);
  return out;
}

function differences(a, b) {
  return [...new Set([...Object.keys(a), ...Object.keys(b)])].filter((name) => a[name] !== b[name]).sort();
}

// NEO keeps its last words in its own data folder, so that is disposable too.
function loadNeo(dir, userData = os.tmpdir()) {
  const handlers = new Map();
  const electron = {
    app: {
      commandLine: { appendSwitch() {} },
      getPath: () => userData,
      getLocale: () => 'en',
      requestSingleInstanceLock: () => true,
      whenReady: () => ({ then() {} }),
      on() {}
    },
    ipcMain: { on() {}, handle: (name, fn) => handlers.set(name, fn) },
    BrowserWindow: { getFocusedWindow: () => null, getAllWindows: () => [] },
    Menu: { buildFromTemplate: (items) => items, setApplicationMenu() {} },
    dialog: {},
    utilityProcess: { fork: () => ({ on() {}, postMessage() {} }) },
    screen: {}
  };
  const main = path.join(root, 'main.js');
  const localRequire = createRequire(main);
  const context = vm.createContext({
    require: (name) => name === 'electron' ? electron : localRequire(name),
    __dirname: root,
    process: { platform: process.platform, on() {} },
    console,
    libraryRoot: dir
  });
  vm.runInContext(fs.readFileSync(main, 'utf8'), context, { filename: main });
  vm.runInContext('LIBRARY_DIR = libraryRoot; LIBRARY_FILE = require("path").join(libraryRoot, "library.json");', context);
  return async (name, ...args) => {
    const result = await handlers.get(name)(null, ...args);
    return result === undefined ? null : JSON.parse(JSON.stringify(result));
  };
}

async function readWithNeo(library) {
  const temp = fs.mkdtempSync(path.join(os.tmpdir(), 'neoflash-check-'));
  try {
    const dir = path.join(temp, 'library');
    fs.cpSync(library, dir, { recursive: true, preserveTimestamps: true });
    const call = loadNeo(dir, path.join(temp, 'data'));
    const seen = { 'library:read': await call('library:read'), 'library:listBooks': await call('library:listBooks') };
    let chapters = 0;
    const books = fs.readdirSync(dir).filter((name) => name.startsWith('book-')).sort();
    for (const book of books) {
      const meta = await call('book:readMeta', book);
      seen[`book:readMeta ${book}`] = meta;
      seen[`snapshot:list ${book}`] = await call('snapshot:list', book);
      for (const chapter of (meta && meta.chapterOrder) || []) {
        seen[`chapter:read ${book} ${chapter}`] = await call('chapter:read', book, chapter);
        chapters++;
      }
    }
    return { seen, books: books.length, chapters };
  } finally {
    fs.rmSync(temp, { recursive: true, force: true });
  }
}

// Everything after the folders: --changed <book>/<chapter>, any number of times.
function changedChapters(args) {
  const out = [];
  for (let i = 0; i < args.length; i += 2) {
    const [book, chapter, more] = (args[i + 1] || '').split('/');
    if (args[i] !== '--changed' || !book || !chapter || more !== undefined) throw new Error('Expected --changed <book>/<chapter>');
    out.push({ book, chapter, file: `${book}/chapters/${chapter}.html`, read: `chapter:read ${book} ${chapter}` });
  }
  return out;
}

async function main() {
  const [original, copy, ...rest] = process.argv.slice(2);
  if (!original || !copy) throw new Error('Usage: node tools/check-neo-copy.js <original> <copy> [--changed <book>/<chapter>]...');
  const changed = changedChapters(rest);
  const before = [hashes(original), hashes(copy)];
  const other = differences(before[0], before[1]).filter((name) => name !== MARK || name in before[0]);
  for (const { file } of changed) if (!other.includes(file)) throw new Error(`Not changed: ${file}`);
  let wrong = other.filter((name) => !changed.some(({ file }) => file === name));
  if (wrong.length) throw new Error(`Different files: ${wrong.join(', ')}`);
  console.log(`Same files: ${Object.keys(before[0]).length - changed.length}`);
  const [a, b] = [await readWithNeo(original), await readWithNeo(copy)];
  const text = (seen) => Object.fromEntries(Object.entries(seen).map(([k, v]) => [k, JSON.stringify(v)]));
  for (const { file, read } of changed) {
    if (b.seen[read] !== fs.readFileSync(path.join(copy, file), 'utf8')) throw new Error(`NEO reads something else: ${file}`);
    console.log(`NEO reads the changed chapter: ${file}`);
  }
  wrong = differences(text(a.seen), text(b.seen)).filter((name) => !changed.some(({ read }) => read === name));
  if (wrong.length) throw new Error(`Different in NEO: ${wrong.join(', ')}`);
  if (!a.books) throw new Error('NEO found no books');
  wrong = [...differences(before[0], hashes(original)), ...differences(before[1], hashes(copy))];
  if (wrong.length) throw new Error(`Changed by this check: ${wrong.join(', ')}`);
  console.log(`Same in NEO: ${a.books} books, ${a.chapters} chapters`);
}

module.exports = { loadNeo };
if (require.main === module) {
  main().catch((error) => {
    console.error(error.message);
    process.exitCode = 1;
  });
}
