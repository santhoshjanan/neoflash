#!/usr/bin/env python3
"""Reads an exported book again, without NeoFlash's code.

    python -I tools/check-export.py <file.epub or .docx> <book folder>

It opens the file with Python's zipfile, reads every part as XML, follows every link and
compares the words and footnotes with those in the chapter files. It only reads.
"""

import json
import posixpath
import sys
import zipfile
from html.parser import HTMLParser
from pathlib import Path
from xml.etree import ElementTree

XHTML = "{http://www.w3.org/1999/xhtml}"
OPF = "{http://www.idpf.org/2007/opf}"
WORD = "{http://schemas.openxmlformats.org/wordprocessingml/2006/main}"
TYPES = "{http://schemas.openxmlformats.org/package/2006/content-types}"
EPUB_TYPE = "{http://www.idpf.org/2007/ops}type"
BLOCKS = set(
    "p div section article header footer main aside nav blockquote figure figcaption "
    "address li ul ol dl dd dt table thead tbody tfoot tr td th caption pre h1 h2 h3 h4 "
    "h5 h6".split()
)
VOID = {"br", "img", "hr", "wbr", "input", "meta", "link"}
STARS = {"*"}

problems = []


def problem(text):
    problems.append(text)


class Chapter(HTMLParser):
    """The words and footnotes of one chapter file."""

    def __init__(self):
        super().__init__(convert_charrefs=True)
        self.text, self.notes = [], []
        self.hidden = []
        self.scene_break = None

    def handle_starttag(self, tag, attrs):
        attrs = dict(attrs)
        classes = (attrs.get("class") or "").split()
        if self.hidden:
            if tag in BLOCKS and self.hidden[0] == "p":
                self.hidden = []
            else:
                if tag not in VOID:
                    self.hidden.append(tag)
                return
        if tag in BLOCKS or tag == "br":
            self.text.append(" ")
        if "fn" in classes:
            self.notes.append(attrs.get("data-note") or "")
        if tag not in VOID and (
            tag in ("script", "style", "title", "textarea", "template")
            or {"fn", "ghost", "ph-mark", "darling-anchor"} & set(classes)
        ):
            self.hidden = [tag]
        if tag == "p":
            self.scene_break = len(self.text) if "scene-break" in classes else None

    def handle_endtag(self, tag):
        if self.hidden:
            if tag == self.hidden[-1]:
                self.hidden.pop()
            return
        if tag in BLOCKS:
            self.text.append(" ")
        if tag == "p" and self.scene_break is not None:
            said = "".join(self.text[self.scene_break :])
            if set("".join(said.split())) <= STARS:
                del self.text[self.scene_break :]
            self.scene_break = None

    def handle_data(self, data):
        if not self.hidden:
            self.text.append(data)


def source(folder):
    meta = json.loads((folder / "book.json").read_text(encoding="utf-8"))
    kinds = meta.get("chapterKinds") or {}
    words, notes = [], []
    for name in meta["chapterOrder"]:
        if kinds.get(name) == "contents":
            continue
        chapter = Chapter()
        chapter.feed((folder / "chapters" / f"{name}.html").read_text(encoding="utf-8"))
        chapter.close()
        words += "".join(chapter.text).split()
        notes += [" ".join(note.split()) for note in chapter.notes]
    return words, notes


def text_of(element, skip):
    """The words in an element, without those the export added."""
    if skip(element):
        return ""
    name = element.tag.removeprefix(XHTML)
    out = element.text or ""
    for child in element:
        out += text_of(child, skip) + (child.tail or "")
    return f" {out} " if name in BLOCKS or name == "br" else out


def classes(element):
    return (element.get("class") or "").split()


def added(element):
    name = element.tag.removeprefix(XHTML)
    return (
        name in ("aside", "head")
        or (name == "sup" and "fnref" in classes(element))
        or (name == "p" and {"brk"} & set(classes(element)))
        # A chapter's heading is made from the list. A part's title is the writer's line.
        or (name == "span" and "pl" in classes(element))
        or "notes" in classes(element)
    )


def chapter_words(root):
    body = root.find(f"{XHTML}body")
    part = body.find(f"{XHTML}section[@class='part']")

    def skip(element):
        if element.tag == f"{XHTML}h1":
            return part is None
        return added(element)

    words = text_of(body, skip).replace("\u200b", " ").split()
    notes = []
    for aside in body.iter(f"{XHTML}aside"):
        said = "".join(aside.find(f"{XHTML}p").itertext())
        number, _, said = said.partition("\u2002")
        notes.append(" ".join(said.split()))
        if aside.get("id") != f"fn{number}":
            problem(f"footnote {number} has the id {aside.get('id')}")
    return words, notes


def parts(book, endings):
    """The names of the parts, and those that are XML, read."""
    if book.testzip():
        problem("a part does not match its check number")
    names = book.namelist()
    if len(names) != len(set(names)):
        problem("a part is there twice")
    roots = {}
    for name in names:
        if name.endswith(endings):
            try:
                roots[name] = ElementTree.fromstring(book.read(name))
            except ElementTree.ParseError as error:
                problem(f"{name} is not XML: {error}")
    return names, roots


def check_epub(path, folder):
    with zipfile.ZipFile(path) as book:
        first = book.infolist()[0]
        if (first.filename, first.compress_type, first.extra) != ("mimetype", 0, b""):
            problem("mimetype is not first and as it is")
        if book.read("mimetype") != b"application/epub+zip":
            problem("mimetype says something else")
        names, roots = parts(book, (".xml", ".opf", ".ncx", ".xhtml"))

        # Every link leads to a part, and to a place in it.
        ids = {
            name: {e.get("id") for e in root.iter() if e.get("id")}
            for name, root in roots.items()
        }
        for name, root in roots.items():
            for element in root.iter():
                for key in ("href", "src", "full-path"):
                    link = element.get(key)
                    if link is None:
                        continue
                    target, _, place = link.partition("#")
                    base = "" if key == "full-path" else posixpath.dirname(name)
                    target = posixpath.join(base, target) if target else name
                    if target not in names:
                        problem(f"{name} links to {link}, which is not there")
                    elif place and place not in ids.get(target, ()):
                        problem(f"{name} links to {link}, a place that is not there")

        package = roots["OEBPS/content.opf"]
        items = {
            item.get("id"): "OEBPS/" + item.get("href")
            for item in package.iter(f"{OPF}item")
        }
        listed = set(items.values()) | {"mimetype", "META-INF/container.xml", "OEBPS/content.opf"}
        for name in set(names) ^ listed:
            problem(f"{name} is in the list or in the file, but not in both")

        words, notes = [], []
        for ref in package.iter(f"{OPF}itemref"):
            name = items.get(ref.get("idref"))
            if name is None:
                problem(f"the reading order names {ref.get('idref')}, which is not listed")
                continue
            if posixpath.basename(name).startswith("ch") and name in roots:
                said, noted = chapter_words(roots[name])
                words += said
                notes += noted

    compare(words, notes, folder)
    return f"{len(names)} parts, {len(words)} words, {len(notes)} footnotes"


def compare(words, notes, folder):
    wanted, wanted_notes = source(folder)
    for what, found, expected in (("word", words, wanted), ("footnote", notes, wanted_notes)):
        if found == expected:
            continue
        at = next(
            (i for i, (a, b) in enumerate(zip(found, expected)) if a != b),
            min(len(found), len(expected)),
        )
        problem(
            f"{what} {at + 1}: the file has {found[at : at + 5]}, the book has "
            f"{expected[at : at + 5]} ({len(found)} and {len(expected)} in all)"
        )


def said(paragraph):
    """The words of a Word paragraph, run by run."""
    out = ""
    for run in paragraph.iter(f"{WORD}r"):
        for child in run:
            if child.tag == f"{WORD}t":
                out += child.text or ""
            elif child.tag == f"{WORD}br":
                out += " "
    return out


def value(element, path):
    found = element.find("/".join(WORD + step for step in path.split("/")))
    return None if found is None else found.get(f"{WORD}val", "")


def docx_words(document):
    """The book's own words, without the title page, headings and contents."""
    words, contents = [], False
    for paragraph in document.iter(f"{WORD}p"):
        style = value(paragraph, "pPr/pStyle")
        fresh = paragraph.find(f"{WORD}pPr/{WORD}pageBreakBefore") is not None
        text = said(paragraph)
        if contents and style is None and not fresh:
            continue
        contents = fresh and text == "Contents" and value(paragraph, "pPr/jc") == "center"
        if contents or style in ("Title", "Subtitle", "Author", "SceneBreak"):
            continue
        if style and style.startswith("Heading"):
            # A part's title is the writer's line, set larger than its number.
            own = [r for r in paragraph.iter(f"{WORD}r") if value(r, "rPr/sz") == "48"]
            text = " ".join(r.findtext(f"{WORD}t") or "" for r in own)
        if set("".join(text.split())) <= STARS:
            continue
        words += text.replace("\u200b", " ").split()
    return words


def check_docx(path, folder):
    with zipfile.ZipFile(path) as book:
        names, roots = parts(book, (".xml", ".rels"))
    for name in ("[Content_Types].xml", "_rels/.rels", "word/document.xml", "word/styles.xml"):
        if name not in roots:
            sys.exit(f"{name} is missing")

    # Every part has a kind, every kind a part, and every relationship leads to one.
    types = roots["[Content_Types].xml"]
    given = {e.get("PartName", "")[1:] for e in types.iter(f"{TYPES}Override")}
    endings = {e.get("Extension") for e in types.iter(f"{TYPES}Default")}
    for name in given - set(names):
        problem(f"{name} has a kind but is not there")
    for name in names:
        if name not in given and name.rpartition(".")[2] not in endings:
            problem(f"{name} has no kind")
    for name, root in roots.items():
        if name.endswith(".rels"):
            base = posixpath.dirname(posixpath.dirname(name))
            for link in root:
                if posixpath.join(base, link.get("Target")) not in names:
                    problem(f"{name} leads to {link.get('Target')}, which is not there")

    # Every style that is used is there.
    styles = {e.get(f"{WORD}styleId") for e in roots["word/styles.xml"].iter(f"{WORD}style")}
    document = roots["word/document.xml"]
    for element in document.iter():
        if element.tag in (f"{WORD}pStyle", f"{WORD}rStyle"):
            if element.get(f"{WORD}val") not in styles:
                problem(f"the style {element.get(f'{WORD}val')} is used and not there")

    footnotes = {}
    if "word/footnotes.xml" in roots:
        for note in roots["word/footnotes.xml"].iter(f"{WORD}footnote"):
            if note.get(f"{WORD}type") is None:
                text = " ".join(said(p) for p in note.iter(f"{WORD}p"))
                footnotes[note.get(f"{WORD}id")] = " ".join(text.split())
    used = [e.get(f"{WORD}id") for e in document.iter(f"{WORD}footnoteReference")]
    for number in used:
        if number not in footnotes:
            problem(f"footnote {number} is marked in the text and not there")
    if len(used) != len(set(used)) or set(footnotes) - set(used):
        problem("a footnote is marked twice or not at all")

    words = docx_words(document)
    notes = [footnotes.get(number, "") for number in used]
    compare(words, notes, folder)
    return f"{len(names)} parts, {len(words)} words, {len(notes)} footnotes"


def main():
    if len(sys.argv) != 3:
        sys.exit(__doc__)
    sys.stdout.reconfigure(encoding="utf-8")
    path, folder = Path(sys.argv[1]), Path(sys.argv[2])
    checks = {".epub": check_epub, ".docx": check_docx}
    if path.suffix not in checks:
        sys.exit("Only EPUB and Word files can be checked.")
    found = checks[path.suffix](path, folder)
    for text in problems:
        print(text)
    if problems:
        sys.exit(f"{len(problems)} problems in {path.name}")
    print(f"{path.name} matches the book: {found}")


if __name__ == "__main__":
    main()
