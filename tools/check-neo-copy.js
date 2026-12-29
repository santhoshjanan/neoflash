'use strict';

// Compares a NEO library with its NeoFlash working copy:
//   node tools/check-neo-copy.js <original> <copy> [--changed <book>/<chapter>]... [--arranged <book>]...
// Only the chapters named as changed may differ, and NEO must read them as saved.
// Saving a chapter also keeps the day's words, so in that book's list the days and the
// count may differ, and nothing else.
// A book named as arranged may also have a new chapter list and more chapters. NEO's
// own names and numbers for it are printed, for NeoFlash to compare with its own.
// With --created <library>, a library that NeoFlash made is read instead: NEO must list
// every book on a shelf, read every chapter as it is on disk, and repair nothing.
// With --days <library> <book>, NEO's own code opens a book, writes today's count, takes in
// its own list as another device's, and must leave every note on the days before.
// With --snapshots <library> <book> <new folder>, NEO's own code takes two more snapshots
// of a book in a duplicate, which stays in the new folder. Then it puts together every
// version of the book, from its own snapshots and NeoFlash's, for NeoFlash to compare.
// With --darlings <library> <book> <new folder>, NEO's own code finds the place of every
// Darling in a duplicate, takes in one from another device, adds one of its own and writes
// the list. The duplicate stays in the new folder, for NeoFlash to compare.
// With --notes <library> <book> <new folder>, NEO's own code reads every page of notes in a
// duplicate, writes the book's page, writes it again over a version it does not know, and
// joins the notes of two chapters. The duplicate stays there, for NeoFlash to compare.
// With --footnotes <library> <book> <new folder>, NEO's own export code numbers and reads
// every footnote of a book, and each must have the form NEO writes. Then NEO writes two
// of its own into a duplicate, which stays in the new folder, for NeoFlash to read.
// With --stickies <library> <book> <new folder>, NEO's own code pairs every flag of a book
// with its note and must find nothing to correct. Then it takes in a list from another
// device, leaves a flag of its own in a duplicate and writes both, for NeoFlash to read.
// With --shelves <library> <new folder>, NEO's own code reads the list of a duplicate and
// draws up each pen name's shelves. Every book folder must be on exactly one of them, and
// every shelf must have what NEO's window code asks of it. The duplicate stays there.
// With --covers <library> <new folder>, NEO's own code reads every book of a duplicate that
// has a cover chosen in NeoFlash or a picture of its own, and writes it back. That choice and
// every cover setting of NEO's must still be what they were, and NEO must read the picture.
// The duplicate stays there.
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

async function created(library) {
  const temp = fs.mkdtempSync(path.join(os.tmpdir(), 'neoflash-check-'));
  try {
    const before = hashes(library);
    const dir = path.join(temp, 'library');
    fs.cpSync(library, dir, { recursive: true, preserveTimestamps: true });
    const call = loadNeo(dir, path.join(temp, 'data'));
    const shelves = (await call('library:read')).shelves || [];
    const listed = (await call('library:listBooks')).map((entry) => entry.id || entry);
    const books = shelves.flatMap((shelf) => shelf.bookIds || []);
    if (!books.length) throw new Error('No book is on a shelf');
    for (const book of books) {
      if (!listed.includes(book)) throw new Error(`NEO does not list: ${book}`);
      const meta = await call('book:readMeta', book);
      await call('snapshot:list', book);
      for (const id of meta.chapterOrder) {
        const saved = fs.readFileSync(path.join(library, book, 'chapters', `${id}.html`), 'utf8');
        if (await call('chapter:read', book, id) !== saved) throw new Error(`NEO reads something else: ${book}/${id}`);
      }
      console.log(`NEO reads: ${meta.title} by ${meta.author}, ${meta.chapterOrder.length} entries`);
      for (const [, name] of neoNames(meta)) console.log(`NEO name\t${name}`);
    }
    const repaired = differences(before, hashes(dir));
    console.log(repaired.length ? `NEO changed on reading: ${repaired.join(', ')}` : 'NEO changed nothing on reading');
    if (differences(before, hashes(library)).length) throw new Error('Changed by this check');
  } finally {
    fs.rmSync(temp, { recursive: true, force: true });
  }
}

// A part of NEO's window code.
function from(file, start, end) {
  const code = fs.readFileSync(path.join(root, 'app', file), 'utf8');
  const at = code.indexOf(start);
  const to = code.indexOf(end, at);
  if (at < 0 || to < 0) throw new Error(`NEO's ${file} has changed`);
  return code.slice(at, to);
}

async function days(library, book) {
  const temp = fs.mkdtempSync(path.join(os.tmpdir(), 'neoflash-check-'));
  try {
    const before = hashes(library);
    const dir = path.join(temp, 'library');
    fs.cpSync(library, dir, { recursive: true, preserveTimestamps: true });
    const call = loadNeo(dir, path.join(temp, 'data'));
    const meta = await call('book:readMeta', book);
    const was = JSON.parse(JSON.stringify(meta.dailyCounts || {}));
    const code = from('saving.js', '// ---- daily words rules', '// ---- end of daily words rules');
    const context = vm.createContext({ meta });
    // A day that no library has yet, so that nothing noted is written again.
    const today = '2999-01-01';
    vm.runInContext(`${code}
      meta.dailyCounts = mergeDayCounts(meta.dailyCounts, JSON.parse(JSON.stringify(meta.dailyCounts || {})));
      const first = nextDayCount(undefined, 100);
      meta.dailyCounts['${today}'] = nextDayCount(first, 139, 100);`, context);
    await call('book:writeMeta', book, JSON.parse(JSON.stringify(meta)), [...meta.chapterOrder]);
    const now = JSON.parse(fs.readFileSync(path.join(dir, book, 'book.json'), 'utf8')).dailyCounts;
    if (JSON.stringify(now[today]) !== '{"start":100,"end":139}') throw new Error('NEO did not write today');
    delete now[today];
    if (JSON.stringify(now) !== JSON.stringify(was)) throw new Error('NEO changed the days before');
    const all = Object.values(was);
    console.log(`Kept by NEO: ${all.length} days, ${all.filter((day) => day && day.unit).length} with a note of their unit`);
    if (differences(before, hashes(library)).length) throw new Error('Changed by this check');
  } finally {
    fs.rmSync(temp, { recursive: true, force: true });
  }
}

async function snapshots(library, book, folder) {
  if (fs.existsSync(folder)) throw new Error('The new folder is there already');
  const before = hashes(library);
  fs.cpSync(library, folder, { recursive: true, preserveTimestamps: true });
  const temp = fs.mkdtempSync(path.join(os.tmpdir(), 'neoflash-check-'));
  try {
    const call = loadNeo(folder, temp);
    const to = (name) => (...args) => call(name, ...args);
    const neo = { snapshotList: to('snapshot:list'), snapshotRead: to('snapshot:read'), snapshotWrite: to('snapshot:write'), snapshotRemove: to('snapshot:remove'), logError(why) { throw new Error(why); } };
    const meta = await call('book:readMeta', book);
    const texts = {};
    for (const id of meta.chapterOrder) texts[id] = await call('chapter:read', book, id);
    const context = vm.createContext({
      window: { neo },
      book: meta,
      chapterHTML: texts,
      renderSnapList() {},
      htmlWords: (html) => html.replace(/<[^>]*>/g, ' ').split(/\s+/).filter(Boolean).length
    });
    // Its word count needs a page in a window. Only the number in a folder's name uses it.
    const rules = from('saving.js', 'const SNAP_KEPT', 'let snapShown');
    const counting = /^const htmlWords = .*$/m;
    if (!counting.test(rules)) throw new Error("NEO's saving.js has changed");
    vm.runInContext([
      rules.replace(counting, ''),
      from('saving.js', 'async function snapshotBook', 'async function showSnapshot')
    ].join('\n'), context);
    const run = (code) => vm.runInContext(code, context);
    const had = (await run('loadSnaps(book.id)')).map((snap) => snap.name);
    if (!had.length) throw new Error('The book has no snapshots');
    // NEO knows that nothing changed since NeoFlash's last snapshot, or what did.
    const first = await run("takeSnapshot('k')");
    console.log(first.same ? 'NEO: nothing changed since the last snapshot' : `NEO: ${first.snap.changed} changed since the last snapshot`);
    const last = meta.chapterOrder[meta.chapterOrder.length - 1];
    texts[last] = `${texts[last] || ''}<p>\u0d2e\u0d34, written in NEO.</p>`;
    const second = await run("takeSnapshot('k')");
    if (second.same || second.snap.changed !== 1) throw new Error('NEO did not see one changed chapter');
    const all = await run('loadSnaps(book.id, true)');
    if (all.uncertain) throw new Error('NEO is not certain of the order');
    for (const name of had) if (!all.some((snap) => snap.name === name)) console.log(`NEO let go of an old one: ${name}`);
    for (const snap of all) {
      const shown = await run(`snapshotBook(book.id, ${JSON.stringify(snap.name)})`);
      const chapters = shown.chapters.map(({ chId, html }) => [chId, html]);
      console.log(`NEO snapshot\t${JSON.stringify({ name: snap.name, chapters, titles: shown.meta.chapterTitles, kinds: shown.meta.chapterKinds })}`);
    }
    if (differences(before, hashes(library)).length) throw new Error('Changed by this check');
  } finally {
    fs.rmSync(temp, { recursive: true, force: true });
  }
}

// The words of a page as a browser gives them, for code that only walks through its text.
function textNodes(html) {
  const letters = { amp: '&', lt: '<', gt: '>', quot: '"', nbsp: '\u00a0' };
  return html.replace(/<!--[\s\S]*?-->/g, '').split(/<[^>]*>/).filter(Boolean).map((words) => ({
    textContent: words.replace(/&(?:#x([0-9a-f]+)|#(\d+)|(\w+));/gi, (all, hex, number, name) => {
      if (name) {
        if (!(name in letters)) throw new Error(`Unknown letter: ${all}`);
        return letters[name];
      }
      return String.fromCodePoint(hex ? parseInt(hex, 16) : Number(number));
    })
  }));
}

async function darlings(library, book, folder) {
  if (fs.existsSync(folder)) throw new Error('The new folder is there already');
  const before = hashes(library);
  fs.cpSync(library, folder, { recursive: true, preserveTimestamps: true });
  const temp = fs.mkdtempSync(path.join(os.tmpdir(), 'neoflash-check-'));
  try {
    const call = loadNeo(folder, temp);
    const mine = await call('json:read', book, 'darlings');
    if (!Array.isArray(mine) || !mine.some((entry) => entry.neoflash)) throw new Error('NeoFlash wrote no Darlings here');
    const context = vm.createContext({
      NodeFilter: { SHOW_TEXT: 4 },
      document: { createTreeWalker: (nodes) => { let at = 0; return { nextNode: () => nodes[at++] || null }; } }
    });
    vm.runInContext([
      from('tabs.js', 'function bodyPlainText', 'function textPosToRange'),
      from('tabs.js', 'function findDarlingPosition', '// The one move shared'),
      from('cards.js', 'function mergeSidecar', 'function writeSidecar')
    ].join('\n'), context);
    const run = (name, ...args) => {
      context.args = args;
      return vm.runInContext(`${name}(...args)`, context);
    };
    for (const entry of mine) {
      if (!entry.chapterId) continue;
      const html = await call('chapter:read', book, entry.chapterId);
      if (html === null) continue;
      const at = run('findDarlingPosition', textNodes(html), entry);
      console.log(`NEO darling\t${JSON.stringify({ id: entry.id, at })}`);
    }
    // In NEO's shape. The second has half an emoji, as NEO cuts one.
    const made = (id, text, suffix) => ({ id, html: `<p>${text} <i>\u0d2e\u0d34</i></p>`, text: `${text} \u0d2e\u0d34`, chapterId: null, chapterLabel: 'deleted Chapter 9', anchorPrefix: null, anchorSuffix: suffix, date: '2026-12-25T10:00:00.000Z' });
    const other = made('d-other', 'From another device', null);
    const own = made('d-own', 'Written in NEO', 'cut \ud83d');
    const all = run('mergeSidecar', mine, [own, ...mine], [other, ...mine], true);
    await call('json:write', book, 'darlings', JSON.parse(JSON.stringify(all)));
    const now = await call('json:read', book, 'darlings');
    if (JSON.stringify(now.slice(0, 2)) !== JSON.stringify([other, own])) throw new Error('NEO did not add its own');
    if (JSON.stringify(now.slice(2)) !== JSON.stringify(mine)) throw new Error('NEO changed what NeoFlash wrote');
    console.log(`Kept by NEO: ${mine.length} Darlings, ${mine.filter((entry) => entry.neoflash).length} with NeoFlash's field`);
    if (differences(before, hashes(library)).length) throw new Error('Changed by this check');
  } finally {
    fs.rmSync(temp, { recursive: true, force: true });
  }
}

// What footnoteMark asks of a page, to write the mark as a browser would.
function markElement() {
  const attrs = [];
  const set = (name) => ({ set: (value) => { attrs.push([name, String(value)]); } });
  const escape = (value) => value.replace(/&/g, '&amp;').replace(/"/g, '&quot;').replace(/</g, '&lt;').replace(/>/g, '&gt;').replace(/\u00a0/g, '&nbsp;');
  const element = {
    textContent: '',
    dataset: Object.defineProperties({}, { note: set('data-note'), sid: set('data-sid') }),
    get outerHTML() { return `<span${attrs.map(([name, value]) => ` ${name}="${escape(value)}"`).join('')}>${this.textContent}</span>`; }
  };
  return Object.defineProperties(element, { className: set('class'), contentEditable: set('contenteditable') });
}

async function footnotes(library, book, folder) {
  if (fs.existsSync(folder)) throw new Error('The new folder is there already');
  const before = hashes(library);
  fs.cpSync(library, folder, { recursive: true, preserveTimestamps: true });
  const temp = fs.mkdtempSync(path.join(os.tmpdir(), 'neoflash-check-'));
  try {
    const call = loadNeo(folder, temp);
    const context = vm.createContext({ document: { createElement: markElement } });
    vm.runInContext([
      from('find.js', 'const escHtml =', '// Turn parsed manuscripts'),
      from('print.js', '// Footnotes in the exports', "// a run's text"),
      from('print.js', 'function runHtml', '// A no-break space'),
      from('footnotes.js', 'const FN_CHAR', 'let fnBox'),
      from('footnotes.js', 'function footnoteMark', 'const footnoteNumber')
    ].join('\n'), context);
    const run = (code, values) => { Object.assign(context, values); return vm.runInContext(code, context); };
    const plain = (words) => textNodes(words).map((node) => node.textContent).join('');
    const meta = await call('book:readMeta', book);
    const sections = [];
    for (const id of meta.chapterOrder) sections.push({ id, paras: [{ html: await call('chapter:read', book, id) || '' }] });
    let count = 0;
    for (const section of sections) {
      const html = section.paras[0].html;
      const marks = [];
      const start = run('fnBefore(d, ch)', { d: { sections }, ch: section });
      run('fnParas(paras, start, mark)', { paras: section.paras, start, mark: (note, n) => { marks.push([note, n]); return ''; } });
      const all = (html.match(/class=["']?fn\b/g) || []).length;
      if (marks.length !== all) throw new Error(`NEO's export would lose a footnote: ${book}/${section.id}`);
      for (const [note, n] of marks) {
        const words = plain(note);
        const own = run('runHtml({ fn: words })', { words }).replace(/\u00a0/g, '&nbsp;');
        if (!html.includes(own)) throw new Error(`NEO writes this footnote another way: ${own}`);
        console.log(`NEO footnote\t${JSON.stringify({ chapter: section.id, n, words })}`);
        count++;
      }
    }
    if (!count) throw new Error('The book has no footnotes');
    // One as NEO leaves it after a paste or an export, and one as it is first typed.
    const pasted = 'Said by "the ferry men" & <others>';
    const typed = '\u0d2e\u0d34, the old word\u00a0for rain';
    const last = sections[sections.length - 1];
    const was = last.paras[0].html;
    const added = `<p>Written in NEO${run('runHtml({ fn: words })', { words: pasted })} and typed${run('footnoteMark(words).outerHTML', { words: typed })}.</p>`;
    await call('chapter:write', book, last.id, was + added, was);
    if (await call('chapter:read', book, last.id) !== was + added) throw new Error('NEO did not write its chapter');
    for (const words of [pasted, typed]) console.log(`NEO footnote\t${JSON.stringify({ chapter: last.id, n: ++count, words })}`);
    console.log(`Read by NEO: ${count - 2} footnotes, and 2 written by NEO`);
    if (differences(before, hashes(library)).length) throw new Error('Changed by this check');
  } finally {
    fs.rmSync(temp, { recursive: true, force: true });
  }
}

// The lines of a page, as NEO's htmlText gives them. NEO's own needs a page in a window.
function noteLines(html) {
  const text = textNodes((html || '').replace(/<\/(p|div|li)>|<br\s*\/?>/gi, '$&\n')).map((node) => node.textContent).join('');
  return text.split('\n').map((line) => line.trim()).filter(Boolean).join('\n');
}

async function notes(library, book, folder) {
  if (fs.existsSync(folder)) throw new Error('The new folder is there already');
  const before = hashes(library);
  fs.cpSync(library, folder, { recursive: true, preserveTimestamps: true });
  const temp = fs.mkdtempSync(path.join(os.tmpdir(), 'neoflash-check-'));
  try {
    const call = loadNeo(folder, temp);
    const file = (name) => path.join(folder, book, `${name}.html`);
    const disk = (name) => fs.readFileSync(file(name), 'utf8');
    const meta = await call('book:readMeta', book);
    const chapters = meta.chapterOrder.filter((id) => fs.existsSync(file(`notes-${id}`)));
    const names = ['notes', ...chapters.map((id) => `notes-${id}`)];
    if (!fs.existsSync(file('notes')) || chapters.length < 2) throw new Error('Notes for the book and two chapters are needed');
    for (const name of names) {
      const html = await call('aux:read', book, name);
      if (html !== disk(name) || !noteLines(html)) throw new Error(`NEO reads something else: ${name}`);
    }
    const mine = disk('notes');
    // The first line typed on an empty page in NEO is in no paragraph.
    const own = `Written in NEO<p><i>\u0d2e\u0d34</i> &amp; tide</p>${mine}`;
    if (await call('aux:write', book, 'notes', own, mine) !== true || disk('notes') !== own) throw new Error('NEO did not write its page');
    // NEO still knows the page as NeoFlash wrote it, so the words in between are another's.
    const last = `${mine}<p>Written later in NEO</p>`;
    const { kept } = await call('aux:write', book, 'notes', last, mine);
    if (!kept || fs.readFileSync(path.join(folder, book, kept), 'utf8') !== own || disk('notes') !== last) throw new Error('NEO did not keep both versions');

    const [into, gone] = chapters;
    const [above, below] = [disk(`notes-${into}`), disk(`notes-${gone}`)];
    const context = vm.createContext({
      window: { neo: { readAux: (...args) => call('aux:read', ...args), writeAux: (...args) => call('aux:write', ...args), logError(why) { throw new Error(why); } } },
      $: () => ({ dataset: {} }),
      auxDirty: false,
      book: meta,
      htmlText: noteLines,
      toast(why) { throw new Error(why); }
    });
    vm.runInContext([
      from('cards.js', 'const auxPending = {};', '// An open notes or outline page'),
      "let notesPage = 'book'; const notesPeeks = {};",
      from('nav.js', 'const notesKind =', "// a chapter's own page is behind"),
      from('nav.js', 'function readNotesPage', 'const htmlText'),
      from('nav.js', 'async function foldNotesPage', '// a chapter deleted takes')
    ].join('\n'), context);
    context.ids = [gone, into];
    await vm.runInContext('foldNotesPage(...ids).then(() => Promise.all(Object.values(auxQueue)))', context);
    const both = disk(`notes-${into}`);
    if (both === above || disk(`notes-${gone}`) !== below) throw new Error('NEO did not join the two pages');
    console.log(`NEO joined\t${JSON.stringify({ above, below, both })}`);
    for (const name of names) console.log(`NEO notes\t${JSON.stringify({ file: `${name}.html`, html: await call('aux:read', book, name), lines: noteLines(disk(name)) })}`);
    console.log(`NEO kept\t${JSON.stringify({ file: kept, before: mine, own, last })}`);
    console.log(`Read by NEO: ${names.length} pages of notes`);
    if (differences(before, hashes(library)).length) throw new Error('Changed by this check');
  } finally {
    fs.rmSync(temp, { recursive: true, force: true });
  }
}

async function stickies(library, book, folder) {
  if (fs.existsSync(folder)) throw new Error('The new folder is there already');
  const before = hashes(library);
  fs.cpSync(library, folder, { recursive: true, preserveTimestamps: true });
  const temp = fs.mkdtempSync(path.join(os.tmpdir(), 'neoflash-check-'));
  try {
    const call = loadNeo(folder, temp);
    const meta = await call('book:readMeta', book);
    const mine = await call('json:read', book, 'stickies');
    if (!Array.isArray(mine) || !mine.length) throw new Error('The book has no sticky notes');
    const marks = [];
    const texts = {};
    for (const id of meta.chapterOrder) {
      texts[id] = await call('chapter:read', book, id) || '';
      for (const [, sid] of texts[id].matchAll(/<span class="ph-mark" data-sid="([^"]*)"/g)) {
        marks.push({ dataset: { sid }, closest: () => ({ dataset: { id } }) });
      }
      if ((texts[id].match(/\bph-mark\b/g) || []).length !== marks.filter((mark) => mark.closest().dataset.id === id).length) throw new Error(`A flag NEO may not read: ${id}`);
    }
    if (!marks.length) throw new Error('No flag is on a page');
    const context = vm.createContext({
      book: meta,
      stickies: JSON.parse(JSON.stringify(mine)),
      document: { querySelectorAll: () => marks, createElement: markElement },
      writeSidecar() { throw new Error(`NEO would correct the list: ${JSON.stringify(context.stickies)}`); },
      renderStickies() {},
      renderNav() {}
    });
    vm.runInContext([
      from('footnotes.js', 'function reconcileMarks', 'function resolveSticky'),
      from('cards.js', 'function mergeSidecar', 'function writeSidecar')
    ].join('\n'), context);
    const run = (code, values = {}) => { Object.assign(context, values); return vm.runInContext(code, context); };
    const was = marks.map((mark) => mark.dataset.sid);
    run('reconcileMarks()');
    if (marks.some((mark, i) => mark.dataset.sid !== was[i])) throw new Error('NEO would give a flag another id');
    console.log(`NEO pairs ${marks.length} flags and finds nothing to correct`);
    // One from another device.
    const other = { id: 's-other', chapterId: meta.chapterOrder[0], text: 'From another device', resolved: false };
    // And one left in NEO, with NEO's own code for the mark and for the list.
    const last = meta.chapterOrder[meta.chapterOrder.length - 1];
    const mark = run([
      from('footnotes.js', "const sid = 's-'", 'const range = sel.getRangeAt(0)'),
      from('footnotes.js', "stickies.push({ id: sid", "writeSidecar(book.id, 'stickies'"),
      'span.outerHTML'
    ].join('\n').replace(/^const /gm, 'var '), { currentChapterId: last, stickies: [] });
    const [own] = context.stickies;
    own.text = 'Written in NEO\n\u0d2e\u0d34, the second line';
    const all = run('mergeSidecar(mine, [...mine, own], [...mine, other], false)', { mine, own, other });
    await call('json:write', book, 'stickies', JSON.parse(JSON.stringify(all)));
    const added = `${texts[last]}<p>Left in NEO ${mark} here.</p>`;
    await call('chapter:write', book, last, added, texts[last]);
    if (await call('chapter:read', book, last) !== added) throw new Error('NEO did not write its chapter');
    const now = await call('json:read', book, 'stickies');
    if (JSON.stringify(now.slice(0, mine.length)) !== JSON.stringify(mine)) throw new Error('NEO changed what NeoFlash wrote');
    if (now.length !== mine.length + 2) throw new Error('NEO did not add the two notes');
    for (const note of now) console.log(`NEO sticky\t${JSON.stringify({ id: note.id, chapter: note.chapterId, text: note.text })}`);
    console.log(`Kept by NEO: ${mine.length} notes, and 2 added`);
    if (differences(before, hashes(library)).length) throw new Error('Changed by this check');
  } finally {
    fs.rmSync(temp, { recursive: true, force: true });
  }
}

async function shelves(library, folder) {
  if (fs.existsSync(folder)) throw new Error('The new folder is there already');
  const before = hashes(library);
  fs.cpSync(library, folder, { recursive: true, preserveTimestamps: true });
  const temp = fs.mkdtempSync(path.join(os.tmpdir(), 'neoflash-check-'));
  try {
    const call = loadNeo(folder, temp);
    const list = await call('library:read');
    const all = list.shelves || [];
    const books = fs.readdirSync(folder).filter((name) => name.startsWith('book-') && fs.existsSync(path.join(folder, name, 'book.json'))).sort();
    if (!books.length) throw new Error('No books');
    // NEO's window code reads these of every shelf without asking whether they are there.
    for (const shelf of all) {
      if (typeof shelf.id !== 'string' || typeof shelf.name !== 'string' || !Array.isArray(shelf.bookIds)) throw new Error(`NEO cannot use this shelf: ${JSON.stringify(shelf)}`);
    }
    if (new Set(all.map((shelf) => shelf.id)).size !== all.length) throw new Error('Two shelves have one id');
    const context = vm.createContext({ library: list, t: (words) => words });
    vm.runInContext([
      from('shelf.js', 'function currentAuthor', 'function displayAuthor'),
      from('shelf.js', 'const isBound', 'function pageKindName')
    ].join('\n'), context);
    vm.runInContext('currentAuthor()', context);
    const seen = vm.runInContext('JSON.stringify(library.authors.map((a) => ({ name: a.name, shelves: shelvesFor(a.id).map((s) => ({ id: s.id, name: s.name, bound: isBound(s), books: s.bookIds })) })))', context);
    const authors = JSON.parse(seen);
    const drawn = authors.flatMap((author) => author.shelves);
    for (const shelf of all) if (!drawn.some((own) => own.id === shelf.id)) throw new Error(`NEO shows no pen name this shelf: ${shelf.name}`);
    const listed = drawn.flatMap((shelf) => shelf.books);
    for (const book of books) {
      const times = listed.filter((id) => id === book).length;
      if (times !== 1) throw new Error(`Listed ${times} times: ${book}`);
    }
    for (const id of listed) if (!books.includes(id)) throw new Error(`Listed, with no folder: ${id}`);
    for (const author of authors) {
      for (const shelf of author.shelves) {
        const titles = [];
        for (const id of shelf.books) titles.push((await call('book:readMeta', id)).title);
        console.log(`NEO shelf\t${JSON.stringify({ author: author.name, name: shelf.name, bound: shelf.bound, books: titles })}`);
      }
    }
    console.log(`Read by NEO: ${drawn.length} shelves, ${books.length} books, each on one shelf`);
    const changed = differences(before, hashes(folder));
    console.log(changed.length ? `NEO changed on reading: ${changed.join(', ')}` : 'NEO changed nothing on reading');
    if (differences(before, hashes(library)).length) throw new Error('Changed by this check');
  } finally {
    fs.rmSync(temp, { recursive: true, force: true });
  }
}

async function covers(library, folder) {
  if (fs.existsSync(folder)) throw new Error('The new folder is there already');
  const before = hashes(library);
  fs.cpSync(library, folder, { recursive: true, preserveTimestamps: true });
  const temp = fs.mkdtempSync(path.join(os.tmpdir(), 'neoflash-check-'));
  try {
    const call = loadNeo(folder, temp);
    const onDisk = (dir, book) => JSON.parse(fs.readFileSync(path.join(dir, book, 'book.json'), 'utf8'));
    const books = fs.readdirSync(folder).filter((name) => name.startsWith('book-') && fs.existsSync(path.join(folder, name, 'book.json'))).sort();
    const chosen = books.filter((book) => {
      const meta = onDisk(library, book);
      return meta.neoflashCover !== undefined || typeof meta.coverImage === 'string';
    });
    if (!chosen.length) throw new Error('No book has a chosen cover or a picture');
    let pictures = 0;
    for (const book of chosen) {
      const meta = await call('book:readMeta', book);
      await call('book:writeMeta', book, meta, [...(meta.chapterOrder || [])]);
      const [was, now] = [onDisk(library, book), onDisk(folder, book)];
      for (const key of ['neoflashCover', 'coverSeed', 'coverImage', 'coverMode', 'coverArt']) {
        if (JSON.stringify(was[key]) !== JSON.stringify(now[key])) throw new Error(`NEO did not keep ${key} of ${book}`);
      }
      if (typeof was.coverImage === 'string') {
        const picture = await call('cover:read', book, was.coverImage);
        const file = path.join(library, book, was.coverImage);
        if (!picture || picture.base64 !== fs.readFileSync(file).toString('base64')) throw new Error(`NEO does not read the picture of ${book}: ${was.coverImage}`);
        pictures += 1;
      }
      console.log(`NEO kept\t${JSON.stringify({ book, neoflashCover: now.neoflashCover, coverImage: now.coverImage, coverMode: now.coverMode })}`);
    }
    console.log(`Read and written by NEO: ${chosen.length} books, each cover setting kept, ${pictures} pictures read`);
    if (differences(before, hashes(library)).length) throw new Error('Changed by this check');
  } finally {
    fs.rmSync(temp, { recursive: true, force: true });
  }
}

// NEO's names for chapters live in its window, so only those functions are loaded.
function neoNames(meta) {
  const other = { copyright: 'Copyright', dedication: 'Dedication', epigraph: 'Epigraph', prologue: 'Prologue', part: 'Part', epilogue: 'Epilogue', acknowledgments: 'Acknowledgments', about: 'About the Author' };
  const context = vm.createContext({
    book: meta,
    t: (words, values = {}) => words.replace(/\{(\w+)\}/g, (_, name) => values[name]),
    pageKindName: (kind) => other[kind]
  });
  const code = [
    from('core.js', 'const CHAPTER_KINDS', '// the chapter a note sits in'),
    from('core.js', 'function kindName', '// where there'),
    from('shelf.js', 'function roman', '// the name a bound book'),
    'JSON.stringify(book.chapterOrder.map((id) => [id, chapterName(id)]))'
  ];
  return JSON.parse(vm.runInContext(code.join('\n'), context));
}

// Everything after the folders, any number of times.
function named(args) {
  const changed = [];
  const arranged = [];
  for (let i = 0; i < args.length; i += 2) {
    const [book, chapter, more] = (args[i + 1] || '').split('/');
    if (args[i] === '--arranged' && book && chapter === undefined) arranged.push(book);
    else if (args[i] !== '--changed' || !book || !chapter || more !== undefined) throw new Error('Expected --changed <book>/<chapter> or --arranged <book>');
    else changed.push({ book, chapter, file: `${book}/chapters/${chapter}.html`, read: `chapter:read ${book} ${chapter}` });
  }
  return { changed, arranged };
}

// The chapter list may change, and nothing else that NEO keeps in the same file.
const COUNTS = ['dailyCounts', 'wordCount'];
const LIST = ['chapterOrder', 'chapterTitles', 'chapterKinds', 'removedChapters', 'modified', ...COUNTS];
const without = (value, keys) => Object.fromEntries(Object.entries(value).filter(([key]) => !keys.includes(key)));
function listFile(dir, book, keys = LIST) {
  const meta = JSON.parse(fs.readFileSync(path.join(dir, book, 'book.json'), 'utf8'));
  return { meta, rest: JSON.stringify(without(meta, keys)) };
}

async function main() {
  const [original, copy, ...rest] = process.argv.slice(2);
  if (original === '--created' && copy) return created(copy);
  if (original === '--shelves' && copy && rest.length === 1) return shelves(copy, rest[0]);
  if (original === '--covers' && copy && rest.length === 1) return covers(copy, rest[0]);
  if (original === '--snapshots' && copy && rest.length === 2) return snapshots(copy, ...rest);
  if (original === '--footnotes' && copy && rest.length === 2) return footnotes(copy, ...rest);
  if (original === '--stickies' && copy && rest.length === 2) return stickies(copy, ...rest);
  if (original === '--darlings' && copy && rest.length === 2) return darlings(copy, ...rest);
  if (original === '--notes' && copy && rest.length === 2) return notes(copy, ...rest);
  if (original === '--days' && copy && rest.length === 1) return days(copy, rest[0]);
  if (!original || !copy) throw new Error('Usage: node tools/check-neo-copy.js <original> <copy> [--changed <book>/<chapter>]... [--arranged <book>]...');
  const { changed, arranged } = named(rest);
  const before = [hashes(original), hashes(copy)];
  const other = differences(before[0], before[1]).filter((name) => name !== MARK || name in before[0]);
  for (const { file } of changed) if (!other.includes(file)) throw new Error(`Not changed: ${file}`);
  const counted = [...new Set(changed.map(({ book }) => book))].filter((book) => !arranged.includes(book));
  const list = (name, books) => books.some((book) => name === `${book}/book.json` || name === `${book}/book.json.bak`);
  const expected = (name) => changed.some(({ file }) => file === name) || list(name, [...counted, ...arranged]) || arranged.some((book) =>
    (!(name in before[0]) && name.startsWith(`${book}/chapters/`) && name.endsWith('.html')));
  let wrong = other.filter((name) => !expected(name));
  if (wrong.length) throw new Error(`Different files: ${wrong.join(', ')}`);
  console.log(`Same files: ${Object.keys(before[0]).filter((name) => !other.includes(name)).length}`);
  const [a, b] = [await readWithNeo(original), await readWithNeo(copy)];
  for (const { file, read } of changed) {
    // A chapter that left the list keeps its file, and NEO no longer reads it.
    if (!(read in b.seen) && arranged.some((book) => file.startsWith(`${book}/`))) continue;
    if (b.seen[read] !== fs.readFileSync(path.join(copy, file), 'utf8')) throw new Error(`NEO reads something else: ${file}`);
    console.log(`NEO reads the changed chapter: ${file}`);
  }
  for (const book of counted) {
    if (listFile(original, book, COUNTS).rest !== listFile(copy, book, COUNTS).rest) throw new Error(`More than the day's words changed: ${book}`);
  }
  for (const book of arranged) {
    const [was, now] = [listFile(original, book), listFile(copy, book)];
    if (was.rest !== now.rest) throw new Error(`More than the chapter list changed: ${book}`);
    const seen = b.seen[`book:readMeta ${book}`];
    if (JSON.stringify(seen.chapterOrder) !== JSON.stringify(now.meta.chapterOrder)) throw new Error(`NEO reads another chapter list: ${book}`);
    for (const id of seen.chapterOrder) {
      const file = path.join(copy, book, 'chapters', `${id}.html`);
      const saved = fs.existsSync(file) ? fs.readFileSync(file, 'utf8') : null;
      if (saved === null || b.seen[`chapter:read ${book} ${id}`] !== saved) throw new Error(`NEO reads something else: ${book}/${id}`);
    }
    console.log(`NEO reads the arranged book: ${book}, ${seen.chapterOrder.length} entries`);
    for (const [id, name] of neoNames(seen)) console.log(`NEO name\t${book}\t${id}\t${name}`);
  }
  // Everything NEO reads that does not belong to a changed chapter or an arranged book.
  const text = (seen) => Object.fromEntries(Object.entries(seen).filter(([name]) => {
    const [, book] = name.split(' ');
    return !changed.some(({ read }) => read === name) && !arranged.includes(book);
  }).map(([name, value]) => {
    const plain = (book, meta) => counted.includes(book) && meta && typeof meta === 'object' ? without(meta, COUNTS) : meta;
    if (name.startsWith('book:readMeta ')) return [name, JSON.stringify(plain(name.split(' ')[1], value))];
    if (name !== 'library:listBooks') return [name, JSON.stringify(value)];
    const others = value.filter((entry) => !arranged.includes(entry.id || entry));
    return [name, JSON.stringify(others.map((entry) => plain(entry.id || entry, entry)))];
  }));
  wrong = differences(text(a.seen), text(b.seen));
  if (wrong.length) throw new Error(`Different in NEO: ${wrong.join(', ')}`);
  if (!a.books) throw new Error('NEO found no books');
  wrong = [...differences(before[0], hashes(original)), ...differences(before[1], hashes(copy))];
  if (wrong.length) throw new Error(`Changed by this check: ${wrong.join(', ')}`);
  console.log(`Same in NEO: ${a.books} books, ${a.chapters} chapters`);
}

module.exports = { loadNeo, neoNames };
if (require.main === module) {
  main().catch((error) => {
    console.error(error.message);
    process.exitCode = 1;
  });
}
